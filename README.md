# 彩虹貓 VGA 動畫系統（nyancat-on-DE10lite）

課程期末專題：在 Terasic DE10-Lite（MAX 10 10M50）上用 Verilog 產生 VGA 時序和繪圖邏輯，即時畫出會動的彩虹貓、彩虹和星星。延伸功能把畫面改存到 SDRAM 的雙緩衝 frame buffer，再由 VGA 讀出。

完整規格在 [docs/spec.md](docs/spec.md)，本檔只是入口。兩者不一致時，以 spec 為準。

## 目前進度

- 提案準備完成，12/8 提案，1/5（二）期末報告與 demo。
- 已有：規格、介面接線、專案目錄、模擬環境、Quartus 專案檔與腳位。
- 還沒有：Verilog 和 testbench。`rtl/`、`sim/` 目前是空的資料夾，由負責的組員自己寫。

## 功能

核心功能（C1–C5）只用 FPGA 內部記憶體，不用 SDRAM，確保一定能 demo。延伸功能（E1、E2）依順序做。

| 編號 | 功能 |
| --- | --- |
| C1 | VGA 640×480 @ 60 Hz；SW8 打開測試彩條 |
| C2 | 深藍背景、會波動的 6 色彩虹、彩虹貓動畫（邏輯解析度 160×120，放大 4×4） |
| C3 | 至少 4 顆星星往左捲動並閃爍 |
| C4 | SW 調速度和暫停，KEY0 重設，KEY1 切換 3 組配色 |
| C5 | 七段顯示配色、速度、動畫格數；LED 顯示心跳和目前動畫格 |
| E1 | SDRAM 雙緩衝 frame buffer；SW9 切換「直接繪圖」和「SDRAM」來源 |
| E2 | 量測畫面寫入器每秒寫完幾張 frame，顯示在七段 |

驗收條件見 [spec 的功能清單](docs/spec.md#功能清單)。

## 板子操作

| 輸入或輸出 | 作用 |
| --- | --- |
| `SW[3:0]` | 動畫速度：每（值 + 1）個 vsync 前進一格 |
| `SW4` | 暫停 |
| `SW8` | 測試模式（彩條） |
| `SW9` | 畫面來源：0 = 直接繪圖、1 = SDRAM（E1） |
| `KEY0` | 重設 |
| `KEY1` | 切換配色 |
| `HEX5` | 配色編號 |
| `HEX4` | 速度（0–F），暫停時顯示 P |
| `HEX3`–`HEX0` | SW9 = 0：動畫累計格數；SW9 = 1：寫入 fps（E2） |
| `LEDR[5:0]` | 目前動畫格 |
| `LEDR7` | SDRAM 讀取來不及（underflow），發生過就保持亮 |
| `LEDR8` | SDRAM 有回應 |
| `LEDR9` | 1 Hz 心跳 |

## 開發環境

模擬用 Icarus Verilog，合成和燒錄用 Quartus Prime Lite。Quartus 不支援 macOS，所以：

- 模擬：macOS 和 Linux 都可以。
- 合成、燒錄：只在 Linux（或 Windows）上做，Quartus 要在 `PATH` 裡。

模擬工具由 `flake.nix` 鎖定版本，全組用同一版。進入環境：

```bash
nix develop
```

裝了 direnv 的話，改用：

```bash
direnv allow
```

Intel Mac 不在 flake 支援範圍內，請用 Homebrew 裝 Icarus Verilog。

## 常用指令

指令都寫在 [justfile](justfile)，在 repo 根目錄執行。

| 指令 | 做什麼 |
| --- | --- |
| `just` | 列出所有指令 |
| `just sim tb_vga_timing` | 編譯並執行一個 testbench，輸出在 `sim/out/tb_vga_timing/` |
| `just sim-all` | 跑 `sim/tb/` 裡所有 testbench |
| `just lint` | 用 Icarus 檢查 `rtl/` 的語法；`just lint 1` 再加跑 Verilator |
| `just wave tb_vga_timing` | 用 GTKWave 開波形；最後加 `surfer` 改用 Surfer |
| `just build` | Quartus 完整編譯（Linux） |
| `just program` | 用 USB-Blaster 燒錄（Linux） |
| `just clean`、`just clean-quartus` | 刪模擬輸出、刪 Quartus 建置輸出 |

## 目錄

```text
rtl/platform/   平台模組：時脈、VGA 時序、繪圖器框架、輸出選擇、SDRAM 相關、頂層
rtl/render/     繪圖邏輯：座標換算、圖層、圖塊 ROM、圖層合成、調色盤
rtl/control/    控制與顯示：輸入同步、控制 FSM、七段與 LED
ip/             Quartus 產生的 IP（PLL、SDRAM 控制器）
mem/            ROM 初始化檔（.hex）
sim/            testbench、共用工具、模擬替身、標準答案圖
scripts/        GIF 轉 .hex 工具
quartus/        Quartus 專案檔、腳位、時序約束
docs/           規格與文件
```

每個資料夾放什麼、檔案命名、兩套工具通用的寫法規則，見 [docs/project-structure.md](docs/project-structure.md)。

## 分工

分成「平台」和「內容」兩層。平台負責所有和時序有關的模組，組員寫的都是組合邏輯，或照平台範本寫的 FSM 和 ROM。

| 角色 | 負責 | 功能 |
| --- | --- | --- |
| 平台（[Brian Duan](https://github.com/iceice666)） | 時脈、VGA 時序、繪圖器框架、輸出選擇、SDRAM frame buffer、頂層整合、testbench 框架、範本 | C1、E1、E2 |
| 組員 1 | 座標換算、四個圖層（貓、星星、彩虹、背景）、GIF 轉 .hex 工具 | C2、C3 |
| 組員 2 | 圖塊 ROM、圖層合成、調色盤 | C2 |
| 組員 3 | 輸入同步、控制 FSM、七段與 LED | C4、C5 |

每人在自己的 branch 開發、自己 commit，用 pull request 合併，由另一位組員看過。模組介面已經定案，要改必須全組同意並更新 spec。

## 文件

| 文件 | 內容 |
| --- | --- |
| [docs/spec.md](docs/spec.md) | 功能清單、模組規格、時脈與記憶體、分工、驗證計畫、bonus、時程、風險 |
| [docs/interfaces.md](docs/interfaces.md) | 介面關係圖、每一條線的訊號名稱、寬度和時脈域 |
| [docs/project-structure.md](docs/project-structure.md) | 目錄、工具流程、指令 |
| [docs/ai-policy.md](docs/ai-policy.md) | AI 使用政策與使用紀錄 |
| [docs/proposal.pdf](docs/proposal.pdf) | 12/8 提案簡報 |

## AI 使用

本組的規則比課程嚴格：**Verilog 和 testbench 由負責的組員自己寫，AI 只用在文件、簡報和行政工作。** 用過 AI 都要在 [docs/ai-policy.md](docs/ai-policy.md) 的紀錄表加一列。給 coding agent 的規則在 [AGENTS.md](AGENTS.md)。
