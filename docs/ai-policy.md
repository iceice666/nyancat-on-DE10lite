# AI 使用政策

> 本檔是 AI 使用政策的正式版本，內容以 repo 為準。最早匯出自[原文件](https://claude.ai/artifact/DV2JxJEBGfeahHRjarKbXk)的「AI 使用政策」分頁（2026-12-05），之後的修改都在 repo 進行。專題規格見 [spec.md](spec.md)。

助教補充說明：整個期末專題都可以用 AI agent，程式碼、文件、簡報都可以。但 Q&A 會假設每個人對自己的子模組非常了解，從架構設計到 RTL 實作的取捨都可能被問，講不出合理的理由分數會非常低。所以本組訂得比課程嚴格：Verilog 和 testbench 仍由組員自己寫，assembler、模擬器、Lisp compiler 和 OS 本體也由負責人自己寫；AI 用在文件、簡報、行政工作、這些軟體的測試、轉檔工具，和 OS 以外的程式；這四個軟體裡不改行為的機械性改動也可以交給 AI，核心邏輯不行。用過 AI 都要在報告註明工具與用途。

## 哪些可以、哪些不行

判斷標準只有一條：**Verilog 和 testbench 由負責的組員自己寫，而且要講得出每個設計取捨的理由。** 2026-12-09 起，同一條標準也用在四個軟體上：assembler、SLM32 模擬器、Lisp compiler 和 OS 本體，由負責人自己寫；用來檢查它們的測試可以用 AI 寫。OS 以外、在 SLM32 上跑的程式不限制。同一天稍晚放寬：這四個軟體裡的機械性改動可以用 AI 做，負責人自己寫的只剩核心邏輯，兩者的界線見下表和使用規則 9。下表沒有列到的用途，動手前先問。下表的「禁止」是本組自訂的規則，不是課程規定。

| 等級 | 用途 | 說明 |
| --- | --- | --- |
| 允許 | 查資料 | Verilog 語法、DE10-Lite 腳位、VGA 時序、SDRAM datasheet 的意思、Quartus 操作 |
| 允許 | 除錯 | 貼錯誤訊息、warning、模擬結果，問 AI 可能的原因；修正自己打，而且要能解釋 |
| 允許 | 解釋概念 | latch 怎麼產生、跨時脈域為什麼要同步、burst 怎麼運作 |
| 允許 | 規劃文件 | spec、介面規劃、方塊圖 |
| 允許 | commit message、PR 說明 | 可以用 AI 寫。commit 仍要在開發中持續提交，助教會看紀錄 |
| 允許 | 報告、簡報 | 可以用 AI 起草和潤飾。數據用實際量測的結果，內容自己要能講解 |
| 允許 | GIF 轉 .hex 腳本 | 一次性的工具，不是 RTL |
| 允許 | coding agent 寫入文件類檔案 | Codex、Claude Code 這類工具可以直接寫入 Markdown、圖、報告這類非程式碼檔案 |
| 允許 | assembler、模擬器、Lisp compiler、OS 的測試 | 測試程式和測試資料可以用 AI 寫，coding agent 可以直接寫入。負責人要讀過，講得出每個測試在測什麼（2026-12-09 加） |
| 允許 | 測試用的組合語言程式 | CPU 的指令測試程式：每條指令、每種 trap 各測一次的那些。載入程式、檢查結果的 testbench 是 Verilog，仍然禁止（2026-12-09 加） |
| 允許 | OS 以外、在 SLM32 上跑的程式 | 彩虹貓、Bad Apple 播放程式、TinyLM，組合語言和 Lisp 都算。不限制；用了 AI，負責人要讀過，講得出程式怎麼運作（2026-12-09 加） |
| 允許 | Bad Apple 壓縮工具 | 把影片轉成放進 SDRAM 的資料，和 GIF 轉 .hex 腳本是同一類。負責人要讀過、測過，講得出壓縮的方法（2026-12-09 加） |
| 允許 | assembler、模擬器、Lisp compiler、OS 本體的機械性改動 | 只有兩種：不改程式行為的結構調整（拆檔、搬程式、改名、`mod`／`use`、格式化），和把 spec、指令集檔裡已經定好的表照抄成程式（例如錯誤表變成錯誤的 enum 和錯誤訊息、常數）。表沒寫清楚的地方 AI 不補，由負責人決定。coding agent 可以直接寫入（2026-12-09 加） |
| 禁止 | 產生或改寫 Verilog | 所有 `.v`、`.sv`，包括平台模組、範本、圖層、FSM |
| 禁止 | 產生 testbench | testbench 屬於繳交的原始碼，包括 `.ppm` 輸出框架 |
| 禁止 | 產生或改寫 assembler、SLM32 模擬器、Lisp compiler 的核心邏輯 | 決定程式怎麼運作的部分：解碼和執行指令、什麼時候報錯、assembler 的解析和編碼、compiler 產生指令。由負責人自己寫，AI 只解釋。測試和機械性改動不在此限，見上面「允許」（2026-12-09 加） |
| 禁止 | 產生或改寫 OS 本體的核心邏輯 | 兩塊都算。OS 核心：trap 的進出、排程器、task 切換、GC、UNIMPL 的 handler。OS 的 I/O 程式：讀按鈕、七段的二進位轉十進位、切換顯示的 task。由負責人自己寫，AI 只解釋。測試用的程式和機械性改動不在此限（2026-12-09 加） |
| 禁止 | coding agent 寫入程式碼檔案 | Codex、Claude Code 這類工具不能寫入或修改 `.v`、`.sv` 和 testbench |
| 禁止 | 複製 AI 產生的 Verilog 或 testbench 再小改 | 改過還是 AI 產生的 |
| 禁止 | 產生或改寫專題模組的 Spade 程式和測試 | `playground/spade/` 比照 Verilog 和 testbench。AI 寫的 Spade 再手動翻成 Verilog，等於 AI 產生的 Verilog |

## 使用規則

1. **除錯時**：把錯誤訊息、warning 或模擬結果貼給 AI，問「可能是什麼原因」。看懂原因後自己改，不要直接貼 AI 給的程式碼。
2. **coding agent**：可以讀程式、解釋錯誤，也可以寫入文件類檔案、測試、轉檔工具，和四個軟體裡的機械性改動；不能讓它寫入或修改 .v、.sv 和 testbench，也不能寫 assembler、模擬器、Lisp compiler 和 OS 本體的核心邏輯。
3. **平台的範本與 testbench 框架**：由平台負責人自己寫。組員照範本寫自己的模組，範本本身也是人寫的。
4. **看不懂就不要用**：Q&A 會問到你交出去的每一行，AI 的解釋你講不出來，就等於沒學會。
5. **記錄 AI 產生的內容**：AI 寫出來、進了 repo 或要交出去的東西才在下面的紀錄表加一列，例如文件、圖、簡報、報告、測試、工具、程式，包括機械性改動。查資料、解釋概念、除錯時說明原因、看程式指出問題不用逐次記，commit message 和 PR 說明也不用。報告的「AI 使用說明」從紀錄表整理，再用一句話概括沒有逐次記的用途，例如「用 Claude Code 查資料、解釋概念、協助除錯（只說明原因，修正由組員自己做），並起草 commit message」。（2026-12-09 改）
6. **Spade 草稿區**：可以先在 `playground/spade/` 用 Spade 驗證自己的想法，再自己手寫成 Verilog。不要把編譯器產生的 `build/spade.sv` 複製進 `rtl/`；Spade 測試通過也不代表 Verilog 正確，Verilog 版本仍要有自己的 testbench。coding agent 可以設定草稿區的工具（dev shell、`swim.toml`、指令），不能寫專題模組的 Spade 和測試。
7. **助教的答覆**：整個專題都可以用 AI agent，程式碼、文件、簡報都可以（2026-12-05 記錄）。原本「先問助教」的幾列已改為允許；剩下的「禁止」是本組自訂。
8. **軟體的規則（2026-12-09）**：政策表原本沒有列 assembler、模擬器、Lisp compiler、OS 和各個程式。Brian 在 2026-12-09 加上：assembler、模擬器、Lisp compiler 和 OS 本體自己寫；它們的測試、測試用的組合語言程式、Bad Apple 壓縮工具可以用 AI 寫；OS 以外的程式不限制。OS 本體包含 OS 核心和 OS 的 I/O 程式。它取代 spec v11 的提案「電腦上跑的工具可以用 AI 寫」。理由和代價見 [spec.md](spec.md) 的「哪些軟體可以用 AI 寫」。
9. **機械性改動和核心邏輯（2026-12-09）**：Brian 在同一天稍晚放寬規則 8：四個軟體裡的機械性改動可以用 AI 做，只有核心邏輯自己寫。這條只用在四個軟體，Verilog、testbench 和 Spade 照舊完全不用 AI。判斷方法：改動前後程式的行為一樣，或內容是照抄 spec、指令集檔裡已經定好的表，就是機械性改動；要做任何決定的就是核心邏輯。以錯誤表為例，把表抄成 enum 和錯誤訊息是機械性改動；哪一條指令在什麼情況回傳哪一個錯誤是核心邏輯。機械性改動和負責人自己的改動分開 commit，commit message 寫明是 AI 做的機械性改動，助教看 commit 紀錄時分得出來。

## AI 使用紀錄

AI 產生的內容才加一列（見使用規則 5），最新的放最上面。報告要註明「使用的工具與用途」，就從這張表整理。

| 日期 | 組員 | 工具 | 用途 | 相關檔案或 commit |
| --- | --- | --- | --- | --- |
| 2026-12-09 | [Brian Duan](https://github.com/iceice666) | Claude Code | 寫模擬器的 judge 測試，測 raw memory 位址沒對齊觸發 ALIGNMENT trap，而且是 precise fault：`trap_load_abs_misaligned`（沒有 push）、`trap_store_abs_misaligned`（沒有 pop）。答案照規格檔手算，機器碼用一次性的腳本對過規格檔；tests/README 補上這兩個測試。看程式指出 `load_abs`、`store_abs` 丟掉了 `trap()` 回傳的結果，指令照樣做完、PC 多加 4（修正由 Brian 自己做）。另外幫 Brian commit 他自己寫的 `load_abs`、`store_abs`，commit message 由 AI 起草 | tools/emu/tests/；commit 1b850a7、bcf833e |
| 2026-12-09 | [Brian Duan](https://github.com/iceice666) | Claude Code | 寫模擬器的 judge 測試，測 `iret` 正常返回：`trap_iret`（回到 `EPC`、清掉 in_trap、IE 不變，之後再 trap 是正常進入，不是 double fault）和 `iret_not_in_trap`（`iret` 不檢查 in_trap，只跳到 `EPC`）。答案照規格檔手算，機器碼用一次性的腳本對過規格檔；tests/README 補上這兩個測試。另外幫 Brian commit 他自己寫的 `iret`，commit message 由 AI 起草 | tools/emu/tests/；commit 593058f、9d91f19 |
| 2026-12-09 | [Brian Duan](https://github.com/iceice666) | Claude Code | 依 Brian 的決定改 emulator.md：在 trap 裡執行 `trap` 指令算 double fault（印 `double fault at`，狀態碼 1），寫上依據和沒選的做法。寫 judge 測試 `double_fault_trap`：第二次 trap 時 `CAUSE` 是第二次的值、`EPC` 保留第一次的值。答案照規格檔手算，機器碼用一次性的腳本對過規格檔；tests/README 補上這個測試。另外幫 Brian commit 他自己寫的 `trap` 指令和 `wrreg` 的修正，commit message 由 AI 起草 | docs/emulator.md、tools/emu/tests/；commit 1708f51、93381f3、2811777、9c17397 |
| 2026-12-09 | [Brian Duan](https://github.com/iceice666) | Claude Code | 寫模擬器的 judge 測試，測 `wrreg` 的規則：`wrreg tvec` 觸發 INVALID，而且是 precise fault（`trap_wrreg_tvec`）；`wrreg status` 只寫 IE，in_trap 和保留的位元忽略寫入，trap 外（`wrreg_status`）和 trap 裡（`trap_wrreg_status_in_trap`）各一個。答案照規格檔手算，機器碼用一次性的腳本對過規格檔；tests/README 補上這三個測試。另外幫 Brian commit 他自己寫的 `rdreg`、`wrreg`，commit message 由 AI 起草。看程式指出 `wrreg` 會先讀目標暫存器，寫入沒設定過的暫存器會被擋下來（修正由 Brian 自己做） | tools/emu/tests/；commit e0dd550、c280e72 |
| 2026-12-09 | [Brian Duan](https://github.com/iceice666) | Claude Code | 依 Brian 的指示以本檔為準，改寫 AGENTS.md 的 git 規則：使用者要求時，AI 也可以幫使用者 commit 自己寫的 Verilog、testbench 和核心邏輯，commit message 照實寫成使用者的改動，使用者的改動和 AI 寫的東西分開 commit。AI 仍然不寫這些。同時幫 Brian commit 他自己寫的模擬器改動（狀態碼和錯誤原因），commit message 由 AI 起草。本檔的政策沒有變 | AGENTS.md；commit 2b75675、6ea5e7d |
| 2026-12-09 | [Brian Duan](https://github.com/iceice666) | Claude Code | 對照 emulator.md 檢查模擬器的錯誤輸出和狀態碼，指出不符合的地方（修正由 Brian 自己做）。寫模擬器的 judge 測試：狀態碼 2 的 9 個（沒初始化的取指令和讀取、`pc`／`gb`／`pushptr` 沒對齊、`hp`／`epc`／`gb` 沒設定、讀只能寫的 I/O 暫存器），狀態碼 64 的 2 個（`.hex` 有不是十六進位的行、沒有 `prog.hex`）。每個測試都挑出錯前沒有改過狀態的指令，避開還沒定的事。答案照文件手算，機器碼用一次性的腳本對過規格檔。judge 改成用 `expected.code` 判斷哪些資料夾是測試，tests/README 補上每個測試在測什麼。另外寫 commit message | tools/emu/tests/；commit 8061091 |
| 2026-12-09 | [Brian Duan](https://github.com/iceice666) | Claude Code | 整理模擬器的錯誤：哪些是規格檔定義、CPU 也要觸發的 trap，哪些是模擬器自己比硬體嚴格的檢查，哪些規格檔還沒寫清楚。依 Brian 的要求擴充 `EmuError`（機械性改動）：照 emulator.md 的原因表加入變體和錯誤訊息，`ReadUninitializedSysReg` 加上暫存器、`MisalignedRegisterValue` 加上沒對齊的對象和值（新增 `Misaligned` enum）。用哪個欄位型別由 Brian 選定。在 isa 替 `Sysreg` 實作 `Display`，印規格檔裡的名字。另外寫 commit message。哪一條指令、在什麼情況回傳哪一種錯誤，還有兩個建構這些變體的呼叫處，都沒有用 AI 寫，由 Brian 自己改 | tools/emu/src/error.rs、tools/isa/src/lib.rs；commit 45361c9 |
| 2026-12-09 | [Brian Duan](https://github.com/iceice666) | Claude Code | 依 Brian 的要求改寫 AGENTS.md 的 git 規則，和本檔一致：使用者要求時，AI 可以幫使用者 commit 自己做的改動，commit message 照實寫成使用者的改動；Verilog、testbench 和核心邏輯仍由寫的人自己 commit；寫 commit message。本檔的政策沒有變 | AGENTS.md、docs/ai-policy.md |
| 2026-12-09 | [Brian Duan](https://github.com/iceice666) | Claude Code | 依 Brian 的要求拆分模擬器的 `main.rs`（機械性改動，不改行為）：`main.rs` 只留 `main_loop` 和 `main`，`Control`、`Machine`、輔助函式和 `execute` 移到 `machine.rs`，各類 `op_*` 照原本的分段各放一個檔案在 `machine/` 底下；函式內容逐字搬移，只為了跨模組呼叫加上 `pub(super)`、`pub(crate)`；確認 judge 結果和拆之前相同（4 個通過、9 個失敗）、編譯警告不變；寫 commit message。指令的執行邏輯沒有用 AI 寫 | tools/emu/src/main.rs、tools/emu/src/machine.rs、tools/emu/src/machine/；commit 8f390d1 |
| 2026-12-09 | [Brian Duan](https://github.com/iceice666) | Claude Code | 依 Brian 的要求重新討論 AI 政策，逐題確認後改寫：assembler、模擬器、Lisp compiler 和 OS 本體裡的機械性改動（不改行為的結構調整、照抄 spec 已經定好的表，例如錯誤表變成 enum）可以用 AI 做，只用在這四個軟體，核心邏輯仍由負責人自己寫；紀錄表只記 AI 產生的內容，查資料、解釋、除錯說明和 commit message 不用逐次記。寫進本檔的政策表、使用規則 5 和 9，AGENTS.md、README 和 spec v18 同步；寫 commit message。Verilog、testbench 和 Spade 的規則沒有變 | docs/ai-policy.md、AGENTS.md、README.md、docs/spec.md；commit 45dc9fe |
| 2026-12-09 | [Brian Duan](https://github.com/iceice666) | Claude Code | 依 Brian 的要求把 SLM32 規格檔從自訂的文字格式改成 TOML（`slm32-v0.2.4.txt` 改成 `slm32-v0.2.4.toml`），讓工具用現成的 parser 讀；設計 TOML 的結構（`[fields.<組名>]` 的值寫成位元字串、每條指令一個 `[[instructions]]`，有 `name`、`pattern`、`operands`、`opt`、`alias_of`），並在規格檔最上面寫格式說明和變更紀錄（提案，尚未經全組同意）；用一次性的腳本轉檔，並和舊檔逐條比對（97 條指令、40 個 field 值、所有註解）；README、AGENTS.md、spec.md、interfaces.md、lisp-compiler.md、emulator.md、`tools/emu/tests/README.md` 的連結改到新檔，改寫 assembler.md 讀規格檔的那一節，emulator.md 補上解碼時跳過 alias；寫 commit message。指令、編碼和語意都沒有變。`tools/isa/` 讀規格檔的程式沒有用 AI 寫，由 Brian 自己寫 | docs/slm32-v0.2.4.toml、docs/assembler.md、docs/emulator.md、docs/spec.md、docs/interfaces.md、docs/lisp-compiler.md、README.md、AGENTS.md、tools/emu/tests/README.md、docs/ai-policy.md |
| 2026-12-09 | [Brian Duan](https://github.com/iceice666) | Claude Code | `flake.nix` 的預設環境加 Rust 的編輯器工具：`rust-analyzer`、`rustfmt`、`clippy`，並設 `RUST_SRC_PATH` 讓 rust-analyzer 找得到標準庫的原始碼（政策表沒有列到 `.nix`，依 Brian 的要求改）；用 `nix develop` 確認三個工具都能執行；寫 commit message。`spade` 環境沒有改 | flake.nix、docs/ai-policy.md |
| 2026-12-09 | [Brian Duan](https://github.com/iceice666) | Claude Code | 建模擬器的 Cargo workspace 和 `emu` crate 的設定檔（`Cargo.toml`，政策表沒有列到這種檔案，依 Brian 的要求寫）；寫模擬器的 judge（`tools/emu/tests/judge.rs`：對每個測試執行模擬器，比對 stdout 和狀態碼）和 13 個手寫機器碼的測試（reset 狀態、FIXNUM 運算、stack 指令、記憶體讀寫、迴圈和 `out`、`call`／`ret`、四種 trap、巢狀錯誤），預期答案照規格檔手算，opcode 用一次性的腳本對過規格檔；逐題討論後由 Brian 選定 judge 比對整份輸出加狀態碼，以及模擬器的輸出格式和狀態碼，寫進 emulator.md；寫 commit message。`tools/emu/src/` 沒有用 AI 寫，模擬器的程式由 Brian 自己寫 | tools/Cargo.toml、tools/emu/Cargo.toml、tools/emu/tests/、docs/emulator.md、docs/ai-policy.md |
| 2026-12-09 | [Brian Duan](https://github.com/iceice666) | Claude Code | 依改版後的方向重新規劃軟體的目錄，逐題討論並決定：Rust 工具放 `tools/` 底下的同一個 Cargo workspace；在 SLM32 上跑的程式依負責人放 `sw/`；CPU 指令測試程式放 `sw/tests/cpu/`；產生的 `.hex` 和組合語言不進版控，放 `build/`，刪掉 `mem/`。依 AI 政策用路徑區分自己寫和可以用 AI 寫的部分；改寫 project-structure.md、README 的目錄，三份工具設計文件同步；`.gitignore` 加 `build/`、`tools/target/`；建空的資料夾，並寫 commit message。只有文件、資料夾和 `.gitignore`，沒有寫 Verilog、testbench 或任何工具的程式，`justfile` 沒有改 | docs/project-structure.md、README.md、docs/assembler.md、docs/emulator.md、docs/lisp-compiler.md、.gitignore、tools/、sw/、docs/ai-policy.md；commit e989239、e1129e8 |
| 2026-12-09 | [Brian Duan](https://github.com/iceice666) | Claude Code | 檢查 SLM32 規格還沒寫清楚的地方並逐題討論：`SP` 指到哪一格、`ret` 的 BAD_FRAME 怎麼判斷、`ldarg` 的越界檢查、不認得的 opcode 和其他沒寫到的錯誤情況、`ldenv` 檢查到多細、位元組順序、stack 滿了怎麼辦，SLM32 規格升到 v0.2.4；CPU 的指令分兩批做的日期、12/22 之後的新程式用 Lisp 寫；CPU 多一條「已停機」的線接 LED，接線表和兩張圖同步；Lisp 程式讀寫 32 位元的字的寫法（拆成兩個 16 位元，加 `let-word`），並說明為什麼變長指令集解決不了；spec v15、emulator.md、assembler.md、README、AGENTS.md 同步，並寫 commit message；AI 使用的規則改成「assembler、模擬器、compiler 和 OS 本體（OS 核心和 OS 的 I/O 程式）自己寫；測試、測試用的組合語言程式和 Bad Apple 壓縮工具可以用 AI 寫；OS 以外的程式不限制」，寫進本檔的政策表和 spec v16。只有文件和圖，沒有寫 Verilog、testbench 或任何工具的程式 | docs/slm32-v0.2.4.txt、docs/spec.md、docs/interfaces.md、docs/lisp-compiler.md、docs/emulator.md、docs/assembler.md、docs/interface-top.svg、docs/block-diagram.svg、README.md、AGENTS.md、docs/ai-policy.md；commit 869867d、62cb59b、4a36deb、4446878 |
| 2026-12-08 | [Brian Duan](https://github.com/iceice666) | Claude Code | 逐題討論 SLM32 模擬器的設計並寫成設計文件：`[opt]` 指令的開關、vblank 用指令數換算、和 CPU 逐條指令比對、畫面存圖檔、開關和按鈕的腳本檔、比硬體嚴格的檢查、對照表和 `out` 除錯輸出、用 Rust 寫並從規格檔讀編碼、分三版做；spec v13、assembler.md（多輸出對照表）、lisp-compiler.md、README、project-structure.md 同步。只有設計，沒有寫模擬器的程式（全組還沒同意工具可以用 AI 寫） | docs/emulator.md、docs/spec.md、docs/assembler.md、docs/lisp-compiler.md、docs/project-structure.md、README.md、docs/ai-policy.md；commit 924a397 |
| 2026-12-08 | [Brian Duan](https://github.com/iceice666) | Claude Code | 逐題討論 assembler 的設計並寫成設計文件：讀舊的 turing-complete-assembler 和 SLM32 規格檔，定指令表來源、語言、組合語言的寫法、指示詞、多檔合併、輸出和錯誤檢查；SLM32 規格升到 v0.2.3（`pushi` 改標 `S16`）；spec v12、lisp-compiler.md、README、AGENTS.md、interfaces.md、project-structure.md 同步；`flake.nix` 預設環境加 Rust。只有設計，沒有寫 assembler 的程式（全組還沒同意工具可以用 AI 寫） | docs/assembler.md、docs/slm32-v0.2.3.txt、docs/spec.md、docs/lisp-compiler.md、docs/interfaces.md、docs/project-structure.md、README.md、AGENTS.md、flake.nix、docs/ai-policy.md |
| 2026-12-08 | [Brian Duan](https://github.com/iceice666) | Claude Code | 起草 Lisp compiler 的設計文件：支援哪些 Lisp 寫法、每種寫法對應的 SLM32 指令、和 GC／assembler／OS 的約定、要決定的事；用腳本對照指令集檢查文件裡的指令名稱。只有設計，沒有寫 compiler 的程式（全組還沒同意工具可以用 AI 寫） | docs/lisp-compiler.md、docs/ai-policy.md |
| 2026-12-08 | [Brian Duan](https://github.com/iceice666) | Claude Code | 提案後依助教意見整份改版：討論並整理 SLM32 堆疊機 + 多工 OS 的新題目，改寫 spec v9–v11（功能清單、模組、軟體、分工、bonus），介面上和專案層面還沒定的事逐題寫成提案；改寫 interfaces.md 與方塊圖、介面圖；SLM32 規格升到 v0.2.2（reset 後狀態、`in`/`out` 改 [opt]）；README、AGENTS.md 同步；`rtl/` 照新分工重分資料夾，Quartus 檔只改註解 | docs/spec.md、docs/interfaces.md、docs/slm32-v0.2.2.txt、docs/block-diagram.svg、docs/interface-top.svg、README.md、AGENTS.md、docs/project-structure.md、rtl/、quartus/；commit 1e8362b、b970752 |
| 2026-12-07 | [Brian Duan](https://github.com/iceice666) | Claude Code | 建立 Spade 草稿區：查 nixpkgs 的 Spade／swim、實測 macOS 上 swim build／test 的問題（cocotb 需要 `gmake`），新增 `nix develop .#spade`、`just spade` 和只用來確認工具能跑的加法器範例；在本政策加上 Spade 的規則 | flake.nix、justfile、.gitignore、docs/project-structure.md、playground/spade/、docs/ai-policy.md；commit d27bdd4 |
| 2026-12-07 | [Brian Duan](https://github.com/iceice666) | Claude Code | 依 spec、專案結構和 justfile 撰寫 README；查 GitHub Markdown 怎麼連到組員帳號，文件裡的名字改成 GitHub 個人頁連結 | README.md、docs/spec.md、docs/ai-policy.md；commit abade8f、3f3d337 |
| 2026-12-07 | [Brian Duan](https://github.com/iceice666) | Claude Code | 建立 Icarus／Quartus 通用的專案結構（rtl、ip、sim、mem、quartus）、justfile、.gitignore、Quartus 專案檔與 DE10-Lite 腳位（查 Terasic 腳位表）；查 Quartus 對 $readmemh 的支援，ROM 初始化檔改用 .hex；spec v8 定案模擬工具；簡報分工頁改成 .hex 並重新匯出 PDF；修正上一列的 commit 編號 | justfile、.gitignore、quartus/、docs/project-structure.md、docs/spec.md、docs/proposal.pdf、提案簡報（Claude artifact）；commit 3f934da、b405490、8faec00、d0ce861、d6d3a91 |
| 2026-12-07 | [Brian Duan](https://github.com/iceice666) | Claude Code | 查跨平台開發流程（Quartus 不支援 macOS，模擬改用 Icarus Verilog，各平台都能跑）、Quartus 專案哪些檔案要進版控、先建模組檔再手寫 .qsf 的做法；查 nixpkgs 的模擬工具版本，起草 Nix flake 開發環境（Icarus 13.0、GTKWave、Surfer、Verilator、Python） | flake.nix、flake.lock、.envrc；commit cf90191 |
| 2026-12-07 | [Brian Duan](https://github.com/iceice666) | Claude Code | 在介面文件加偽代碼版接線（頂層、renderer_core 內部、E1/E2）；寫的時候發現 frame_writer 和 sdram_arbiter 之間少兩條線（有寫入請求、寫入收下了），補進接線表、圖 3 和 spec v7 | docs/interfaces.md、docs/interface-e1.svg、docs/spec.md；commit 307bc42 |
| 2026-12-07 | [Brian Duan](https://github.com/iceice666) | Claude Code | 畫介面關係圖與接線表（三張 SVG）；逐題討論跨時脈域和接線的待確認事項，決定後寫進 spec v5；查 Intel SDRAM IP 有沒有初始化完成訊號；提案簡報同步 spec v5（I/O、分工、關鍵設計三頁）並重新匯出 PDF | docs/interfaces.md、docs/interface-top.svg、docs/interface-renderer.svg、docs/interface-e1.svg、docs/spec.md、提案簡報（Claude artifact）、docs/proposal.pdf；commit 27ce431、bd7eade |
| 2026-12-07 | [Brian Duan](https://github.com/iceice666) | Claude Code | 提案簡報製作；系統方塊圖重繪（簡報與 docs/block-diagram.svg）；依新分工更新 spec（新增 coord_scale、tile_rom、layer_mix）；spec、AI 使用政策和 AGENTS.md 改成以 repo 為準；查 Intel SDRAM IP 資料、整理效能提升 bonus 的做法；排實作日程；匯出提案 PDF；依簡報定稿同步 spec（拿掉 E3、改用 Intel IP 等） | 提案簡報（Claude artifact）、docs/proposal.pdf、docs/block-diagram.svg、docs/spec.md、docs/ai-policy.md、AGENTS.md |
| 2026-12-05 | [Brian Duan](https://github.com/iceice666) | Claude Code | 整理要問助教的問題；依助教答覆更新本政策與 spec 風險表、重新匯出 docs/ai-policy.md、改寫 AGENTS.md | docs/ai-policy.md、docs/spec.md、AGENTS.md |
| 2026-12-05 | [Brian Duan](https://github.com/iceice666) | Claude Code | 把 spec 與本政策匯出成 Markdown、把系統方塊圖轉成 SVG、撰寫 AGENTS.md 初稿；檔案由組員自己放進 repo | docs/spec.md、docs/ai-policy.md、docs/block-diagram.svg、AGENTS.md |
| 2026-12-04 | [Brian Duan](https://github.com/iceice666) | Claude | 修改 spec 分工（v2）、撰寫本 AI 使用政策 | spec 文件 |
| 2026-11-21 | [Brian Duan](https://github.com/iceice666) | Claude | 撰寫 spec 草稿與系統方塊圖 | spec 文件 |
