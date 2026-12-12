# SLM32 IDE

網頁上的 SLM32 組合語言編輯器和除錯器，給寫組合語言的組員用：寫程式、組譯、逐步執行、下中斷點，邊跑邊看暫存器、stack 和 frame、記憶體、畫面、LED 和七段。

組譯和執行都是專題自己的 assembler（`tools/asm/`）和模擬器（`tools/emu/`），編成 WebAssembly 在瀏覽器裡跑。IDE 自己不決定指令怎麼組譯、怎麼執行，所以 IDE 裡的結果和指令列的 `asm`、`emu` 一樣。

本資料夾是 AI 寫的工具，見 [docs/ai-policy.md](../../docs/ai-policy.md) 的「SLM32 IDE」那一列。

## 怎麼打開

**只用、不改 IDE：** 打開 <https://slm32.justaslime.dev/ide/>。這是 `main` 上最新的 assembler、模擬器和 IDE（見下面的「部署」）。

**離線用：** 拿一份 `slm32-ide.html`（下面的「建置」會產生，在 `tools/ide/dist/`），用瀏覽器直接打開。所有東西都在這一個檔案裡，不用裝 Rust，也不用開伺服器。

**改 IDE 時：** 建置後在 repo 根目錄開一個本機伺服器，再打開 <http://localhost:8000>：

```bash
python3 -m http.server -d tools/ide/web 8000
```

瀏覽器不從 `file://` 讀 `.wasm`，所以 `web/index.html` 要經過伺服器打開；`dist/slm32-ide.html` 沒有這個限制。

## 建置

```bash
nix shell nixpkgs#lld -c tools/ide/build.sh --single
```

- 不加參數只產生 `web/ide.wasm`。加 `--single` 另外產生 `dist/slm32-ide.html`；加 `--site` 另外產生 `site/ide/`，是部署上網站的檔案。
- 需要 cargo、rustc（含 `wasm32-unknown-unknown`，nix 的 rustc 已經有）和連結 wasm 用的 `lld`。開發環境（`flake.nix`）目前沒有 `lld`，所以上面用 `nix shell nixpkgs#lld` 臨時借用。
- 這些產物都不進版控（`.gitignore`）。

## 部署

網站 <https://slm32.justaslime.dev/ide/> 是一個 Cloudflare Worker（設定在 [wrangler.toml](wrangler.toml)）。它沒有程式，只放 `build.sh --site` 產生的靜態檔，而且只接 `slm32.justaslime.dev/ide*` 這個路徑，網域其他地方不受影響。

部署由 GitHub Actions 做（[.github/workflows/ide.yml](../../.github/workflows/ide.yml)）：`main` 上有改到 `tools/` 或指令集檔（`docs/slm32-*.toml`）的 push 時，先跑 `tools/` 的全部測試，通過才建置並部署。也可以在 Actions 頁面手動執行。

它需要 repo 的兩個 secret：

- `CLOUDFLARE_API_TOKEN`：Cloudflare 的 API token。可以從「Edit Cloudflare Workers」範本建立，帳號和 zone 限定在自己的帳號和 `justaslime.dev`。至少要有這三個權限：
  - Account → Workers Scripts: Edit（上傳 Worker）
  - Zone → Workers Routes: Edit（設定 `/ide*` 路由）
  - Zone → Zone: Read（wrangler 用 `zone_name` 找 zone）
- `CLOUDFLARE_ACCOUNT_ID`：Cloudflare 帳號 ID。

網站是公開的，拿到網址的人都能用。程式只在瀏覽器裡跑，不會把組合語言送到伺服器。

## 用法

| 動作 | 按鈕 | 鍵盤 |
| --- | --- | --- |
| 組譯並載入 | Assemble & load | Ctrl+Enter（macOS 也可以用 ⌘+Enter） |
| 從 reset 重新載入同一個程式 | Reset | |
| 執行／暫停 | Run | F5 |
| 執行一條指令 | Step | F11 |
| 跳過一個 `call`／`callc`（跑到它回來） | Over | F10 |
| 跑到目前的函式回去 | Out | Shift+F11 |
| 下或取消中斷點 | 點清單裡的位址 | |

- **檔案**：每個分頁是一個檔案，存在瀏覽器的 localStorage 裡（關掉再開還在；換瀏覽器就沒有）。分頁前面的 ● 表示要組譯，點一下變成 ○ 就不組譯。幾個 ● 的檔案照分頁順序合成一個程式，和 `asm -o out.hex a.asm b.asm` 一樣。用 Open… 或 Example 開的新檔案會自動成為唯一的 ●。Save 把目前的檔案下載回電腦。
- **Load .hex…**：直接載入一份 `.hex`（例如 `tools/emu/demo/` 的 demo），沒有 label。
- **Speed**：執行時每畫一次畫面跑幾條指令。「1 vblank / frame」是每次 84,000 條，也就是模擬器的一次 vblank。
- **--min**：和 `emu --min` 一樣，`[opt]` 的指令和 `out` 觸發 UNIMPL，和最小版的 CPU 一樣。切換時會重新載入。
- **Problems**：組譯錯誤。點一下跳到那一行；行號欄也會標紅。
- **Output**：`out` 印出的值（同時顯示 tagged value 的意思），和停機、錯誤的訊息。
- **History**：最近 64 步執行過的指令，vblank 中斷的進入也列在裡面。

右邊的面板：

- **Registers**：PC 和 10 個系統暫存器；上一步改過的變黃色，沒寫過的顯示 unset。下面一行是 STATUS 的 IE、in_trap，CAUSE 的名字，離下一次 vblank 還有幾條指令。
- **Call stack**：從 FP 沿著 saved FP 往回找的每一層 frame：在哪個函式（最近的 label）、argc、回到哪裡。點一下在清單裡找到它。
- **Stack**：operand stack，頂端在上面。frame header 的四格（saved FP、saved ENV、return PC、argc）和參數會標出來；header 裡的 raw 值不當成 tagged value 解讀。
- **Screen**：預設顯示板子會顯示的那張 frame buffer（display task 的前面那張）；也可以選任何一個 task 的前面或後面那張，看還沒交換的畫面畫到哪裡。
- **Board**：HEX0–HEX5、LEDR、SW。點開關可以改 `SW` 的值，程式讀 `0xFF00` 就會讀到。HEX 的位元是 0 亮（[interfaces.md](../../docs/interfaces.md)），所以 reset 後全部亮。
- **Memory**：主記憶體，16 行 × 4 個字。沒寫過的字顯示 `········`。
- **Inspector**：點 stack 或記憶體裡的 cons／object／closure 值，看它指到的內容：cons 的 car、cdr；object 的 header（type、flags、長度）和內容。

## 目前做不到的事

- **中斷點不能下在原始碼的行上，執行時也不標出原始碼的行。** 這要 assembler 輸出「位址 → 檔名和行號」的對照表（[assembler.md](../../docs/assembler.md) 的「輸出」，格式還沒定），是 assembler 的核心邏輯，由負責人自己寫。在那之前看反組譯的清單；label 會顯示在清單裡。
- **記憶體只讀得到主記憶體。** 模擬器的 I/O、frame buffer、SDRAM 的 `peek` 還沒做（`todo!()`）；frame buffer 用 Screen 看，I/O 用 Board 看。
- **KEY 不能按。** 模擬器讀 `KEY` 一律回傳兩個鍵都沒按。
- **沒有 SDRAM 資料檔。** 讀 SDRAM 會和 `emu` 沒給資料檔時一樣停下來。

## 怎麼運作

```
web/ide.js ──JSON──▶ src/lib.rs (handle) ──▶ asm::assemble          組譯
   (畫面)    ◀─JSON──      │                └─▶ session.rs ──▶ emu::run::step   執行一步
                          └─ ide_frame ──▶ frame buffer 的像素
```

- `src/lib.rs`：網頁每次送一個 JSON 請求（`assemble`、`load`、`run`、`state`、`mem`、`inspect`、`breakpoints`、`switch`），回一個 JSON。這一層也整理各個面板要顯示的資料。WebAssembly 的介面不用 wasm-bindgen：網頁把請求寫進 wasm 的記憶體，呼叫 `ide_call`，再讀回答案。frame buffer 的像素一張 76,800 bytes，另外用 `ide_frame` 直接讀。
- `src/session.rs`：一次除錯的狀態。執行只呼叫 `emu::run::step`，也就是 `emu` 指令主迴圈的同一圈；這裡只決定什麼時候停：中斷點、「跑到 PC 是某個位址而且 FP 是某個值」（Over 和 Out 都是這種）、停機。
  - 中斷點在每一步之前檢查，但跳過第一步，所以停在中斷點上按 Run 會繼續往下跑。
  - Over：下一條是 `call`／`callc` 時，跑到 PC = 這條的位址 + 4 而且 FP 和現在一樣，也就是同一層的下一條指令；遞迴呼叫回到同一個位址時 FP 不同，不會停錯。不是 call 就只跑一步。
  - Out：跑到 PC = 這一層的 return PC、FP = saved FP，也就是 `ret` 回到呼叫者之後。
  - `out`：模擬器在網頁裡印不出東西，所以 session 在執行 `out` 之前讀 stack 頂端，執行成功才記下來。
- `src/disasm.rs`：把機器碼轉回組合語言，名字來自 isa crate 的表。只給人看。
- `src/value.rs`：把一個字當成 tagged value 解讀（規格檔的 tag 編碼）。
- `web/`：`index.html`、`style.css`、`ide.js`，沒有用任何框架或外部套件；`examples/demo.asm` 是範例程式。

Rust 的 panic（模擬器或 IDE 的 bug）在 wasm 裡會中止執行。網頁會顯示 panic 訊息，重新建立一份 wasm，按 Reset 可以重新載入。

## 測試

```bash
cd tools && cargo test -p ide
```

- `tests/session.rs`：照網頁的方式送 JSON 請求。測範例程式的 `out`、中斷點停下來和繼續、Over 跑完整個遞迴、Out 回到呼叫者、stack 的 frame 註記和 raw 值、停機和模擬器報錯後停住、語法錯誤和語義錯誤的位置、記憶體各區、cons 和 object 的 Inspector、`--min` 時 `out` 觸發 UNIMPL 而不印出、Board 設的 SW 程式讀得到、`.hex` 的讀法。
- `tests/views.rs`：反組譯的名字和 label、tagged value 的解讀。

指令本身做得對不對是模擬器的事，由 `tools/emu/tests/` 的 judge 檢查。
