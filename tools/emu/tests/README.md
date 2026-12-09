# 模擬器的測試

這個資料夾放模擬器的測試，可以用 AI 寫（[ai-policy.md](../../../docs/ai-policy.md)）。模擬器本身在 `../src/`，由負責人自己寫。

## judge

`judge.rs` 對 `cases/` 裡的每個測試執行一次模擬器，把結果和答案比：

1. 執行 `emu [args 裡的參數] prog.hex`，工作目錄是那個測試的資料夾。
2. stdout 要和 `expected.out` 一個字都不差，狀態碼要等於 `expected.code`。輸出的格式見 [emulator.md](../../../docs/emulator.md) 的「終端機的輸出和狀態碼」。
3. 一個測試跑超過 10 秒就停掉，算失敗。這只是防止模擬器卡在無窮迴圈。
4. 全部跑完才報告。失敗的測試印出狀態碼、第一行不一樣的地方、兩份完整的 stdout 和 stderr。

stderr 不比對，模擬器可以在那裡印任何東西。

```bash
cd tools
cargo test -p emu --test judge                           # 全部
cargo test -p emu --test judge -- --nocapture            # 通過的測試也列出來
JUDGE_CASE=trap cargo test -p emu --test judge           # 只跑資料夾名稱含有 trap 的
```

模擬器要有一個叫 `emu` 的執行檔（`src/main.rs`），judge 才編譯得過。

## 一個測試

`cases/<名稱>/` 裡有：

| 檔案 | 內容 |
| --- | --- |
| `prog.hex` | 程式。`$readmemh` 的格式，一行一個 32 位元的字，第 N 行在位址 `4 × N`。開頭的註解寫這個測試在測什麼，每一行後面寫位址和原本的指令 |
| `expected.out` | 照規格檔手算的 stdout |
| `expected.code` | 預期的狀態碼 |
| `args` | （可以沒有）多給模擬器的參數，用空白隔開 |

assembler 還沒寫好，所以 `prog.hex` 是手寫的機器碼。每個字的最高 8 位元（opcode）都用一支一次性的腳本對過規格檔的編碼（當時是 `slm32-v0.2.4.txt`，之後改成 TOML 格式的 [slm32-v0.2.4.toml](../../../docs/slm32-v0.2.4.toml)，編碼沒有變）；運算元和答案是照規格檔手算的，沒有拿任何模擬器的輸出當答案。

答案不能從模擬器的輸出複製過來。那樣模擬器讀錯規格時，答案會跟著錯（emulator.md 的「怎麼測」）。

## 會用到 trap 的測試

名稱是 `trap_` 開頭的和 `double_fault`，位址 `0x00` 到 `0x40` 是 trap 進入點表：

- `0x00`（reset）：`jmp 0x0044`，跳到程式開頭。
- `0x04` 到 `0x40`（第 1 到 16 號）：都是 `halt`。

進入 trap 之後馬上停在那個進入點，最後的狀態就看得到 `CAUSE`、`EPC` 和 `status` 的 in_trap 位元，「停在哪個位址」也告訴你跳到了第幾號進入點（位址 ÷ 4）。程式從 `0x44` 開始。

## 每個測試在測什麼

| 測試 | 測什麼 | 答案的重點 |
| --- | --- | --- |
| `halt_only` | reset 後的狀態 | `PC` = 0 所以停在 0；`SP` = `0x00010000`、`FP` = 0、`status` = 0、`tvec` = 0；其他暫存器沒設定過，印 `-` |
| `pushi_fxadd` | `pushi` 轉成 FIXNUM、`fxadd` | 1 → `0x08`、2 → `0x10`，相加得 `0x18`；push 一次 `SP` 加 4 |
| `pushi_negative` | 負的立即值、`fxneg` | `pushi -1` 先 sign extend 再左移 3 位 → `0xfffffff8`；`fxneg` → `0x08`；最小的 S16 `-32768` → `0xfffc0000` |
| `stack_ops` | `rot`、`swap`、`over` 的方向 | 1 2 3 → 2 3 1 → 2 1 3 → 2 1 3 1。stack 從底印到頂 |
| `rdreg_sp` | `SP` 指下一個空格；`rdreg sp` push 執行前的 `SP` | push 一個值後 `SP` = `0x00010004`，`rdreg sp` push 的就是它 |
| `store_load_abs` | `store_abs`、`load_abs` | 寫到 `0x1000` 再讀回來是 `0x38`。`0x1000` 不在 `.hex` 裡，所以也測「寫過的字算有內容」，不會被「讀沒初始化的記憶體」擋下來 |
| `countdown_out` | 迴圈、`fxeq`、`brnil`、`out` | 印出 `0x18`、`0x10`、`0x08`；不相等得 NIL，跳回去；相等得 T，往下執行到 `halt` |
| `call_ret` | `call` 建 frame、`ldarg`、`ret` 拆 frame | 先把 `ENV` 設成 NIL，`call` 才不會存到沒設定過的 `ENV`。`ret` 之後 `FP` 回到 0、`SP` = `0x00010004`、stack 只剩結果 `0x30`（5 + 1） |
| `trap_overflow` | `fxadd` 溢位；fault 是 precise | 用 raw 指令拼出最大的 FIXNUM `0x7ffffff8` 再加 1。`CAUSE` = 2、`EPC` = `fxadd` 自己的位址、停在 `0x08`；兩個運算元還在 stack 上 |
| `trap_unimpl_reserved` | 規格檔沒定義的 opcode 觸發 UNIMPL | `0x2c` 是保留的 opcode。`CAUSE` = 9、`EPC` = 出錯的那條、停在 `0x24` |
| `trap_bad_frame` | `FP` = 0 時 `ret` 觸發 BAD_FRAME | `CAUSE` = 8、停在 `0x20`；`ret` 沒有拿走 stack 頂端的值 |
| `trap_instruction` | `trap` 指令的 `EPC` 是下一條 | `trap 5`：`EPC` = `0x48`（硬體 fault 的話會是 `0x44`）、停在 `0x14` |
| `double_fault` | 在 trap 裡再出錯就停機 | UNIMPL 的進入點放 `ret`，`FP` = 0 再觸發 BAD_FRAME。`CAUSE` 是第二次的 8、`EPC` 保留第一次的 `0x44`；第一行是 `double fault at 0x00000024`，狀態碼 1 |

## 還沒有的測試

下面這些要等格式或功能先定，emulator.md 的「怎麼測」列了完整的清單：

- 模擬器怎麼找到規格檔和設定檔還沒定。如果是用參數給，judge 要改成每個測試都加上那些參數。
- `wrreg sp` 換過 stack 之後，最後的狀態怎麼印 stack 還沒定。現在的答案都假設 stack 底是 `0x00010000`。
- 「比硬體嚴格的檢查」：`error at` 後面的原因怎麼寫已經定了（emulator.md 的「終端機的輸出和狀態碼」），測試還沒寫。
- 指令數上限：參數的名字還沒定。
- `[opt]` 指令的開關、腳本檔：第二版才有。
- 畫面存成圖檔、vblank 中斷：圖檔的格式和設定檔還沒定。
- LED、七段：印出來的那一行格式還沒定。
