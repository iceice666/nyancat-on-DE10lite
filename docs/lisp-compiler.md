# Lisp compiler 設計（提案）

Dec 8, 2026 · [Brian Duan](https://github.com/iceice666)

> **狀態**：整份都是提案，還沒有任何 compiler 的程式碼。[spec.md](spec.md) 寫明「全組同意並更新 [ai-policy.md](ai-policy.md) 之前，這些軟體都先不用 AI 寫」，所以這裡只有設計，沒有實作。文中標「還沒定」的事要由負責人或全組決定，整理在最後一節。

這份文件回答三件事：compiler 接受哪些 Lisp 寫法、每一種寫法變成哪一段 SLM32 指令、compiler 需要 assembler 和 OS 配合什麼。指令的定義以 [slm32-v0.2.3.txt](slm32-v0.2.3.txt) 為準，本檔和它不一致時以它為準。

## 範圍

spec 對 compiler 的要求只有一句：做最簡單的版本，一趟做完，不做最佳化；每一種 Lisp 寫法對應一段固定的堆疊機指令；輸出組合語言，再交給 assembler。

| 做 | 不做（第一版） |
| --- | --- |
| 整數（FIXNUM）、`nil`、`t`、字元 | 浮點數、bignum |
| 函式、區域變數、全域變數 | macro、`eval` |
| `if`、`while`、`and`、`or` | 例外處理、continuation |
| closure（`lambda` 抓外層變數） | 修改被 closure 抓走的變數 |
| cons、vector | symbol、`quote` 的 list、字串常數 |
| 直接讀寫記憶體位址（I/O、frame buffer、SDRAM） | 最佳化、tail call |

不做 symbol 和字串常數的原因：它們要在程式映像裡放靜態資料，GC 要知道這些物件不在 heap 裡。資料本身用 assembler 的 `.word` 放得進去（見 [assembler.md](assembler.md)），麻煩的是 GC 那一半。TinyLM 處理的是數字，用不到。

## 工作順序

compiler 輸出的是組合語言，所以它排在兩個工具後面：

1. **assembler**：沒有它，compiler 的輸出變不成 `.hex`。組合語言的寫法（label、註解、立即值）定在 [assembler.md](assembler.md)，是提案。
2. **SLM32 模擬器**：沒有它，編出來的程式沒有地方跑，compiler 就沒辦法測。設計在 [emulator.md](emulator.md)，是提案。
3. **Lisp compiler**。

這也是 spec 的順序：compiler 屬於 X3，N4、X1、X2 的程式都只靠 assembler。先寫 compiler 的話，只能產生文字，不能驗證。

## compiler 的結構

三個部分，順序執行：

1. **讀取**：把原始碼的文字變成巢狀的 list。`(+ 1 (f x))` 變成 `["+", 1, ["f", "x"]]` 這種資料。
2. **編譯**：一個遞迴的函式，看 list 的第一個元素決定是哪一種寫法，照下面各節的固定樣式輸出指令。子運算式就遞迴呼叫自己。
3. **輸出**：把指令寫成組合語言文字檔。

編譯時要一張表記錄「每個名字放在哪裡」。一個名字只會是五種之一：

| 名字是什麼 | 放在哪裡 | 讀的指令 | 寫的指令 |
| --- | --- | --- | --- |
| 函式的參數 | frame 的參數區 | `ldarg n` | `starg n` |
| `let` 的變數 | frame 的 local 區 | `ldlocal n` | `stlocal n` |
| 被 `lambda` 抓進來的外層變數 | environment 物件 | `ldenv n` | （不允許寫） |
| 全域變數 | 全域區（`GB` 起算） | `ldglobal n` | `stglobal n` |
| 最外層定義的函式 | 程式碼的 label | 見「函式呼叫」 | （不允許寫） |

「一趟做完」的意思是原始碼只讀一次，沒有中間表示法，也不回頭改已經決定的指令。有兩處要先把輸出存在暫存區，等資訊齊了再寫出去，這不算第二趟：

- 函式開頭的 `enter n`：`n` 是函式裡 `let` 變數同時存在的最大數量，要編完函式本體才知道。
- `lambda`：要先編完本體，才知道它抓了哪些外層變數。

## 最重要的一條規則

**每個運算式編完之後，operand stack 剛好多一個值。**

有了這條規則，每種寫法的樣式都可以單獨看：它不用管子運算式裡面做了什麼，只要知道子運算式做完後 stack 頂端多一個結果。`if` 的兩個分支也因此一定留下一樣多的東西。

沒有結果的動作（例如寫記憶體）也要留一個值，統一留 `nil`。`begin` 裡不是最後一個的運算式，結果用 `drop` 丟掉。

## 每種寫法對應的指令

下面的 `<x>` 代表「把運算式 x 編出來的指令放在這裡」。label 名稱只是示意。

### 常數

| 寫法 | 指令 |
| --- | --- |
| −32768 到 32767 的整數 | `pushi n` |
| 更大的整數（最多 29 位元） | `pushraw 高16位元`、`pushraw 16`、`rshl`、`pushraw 低16位元`、`ror` |
| `nil`、`t` | `pushnil`、`pusht` |
| 字元 `#\A` | `pushi 65`、`settag char` |

大整數那一列：compiler 先算出 tag 過的 32 位元字（數值左移 3 位），再把它切成高低兩半。組出來的位元樣式本身就是合法的 FIXNUM，所以不用 `rawfix`。五條指令中間沒有會觸發 GC 的指令，raw value 不會被 GC 看到。

沒選的做法：把常數放在程式碼旁邊的資料區，用一條 `load_abs` 讀進來。它只要一條指令，資料用 assembler 的 `.word` 也放得進去；代價是 compiler 要多輸出一塊資料區，而且這塊資料要落在 `load_abs` 碰得到的前 64 KB。大整數很少出現，先用五條指令的版本。

### 變數和賦值

讀變數就是上表「讀的指令」。`(set! x <e>)` 是：

```text
<e>
dup
st... n        ; 依 x 的種類用 starg / stlocal / stglobal
```

`dup` 是為了讓 `set!` 留下一個值（規則要求）。

### 算術和比較

運算元由左到右編，因為 `fxsub` 這類指令要「先 push 的當左邊」。

| 寫法 | 指令（在 `<a>` `<b>` 之後） | 備註 |
| --- | --- | --- |
| `(+ a b)`、`(- a b)` | `fxadd`、`fxsub` | 溢位會觸發 OVERFLOW trap |
| `(- a)` | `fxneg` | |
| `(* a b)`、`(/ a b)`、`(mod a b)` | `fxmul`、`fxdiv`、`fxmod` | 這三條是 `[opt]`。硬體沒做的話由 OS 的 UNIMPL handler 模擬，會慢很多 |
| `(= a b)`、`(< a b)`、`(<= a b)`、`(> a b)`、`(>= a b)` | `fxeq`、`fxlt`、`fxle`、`fxgt`、`fxge` | 結果是 `t` 或 `nil` |
| `(eq? a b)` | `eq` | 比整個 32 位元 |
| `(not a)`、`(null? a)` | `pushnil`、`eq` | |
| `(logand a b)`、`(logior a b)`、`(logxor a b)` | `rand`、`ror`、`rxor` | 見下面說明 |
| `(shl a n)` | `fixraw`、`rshl` | |
| `(shr a n)` | `fixraw`、`rsar`、`settag fixnum` | |

`(+ a b c)` 這種超過兩個運算元的寫法，由左到右兩個兩個做。

位元運算的說明：SLM32 沒有 FIXNUM 版的 AND、OR、移位，只有 raw 版。可以直接拿來用，是因為 FIXNUM 的 tag 是 `000`：

- 兩個 FIXNUM 做 `rand`，低 3 位元是 `000 AND 000`，還是 `000`，結果仍是合法的 FIXNUM。`ror`、`rxor` 同理。
- 左移：tag 過的值再往左移，低 3 位元還是 0。移位量要先用 `fixraw` 變成 raw，因為 `rshl` 讀的是 raw 的數字。
- 右移：高位的資料會掉進低 3 位元，所以最後用 `settag fixnum` 把低 3 位元清成 0。

代價：這幾條不檢查型別，也不檢查溢位。傳進不是 FIXNUM 的值會得到沒有意義的結果，不會觸發 trap。

### 條件和迴圈

`(if <c> <a> <b>)`：

```text
<c>
brnil  L_else
<a>
jmp    L_end
L_else:
<b>
L_end:
```

只有 `nil` 算假，其他值都算真，這和 `brnil` 的定義一致。沒寫 `<b>` 時，`L_else` 後面放 `pushnil`。

`(while <c> <body>...)`：

```text
L_top:
<c>
brnil  L_end
<body>         ; 每個運算式後面接 drop
jmp    L_top
L_end:
pushnil
```

`(and <a> <b>)`：`<a>`、`brnil L_false`、`<b>`、`jmp L_end`、`L_false:` `pushnil`、`L_end:`。

`(or <a> <b>)`：`<a>`、`dup`、`brtrue L_end`、`drop`、`<b>`、`L_end:`。`dup` 是因為 `brtrue` 會把條件 pop 掉，而 `<a>` 的值在為真時就是結果。

`(begin <a> <b> <c>)`：`<a>`、`drop`、`<b>`、`drop`、`<c>`。

為什麼要有 `while`：純 Lisp 用遞迴寫迴圈，每跑一圈多一層 frame，永遠不結束的畫圖迴圈會把 stack 用完。解法有兩個，`while` 或 tail call。`tailcall` 在 SLM32 是 `[opt]`，硬體沒做就要靠 OS 用軟體搬 frame；`while` 只用 `brnil` 和 `jmp`，一定有。所以第一版提供 `while`，不輸出 `tailcall`。

### 區域變數

`(let ((x <e1>) (y <e2>)) <body>...)`：

```text
<e1>
stlocal i
<e2>
stlocal i+1
<body>
```

每個 `let` 變數分到 frame 裡的一格 local。`let` 結束後這幾格可以給後面的 `let` 重用。函式開頭的 `enter n` 一次把最多會用到的格數配好，並全部填成 `nil`。填 `nil` 很重要：GC 掃 stack 時會看到這些格子，裡面不能是垃圾。

`<e1>`、`<e2>` 看不到 `x`、`y`（要等 `<body>` 才看得到），這是一般 `let` 的規則。

### 函式定義

`(define (f a b) <body>...)`：

```text
f:
enter n        ; n 是 0 時省略
<body>
ret
```

`ret` 會把 stack 頂端當成回傳值，丟掉 local、暫存值、frame header 和參數，再把回傳值放回去。所以函式本體照「留一個值」的規則編完，直接接 `ret` 就對了。

### 函式呼叫

呼叫最外層定義的函式 `(f <x> <y>)`：

```text
<y>            ; 參數由右到左編
<x>
call f, 2
```

`call` 規定最後 push 的是第 0 個參數，所以參數要倒著編。compiler 知道 `f` 有幾個參數，數量不對在編譯時就報錯。

呼叫其他東西（變數裡的 closure，或一個會算出 closure 的運算式）`(<g> <x> <y>)`：

```text
<y>
<x>
<g>
callc 2
```

把最外層的函式當成值來用（例如傳給別的函式）：`pushnil`、`makeclosure f`，做出一個沒有 environment 的 closure。

代價（Q&A 可能問）：函式的參數是由右到左計算的，內建運算的運算元是由左到右。兩邊不一致，是因為兩種指令對 stack 順序的要求相反。沒選的做法是參數也由左到右算、再把順序反過來，每次呼叫要多好幾條指令。所以程式不能依賴「參數裡的副作用誰先發生」。

### closure

`(lambda (x) <body>...)`，本體用到外層的變數 `n`、`m`：

```text
; 建立 closure 的地方
<讀 n>         ; ldarg / ldlocal / ldenv，看 n 在外層是什麼
<讀 m>
makeenv 2
makeclosure L_lambda

; 本體，放在外層函式的後面
L_lambda:
enter k
<body>         ; x 用 ldarg 0，n 用 ldenv 0，m 用 ldenv 1
ret
```

沒有用到外層變數時，建立的地方只有 `pushnil`、`makeclosure L_lambda`。

做法是「把值複製進去」：建立 closure 的那一刻，把用到的外層變數的值各複製一份，放進一個 environment 物件。之後 closure 讀的是自己那一份。

這帶來一條限制：**被 closure 抓走的變數不能再用 `set!` 修改**，compiler 遇到就報錯。因為複製之後有兩份，改了其中一份，另一份不會跟著變，程式的行為會和一般的 Lisp 不一樣。要共用可以改的狀態，用全域變數，或把值放進 cons、vector 裡再抓那個 cons。

沒選的做法：

- 每個被抓又被修改的變數都自動包成一格 heap 物件。行為完整，但 compiler 要多一趟分析，也多了 heap 配置。
- environment 一層接一層串起來，不複製。讀外層變數要沿著鏈走，SLM32 的 `ldenv` 只能讀目前這一層。

另一條限制：`lambda` 不能直接呼叫自己。要遞迴就用最外層的 `define`。

### cons 和 vector

| 寫法 | 指令（在參數之後） | 留下的值 |
| --- | --- | --- |
| `(cons a b)` | `cons` | 新的 pair |
| `(car p)`、`(cdr p)` | `car`、`cdr` | |
| `(set-car! p v)`、`(set-cdr! p v)` | `rplaca`、`rplacd` | pair 本身 |
| `(pair? x)`、`(fixnum? x)`、`(char? x)`、`(procedure? x)` | `tagp cons`、`tagp fixnum`、`tagp char`、`tagp closure` | `t` 或 `nil` |
| `(vector-ref v i)` | `objref` | |
| `(vector-set! v i x)` | `objset` | vector 本身 |
| `(vector-length v)` | `objlen` | |
| `(char->integer c)`、`(integer->char n)` | `settag fixnum`、`settag char` | |

`make-vector` 還沒定，見最後一節。問題在 `allocv` 配出來的內容沒有初始化，下一次 GC 之前一定要全部填好。

### 直接讀寫記憶體

I/O 暫存器、frame buffer、SDRAM 都是記憶體位址，Lisp 程式要能碰到。位址用 FIXNUM 表示；spec 把所有位址排在 256 MB 以下，就是為了這個。

`(mem-ref <addr>)`：

```text
<addr>
fixraw
load_32
rawfix
```

`(mem-set! <addr> <v>)`：

```text
<addr>
<v>
fixraw         ; v 變成 raw
swap
fixraw         ; addr 變成 raw
swap
store_32
pushnil
```

這裡的順序是故意的：先把 `<addr>` 和 `<v>` 兩個運算式都算完，才開始轉成 raw。如果先把 `<addr>` 轉成 raw 再去算 `<v>`，而 `<v>` 裡面有函式呼叫，raw 的位址就會留在 stack 上跨過一次可能的 GC，違反下一節的規則。

**32 位元的問題（還沒定）**：FIXNUM 只有 29 位元，但 frame buffer 的一個字是 8 個像素共 32 位元，SDRAM 一次也讀 32 位元。`rawfix` 遇到裝不下的值會觸發 OVERFLOW。所以只靠上面兩個寫法，Lisp 程式畫不出完整的 8 個像素。提案是再加三個寫法，把一個字拆成兩個 16 位元來處理：

| 寫法 | 意思 |
| --- | --- |
| `(mem-hi <addr>)` | 讀一個字，回傳高 16 位元 |
| `(mem-lo <addr>)` | 讀一個字，回傳低 16 位元 |
| `(mem-set2! <addr> <hi> <lo>)` | 寫入 `hi × 65536 + lo` |

代價是讀一個完整的字要 load 兩次，讀 SDRAM 時特別慢。這會影響 TinyLM 怎麼讀權重，要和寫 TinyLM 的人一起定。

## 和 GC 的約定

SLM32 的 raw value liveness rule：raw value 不能跨過可能觸發 GC 的指令留在 stack、local、參數或 environment 裡。硬體不檢查，要 compiler 保證。

compiler 靠結構保證，不用另外分析：

- raw value 只出現在一個樣式的內部，例如 `fixraw` 到 `store_32` 之間。
- 每個樣式都是先把所有子運算式編完，才開始產生 raw value；產生之後到用掉之前，沒有 `cons`、`alloc`、`makeenv`、`makeclosure` 和任何 `call`。
- 樣式結束時留在 stack 上的一定是 tagged value。

所以任何會觸發 GC 的指令執行時，stack 上屬於這支程式的值都是 tagged 的。frame header 裡的 saved FP、return PC、argc 是 raw 的，那是硬體放的，GC 要照 frame layout 跳過它們，這是 GC 的工作。

compiler 對 OS 的假設（要和寫 GC 的人確認，剛好是同一個人）：

- GC 只在這個 task 自己執行到會配置的指令時發生。vblank 切換 task 不會去回收被切走的 task。
- GC 的 root 是 operand stack、全域區和 `ENV`。

## 需要 assembler 配合的事

assembler 還沒有放進 repo，但寫法已經有提案，見 [assembler.md](assembler.md)。compiler 原本的四個要求和那份提案的答案：

- **label 可以用哪些字元**：只有英文字母、數字、`_`、`.`，不能用數字開頭。Lisp 的名字會有 `-`、`?`、`!`，compiler 要自己換掉（例如 `make-adder` 換成 `make_adder`），並檢查換完會不會撞名（`make-adder` 和 `make_adder` 同時存在）。
- **`call f, 2`、`settag char`、`tagp cons` 這些寫法**：assembler 照規格檔每條指令的寫法收，都支援。
- **多支程式和 OS 怎麼合成一份 `.hex`**：所有檔案一次交給 assembler，共用一份 label 表，重複的 label 會報錯。所以 compiler 自動在每個 label 前面加程式的名字。
- **程式碼超過 64 KB 的檢查**：由 assembler 做，因為只有它知道最後的位址。

本檔例子裡的寫法（`;` 註解、`名字:` 當 label、逗號分開運算元）和那份提案一致。

## 需要 OS 配合的事（都還沒定）

- **程式從哪裡開始**：compiler 會產生一個起始 label。提案是在那裡先呼叫一個設定全域變數初始值的函式，再呼叫程式的 `main`。
- **`main` 回傳之後做什麼**：停住、重跑，還是通知 OS，要 OS 決定。
- **全域區多大**：compiler 知道程式用了幾個全域變數，要有辦法告訴 OS，OS 才能設 `GB` 並留空間。
- **stack 和 heap 多大**：由 OS 決定，compiler 不管。

## 例子

用和專題無關的階乘函式說明。原始碼：

```lisp
(define (fact n)
  (if (< n 2)
      1
      (* n (fact (- n 1)))))
```

編出來的指令（註解的寫法只是示意）：

```text
fact:
    ldarg 0          ; n
    pushi 2
    fxlt             ; (< n 2)
    brnil fact_L1
    pushi 1          ; 條件為真的結果
    jmp   fact_L2
fact_L1:
    ldarg 0          ; * 的左邊：n
    ldarg 0          ; fact 的參數 (- n 1)
    pushi 1
    fxsub
    call  fact, 1    ; 回來後 stack 頂端是 (fact (- n 1))
    fxmul
fact_L2:
    ret
```

可以對照的地方：

- 每個運算式做完都剛好多一個值。`call` 回來時，`ret` 已經把那一個參數丟掉、換成回傳值。
- `*` 的左邊 `n` 在呼叫 `fact` 之前就放在 stack 上。它是 tagged 的，所以跨過 `call` 沒有問題。
- 沒有 `let`，所以沒有 `enter`。
- 這個函式每遞迴一次多一層 frame，這是遞迴本來的代價，不是 compiler 的問題。

## 怎麼測（寫的時候）

- 每一種寫法一個小程式，經過 assembler，在 SLM32 模擬器上跑，比對最後留下的值。
- 故意寫錯的程式（沒定義的名字、參數數量不對、修改被抓走的變數）要在編譯時報錯。
- 一個會一直配置的程式，確認 GC 發生之後結果還是對的。這同時測到「和 GC 的約定」。

## Q&A 可能會問的取捨

| 問題 | 答案的方向 |
| --- | --- |
| 為什麼堆疊機適合當 Lisp 的編譯目標 | 巢狀的運算式照「先算子運算式、再做運算」的順序輸出，就是堆疊機的指令順序，不用分配暫存器 |
| 為什麼每個運算式要剛好留一個值 | 每種寫法可以單獨編，分支兩邊的 stack 高度一定一樣 |
| 為什麼參數由右到左算 | `call` 規定第 0 個參數最後 push；反過來做每次呼叫要多幾條指令 |
| closure 為什麼用複製的 | `makeenv` 一條指令就做完，讀取是一條 `ldenv`。代價是被抓走的變數不能修改 |
| 位元運算為什麼可以用 raw 指令 | FIXNUM 的 tag 是 `000`，AND、OR、XOR、左移都不會弄髒低 3 位元 |
| raw value 規則怎麼保證 | 靠樣式的寫法：子運算式全部算完才產生 raw value，用掉之前不放會觸發 GC 的指令 |
| 為什麼有 `while` 而不是 tail call | `tailcall` 是 `[opt]`，`while` 只用一定有的指令 |

## 要決定的事

要全組決定：

- [ ] Lisp compiler 能不能用 AI 寫（spec 的提案是可以，還沒同意）
- [ ] 讀寫 32 位元的字用什麼寫法（影響 TinyLM 和畫圖的程式）

負責人決定：

- [ ] 語法用 Scheme 的名字（`define`、`set!`、`begin`，本檔暫用）還是 Common Lisp 的名字（`defun`、`setq`、`progn`）。本檔暫用 Scheme 的名字，因為函式和變數共用一種名字，呼叫 closure 不用另外寫 `funcall`
- [ ] compiler 用什麼語言寫。開發環境有 Python 和 Rust；assembler 的提案是用 Rust，和它用同一種語言的話可以共用讀規格檔的程式
- [ ] 原始碼放哪個資料夾（[project-structure.md](project-structure.md) 寫著還沒定）
- [ ] `make-vector` 怎麼把內容填好：compiler 直接輸出一段填值的迴圈，或另外寫一個用 Lisp 寫的小函式庫。後者是在 SLM32 上跑的程式，照提案要自己寫
- [ ] 之後要不要輸出 `tailcall`
- [ ] 上面「需要 OS 配合的事」
- [ ] 換掉 `-`、`?`、`!` 的規則，和 label 前面加的程式名字怎麼寫（assembler 那一邊的答案見 [assembler.md](assembler.md)）

---

本檔由 Claude 依 2026-12-08 與 Brian Duan 的討論起草。內容是設計提案，沒有包含 compiler 的程式碼。
