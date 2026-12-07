# 彩虹貓 VGA 動畫系統 — 專題 Spec

Nov 21, 2026 · [Brian Duan](https://github.com/iceice666)

> 本檔是專題規格的正式版本，內容以 repo 為準。最早匯出自[原文件](https://claude.ai/artifact/DV2JxJEBGfeahHRjarKbXk)的「計劃」分頁（2026-12-05），之後的修改都在 repo 進行。

**變更紀錄（v8，2026-12-07）**：模擬工具定為 Icarus Verilog，合成用 Quartus Prime Lite，因為開發同時在 macOS 和 Linux 上進行；新增 [project-structure.md](project-structure.md) 說明目錄和指令。ROM 初始化檔從 `.mif` 改成 `$readmemh` 格式的 `.hex`，因為 Icarus 讀不了 `.mif`，Quartus 合成兩種都能讀；GIF 工具改輸出 `.hex`。

**變更紀錄（v7，2026-12-07）**：`sdram_arbiter` 多一個輸出「寫入收下了」給 `frame_writer`，兩者同在 `clk_mem`。`frame_writer` 看到才換下一個像素。`frame_writer` 的寫入請求多 1 位元的「有寫入請求」，是 1 的時候位址和資料才算數。寫偽代碼版接線時發現原本少這兩條線，細節見 [interfaces.md](interfaces.md) 的 S21 和 Q16。

**變更紀錄（v6，2026-12-07）**：`renderer_core` 的動畫狀態輸入包成一組 `anim_state`（`[2:0]` `anim_frame`、`[4:3]` `palette_sel`、`[?:5]` `star_phase`），由頂層拼好送給 `renderer_core` 和 `frame_writer`；`renderer_core`（含 `tile_rom`）和 `out_mux` 不接 reset；`renderer_core` 有兩份（核心路徑和 `frame_writer` 各一份），M9K 預算改成兩份 ROM；原本叫「讀寫順序安排」的模組定名為 `sdram_arbiter`。

**變更紀錄（v5，2026-12-07）**：依介面關係圖的討論補齊跨時脈域和接線，細節見 [interfaces.md](interfaces.md)。reset 由頂層產生，兩個時脈域各自同步；`frame_tick` 定在可見區域結束時發出，動畫狀態只在 `frame_tick` 更新；`ctrl_fsm` 讀 SW8 並輸出 `test_mode`、`step_count`；`out_mux` 改收延遲 `LAT` 的 `x`、sync、`active`；`fps_counter` 改到 `clk_pix`；`underflow` 改由讀寫順序安排判斷；LEDR8 改成「SDRAM 有回應」；HEX4 改十六進位、暫停時顯示 P；HEX3–HEX0 平常顯示動畫累計格數；新增共用的 0.5 秒計時訊號；寫入 FIFO 放在讀寫順序安排（v2）。

**變更紀錄（v4，2026-12-07）**：依提案簡報定稿同步。拿掉 E3 遊戲模式，連同只給遊戲用的 `key_hold`、`cat_y`；SDRAM 控制器確定用 Intel IP；C1 補充彩條不經過繪圖器；KEY 板上已有硬體防彈跳，C4 和 `input_sync` 改成「同步與邊緣偵測」；LEDR7–9 分開寫；效能提升改成「單筆、輪流」對「連續、分批」；時程改成 1/5 期末報告的日程。

**變更紀錄（v3，2026-12-07）**：繪圖器的分工調整。組員 1 寫座標換算（新模組 `coord_scale`）和四個圖層；組員 2 寫圖塊 ROM（新模組 `tile_rom`）、圖層合成（新模組 `layer_mix`）和調色盤。平台的 `renderer_core` 改成框架：把這些模組接起來，並處理 ROM 讀取延遲和 `LAT` 延遲對齊。分工表、驗證計畫、Bonus、時程的負責人跟著調整。

**變更紀錄（v2，2026-12-04）**：功能清單不變。分工改成「平台／內容」兩層：[Brian Duan](https://github.com/iceice666) 負責所有需要時序思維的平台模組，3 位組員負責圖層、調色盤、控制與顯示。新增「標準圖層介面」和「平台與內容的邊界」；驗證計畫、Bonus、時程、風險的負責人跟著調整。

AI 可以用在哪裡、怎麼記錄：[AI 使用政策](ai-policy.md)

提案簡報（12/8）：[proposal.pdf](proposal.pdf)

## 題目與目標

**題目：彩虹貓 VGA 動畫系統。** 在 DE10-Lite 上用自己寫的 Verilog 產生 VGA 時序和繪圖邏輯，即時畫出會動的彩虹貓、彩虹和星星。延伸功能把畫面改存到 SDRAM 的雙緩衝 frame buffer，再由 VGA 讀出。

設計原則：

- 核心功能只用 FPGA 內部記憶體（M9K），不依賴 SDRAM，確保一定能 demo。
- 有風險的功能都放在延伸功能。依評分表，核心正常、延伸沒做完仍有 60–90%。
- 每個模組都有 testbench，上板前先模擬。
- 模組之間的介面先定好，每位組員可以平行開發。
- Bonus 目標：進階 I/O 整合（VGA + SDRAM，5%）、降低資源（最多 10%）、效能提升（最多 10%）。

## 功能清單

核心功能 C1–C5 全部不用 SDRAM；延伸功能 E1、E2 依順序做。提案後功能清單就是評分依據，變更要助教同意，所以驗收條件要寫得具體。

| 編號 | 類別 | 功能 | 驗收條件（demo 時看得到的） |
| --- | --- | --- | --- |
| C1 | 核心 | VGA 640×480 @ 60 Hz 時序；測試模式顯示 8 色彩條（類似電視的測試彩條，不經過繪圖器） | 畫面穩定、不閃、不偏移；打開 SW8 看到彩條 |
| C2 | 核心 | 繪圖器：深藍背景、會波動的 6 色彩虹、彩虹貓動畫。邏輯解析度 160×120，每個邏輯像素放大成 4×4 | 貓的動畫連續播放，彩虹跟著波動 |
| C3 | 核心 | 至少 4 顆星星往左捲動並閃爍 | 星星從右邊出現，移出左邊後重新出現 |
| C4 | 核心 | 輸入控制：SW 調速度、暫停；KEY0 重設；KEY1 切換 3 組配色；按鈕同步與邊緣偵測 | 按一次 KEY1 只切換一組配色 |
| C5 | 核心 | 狀態顯示：七段顯示配色、速度、動畫格數；LED 顯示心跳和目前動畫格 | 數值隨操作即時更新 |
| E1 | 延伸 | SDRAM frame buffer：640×480、每像素 16 bit（其中 12 bit 是顏色）、前後兩個緩衝區；SW9 切換「直接繪圖」和「SDRAM」來源 | 切到 SDRAM 來源後畫面一樣、沒有撕裂；LEDR7（underflow）不亮 |
| E2 | 延伸 | 寫入速率量測：計算畫面寫入器每秒寫完幾張 frame，顯示在七段 | 數值穩定，可當 bonus 的量測數據 |

## 使用的 I/O

核心功能就用到開關、按鈕、七段、LED 四種基本 I/O 和進階的 VGA，符合「至少 3 種、其中 1 種進階」。E1 再加上 SDRAM，而且 VGA 從 SDRAM 讀畫面，兩者有實質互動，符合進階 I/O 整合的 bonus 條件。

| 裝置 | 類別 | 訊號 | 用途 |
| --- | --- | --- | --- |
| 滑動開關 | 基本 | `SW[3:0]` | 動畫速度：每 (值 + 1) 個 vsync 前進一格 |
| 滑動開關 | 基本 | `SW4` | 暫停 |
| 滑動開關 | 基本 | `SW8` | 測試模式（彩條）；由 `ctrl_fsm` 讀取，在 `frame_tick` 時切換 |
| 滑動開關 | 基本 | `SW9` | 畫面來源：0 = 直接繪圖、1 = SDRAM（E1）；同時切換 HEX3–HEX0 的顯示內容 |
| 按鈕 | 基本 | `KEY0` | 重設（按下為低電位） |
| 按鈕 | 基本 | `KEY1` | 切換配色 |
| 七段顯示器 | 基本 | `HEX5`–`HEX0` | HEX5 配色編號；HEX4 速度（十六進位 0–F，暫停時顯示 P）；HEX3–HEX0 在 SW9 = 0 時顯示動畫累計格數（0–9999），SW9 = 1 時顯示寫入 fps（E2） |
| LED | 基本 | `LEDR[5:0]` | 目前動畫格（一次亮一顆） |
| LED | 基本 | `LEDR7` | SDRAM 讀取來不及：line buffer underflow，發生過就保持亮（E1） |
| LED | 基本 | `LEDR8` | SDRAM 有回應：第一次收到讀取資料後保持亮（E1）。Intel SDRAM IP 沒有初始化完成的訊號 |
| LED | 基本 | `LEDR9` | 每秒閃一次（1 Hz 心跳），確認時脈在跑 |
| VGA | 進階 | `VGA_R/G/B[3:0]`、`VGA_HS`、`VGA_VS` | 畫面輸出，每個顏色 4 bit |
| SDRAM | 進階 | `DRAM_*`（16-bit 資料、13-bit 位址、2-bit bank） | frame buffer（E1） |

## 系統方塊圖

![系統方塊圖 · 框線顏色代表負責人，虛線以下為 E1、E2](block-diagram.svg)

每一條線的訊號名稱、寬度和時脈域見[介面關係圖與接線表](interfaces.md)。

核心路徑：開關和按鈕經過同步與 FSM 產生動畫狀態，VGA 時序產生器送出 (x, y)，繪圖器算出顏色後經來源選擇器送到 VGA。E1 的畫面寫入器用繪圖器副本把畫面寫進 SDRAM，line buffer 再一行一行讀出來交給來源選擇器。

## 模組規格與介面

最重要的介面只有一個：**繪圖器是「(x, y, 動畫狀態) → 顏色」的函數，而且拆成兩層。** 平台的 `renderer_core` 是框架：把各模組接起來，處理 ROM 讀取延遲和 `LAT` 延遲對齊。組員 1 的 `coord_scale` 把螢幕座標換成邏輯座標，圖層模組只回答「這個座標要不要畫、畫哪個顏色索引」；組員 2 的 `tile_rom` 讀出圖塊的顏色索引，`layer_mix` 依優先順序選出一個索引，`palette` 查出顏色。核心路徑由 VGA 時序產生器餵座標；E1 由畫面寫入器餵座標，把結果寫進 SDRAM。兩條路徑用同一份繪圖器，畫面應該完全一樣，可以用 SW9 對照除錯。

| 模組 | 負責 | 時脈 | 主要輸入 | 主要輸出 | 說明 |
| --- | --- | --- | --- | --- | --- |
| `clk_gen` | 平台 | 50 MHz 輸入 | `CLOCK_50` | `clk_pix`、`clk_mem`、`DRAM_CLK`、`locked` | 包一個 Intel PLL IP（報告註明） |
| `vga_timing` | 平台 | `clk_pix` | `rst` | `x[9:0]`、`y[9:0]`、`active`、`hsync`、`vsync`、`frame_tick` | sync 為負極性；`frame_tick` 在可見區域結束時（第 480 行畫完、進入垂直遮沒區）出一個脈波 |
| `renderer_core` | 平台 | 依例化位置：核心路徑接 `clk_pix`，`frame_writer` 裡的副本接 `clk_mem` | `x`、`y`、`anim_state` | `rgb[11:0]` | 例化 `coord_scale`、各圖層、`tile_rom`、`layer_mix`、`palette` 並接起來；把 `anim_state` 拆給各圖層和 `palette`；把圖層的結果延遲到和 ROM 輸出對齊；整體固定延遲 `LAT` 個時脈；不接 reset |
| `out_mux` | 平台 | `clk_pix` | 直接繪圖的 `rgb`、SDRAM 來源的 `rgb`；延遲 `LAT` 的 `x`、`hsync`、`vsync`、`active`；`test_mode`；`sw[9]` | `VGA_R/G/B`、`VGA_HS`、`VGA_VS` | `test_mode` 時輸出測試彩條（用延遲後的 `x` 算）；`sw[9]` 選畫面來源；非 active 區域輸出黑色；不接 reset |
| `coord_scale` | 組員 1 | 無（組合邏輯） | `x[9:0]`、`y[9:0]` | `lx[7:0]`、`ly[6:0]` | 螢幕座標右移 2 位（每個邏輯像素放大成 4×4） |
| `layer_cat` | 組員 1 | 無（組合邏輯） | 邏輯座標、動畫狀態 | `in_box`、`rom_addr` | 判斷座標是否在貓的範圍內，算出 ROM 位址 |
| `layer_stars` | 組員 1 | 無（組合邏輯） | 邏輯座標、動畫狀態 | `in_box`、`rom_addr` | 星星位置由 `star_phase` 算出 |
| `layer_rainbow` | 組員 1 | 無（組合邏輯） | 邏輯座標、動畫狀態 | `hit`、`idx[3:0]` | 6 條色帶，由 x 算波浪偏移，接在貓的左邊 |
| `layer_bg` | 組員 1 | 無（組合邏輯） | 邏輯座標 | `idx[3:0]` | 背景永遠有顏色，所以沒有 `hit` |
| `tile_rom` | 組員 2 | 依例化位置 | 貓、星星的 `rom_addr` | 貓、星星的 `idx[3:0]` | 貓和星星的圖塊 ROM，用 `$readmemh` 讀 `mem/` 裡的 `.hex` 初始化（Icarus 和 Quartus 共用同一份檔案）；M9K 同步讀取，延遲由平台對齊；不接 reset |
| `layer_mix` | 組員 2 | 無（組合邏輯） | 貓、星星的 `in_box` 和 ROM 索引；彩虹的 `hit`、`idx`；背景的 `idx`（都已由平台對齊） | `idx[3:0]` | 依優先順序選索引：貓 > 星星 > 彩虹 > 背景；ROM 索引 0 代表透明 |
| `palette` | 組員 2 | 無（組合邏輯） | `idx[3:0]`、`palette_sel[1:0]` | `rgb[11:0]` | 3 組配色 × 16 色的查表 |
| `input_sync` | 組員 3 | `clk_pix` | `SW`、`KEY`（非同步） | 同步後的 `sw`、每次按下一個脈波 `key_press` | 照平台提供的範本寫；2 級正反器同步 + 邊緣偵測。KEY 板上已有施密特觸發器防彈跳，不另外做 |
| `ctrl_fsm` | 組員 3 | `clk_pix` | `key_press`、`sw`、`frame_tick` | `anim_frame`、`star_phase`、`palette_sel`、`paused`、`test_mode`、`step_count[13:0]` | 模式：一般 / 測試（讀 SW8）。所有輸出狀態只在 `frame_tick` 那一拍更新：按 KEY1 先記住，等 `frame_tick` 才換配色。`step_count` 是動畫累計前進的格數，0–9999，超過就從 0 重新數 |
| `hex_led` | 組員 3 | `clk_pix` | `palette_sel`、`sw[3:0]`、`sw[9]`、`paused`、`anim_frame`、`step_count`、`fps`、`underflow`、`sdram_alive`、`tick_500ms` | `HEX0`–`HEX5`、`LEDR` | 七段為低電位亮；HEX4 用十六進位；HEX3–HEX0 的十進位顯示用二進位轉 BCD；每收到一次 `tick_500ms` 就翻轉 LEDR9 |
| `frame_writer`（E1） | 平台 | `clk_mem` | `anim_state`（從 `clk_pix` 握手傳過來）、畫面開始事件、`sdram_arbiter` 的寫入收下了 | 寫入請求：有請求（1 位元）、位址、資料；前緩衝區編號；寫完一張的脈波 | 掃描 640×480，內含 `renderer_core` 副本；有東西要寫才拉起「有寫入請求」，每筆寫入等到「寫入收下了」才換下一個像素；畫面開始事件到達時，如果已經寫完一張就交換前後緩衝區，還沒寫完就不換 |
| SDRAM IP（E1） | 平台整合 | `clk_mem` | Avalon-MM：位址、讀寫請求、`writedata[15:0]` | `readdata[15:0]`、`readdatavalid`、`waitrequest`、`DRAM_*` | Intel SDRAM Controller IP，用 Platform Designer 產生（報告註明）；平台負責接 `frame_writer` 和 `line_buffer` 並安排讀寫順序 |
| `line_buffer`（E1） | 平台 | `clk_mem` 寫、`clk_pix` 讀 | SDRAM 讀出資料、VGA 的 `x`、`y` | SDRAM 來源的 `rgb`、請讀下一行事件 | 兩行乒乓緩衝：VGA 讀一行時，另一行先從 SDRAM 讀好；輸出補到 `LAT` 拍，和直接繪圖對齊 |
| `sdram_arbiter`（E1） | 平台 | `clk_mem` | `frame_writer` 的寫入請求和前緩衝區編號、請讀下一行事件、畫面開始事件、IP 的 `waitrequest`、`readdatavalid` | Avalon-MM 讀寫請求、給 `frame_writer` 的寫入收下了、`underflow`、`sdram_alive` | 自己數讀取行號，畫面開始事件時歸零並先讀第 0、1 行。收到請讀下一行時上一行還沒填完就設 `underflow`；第一次收到讀取資料就設 `sdram_alive`，兩者都保持到 reset。v2 在寫入口加寫入 FIFO |
| `fps_counter`（E2） | 平台 | `clk_pix` | 寫完一張事件（從 `clk_mem` 傳過來）、`tick_500ms` | `fps`，每秒寫入張數 | 每兩個 `tick_500ms`（1 秒）結算一次，交給 `hex_led` 顯示 |

共同規則：

- 內部 reset 為高電位有效、同步 reset。頂層把「`KEY0` 按下或 PLL `locked` 還沒拉高」合成 reset 請求，在 `clk_pix`、`clk_mem` 各用 2 級正反器同步，分別給兩個時脈域的模組。
- 例外：`renderer_core`（含裡面的 `tile_rom`）和 `out_mux` 不接 reset。它們只讓資料流過、不記狀態，reset 放開後新的座標流進來，`LAT` 拍內就全部換成正確的值；最多影響 reset 後第一張畫面開頭幾個像素。
- 動畫狀態（`anim_frame`、`star_phase`、`palette_sel`、`test_mode`）只在 `frame_tick` 那一拍更新。`frame_tick` 在遮沒區，所以 `palette_sel` 不用跟著延遲 `LAT`。
- 頂層把 `ctrl_fsm` 輸出的三個欄位拼成一組 `anim_state`，送給 `renderer_core` 和 `frame_writer`：`[2:0]` 是 `anim_frame`、`[4:3]` 是 `palette_sel`、`[?:5]` 是 `star_phase`。寬度還沒定的 `star_phase` 放最高位，定案時前兩個欄位的位置不用動。`test_mode` 只給 `out_mux`，不放進 `anim_state`。`renderer_core` 在裡面把三個欄位拆開，所以圖層和 `palette` 收到的仍是各自的欄位。
- 送到 `out_mux` 的東西都延遲 `LAT` 拍：直接繪圖本來就是 `LAT`；SDRAM 來源在 `line_buffer` 後面補到 `LAT`；`x`、`hsync`、`vsync`、`active` 經過頂層的延遲線。
- 圖層和 ROM 輸出之間的延遲對齊只在 `renderer_core` 裡處理；`layer_mix` 收到的訊號都已對齊，組員的模組不用處理延遲。
- 介面一旦定案，要改必須全組同意，並更新這份 spec。

平台的頂層邏輯（沒有獨立模組）：

- reset 產生：見上面的 reset 規則。
- 延遲線：把 `x`、`hsync`、`vsync`、`active` 延遲 `LAT` 拍交給 `out_mux`。
- 0.5 秒計時：在 `clk_pix` 數 12,500,000 拍，每 0.5 秒發一個脈波 `tick_500ms`，給 `hex_led`（LEDR9 心跳）和 `fps_counter` 用。屬於核心功能，E2 沒做好也會運作。

### 標準圖層介面

所有圖層模組用同一組輸入，`renderer_core` 依固定順序呼叫：

- 輸入：邏輯座標 `lx[7:0]`（0–159）、`ly[6:0]`（0–119），以及動畫狀態 `anim_frame[2:0]`、`star_phase`（意義和寬度由組員 1、3 在提案前決定）。這兩個欄位由 `renderer_core` 從 `anim_state` 拆出來。
- 圖塊類圖層（貓、星星）輸出 `in_box` 和 `rom_addr`。`tile_rom` 讀出 ROM 的調色盤索引，索引 0 代表透明。
- 其他圖層（彩虹）輸出 `hit` 和 `idx[3:0]`；背景只輸出 `idx`。
- 邏輯座標是螢幕座標右移 2 位（每個邏輯像素放大成 4×4），由組員 1 的 `coord_scale` 換算。

### 平台與內容的邊界

組員寫的模組照下面的規則寫，就不需要處理時序問題：

- `coord_scale`、圖層、`layer_mix`、調色盤只用 `assign` 和 `always @*`。`tile_rom` 照平台提供的範本寫。`always @*` 開頭先給每個輸出預設值，避免產生 latch。
- `input_sync`、`ctrl_fsm`、`hex_led` 照平台提供的範本寫：一個 `always @(posedge clk)` 更新狀態暫存器，下一個狀態用 `always @*` 算。
- 不直接接腳位、不建立新時脈、不跨時脈域；需要的訊號都由平台從頂層傳進來。
- 需要新的輸入訊號時，先和平台負責人討論，更新介面後再寫。

## 時脈與記憶體規劃

核心功能只有一個時脈域（`clk_pix`），跨時脈域的問題全部集中在 E1。內部記憶體用量預估約 127 Kbit，約占 10M50 的 1,638 Kbit M9K 的 8%；其中約 78 Kbit 屬於 E1（第二份繪圖器、line buffer、寫入 FIFO），沒做 E1 時約 50 Kbit。

### 時脈域

| 時脈 | 頻率 | 使用者 |
| --- | --- | --- |
| `CLOCK_50` | 50 MHz | 只給 PLL 用 |
| `clk_pix` | 25 MHz（標準是 25.175 MHz，多數螢幕接受 25.000 MHz） | `vga_timing`、`renderer_core`、`out_mux`、`input_sync`、`ctrl_fsm`、`hex_led`、`line_buffer` 讀端、`fps_counter`、頂層延遲線與 0.5 秒計時 |
| `clk_mem` | 100 MHz | `frame_writer`、SDRAM IP、`line_buffer` 寫端、`sdram_arbiter` |
| `DRAM_CLK` | 100 MHz，相位偏移 | SDRAM 晶片；偏移量要上板實測調整 |

跨時脈域的位置與做法：

- 按鈕、開關 → `clk_pix`：2 級正反器，在 `input_sync` 裡。
- reset：見共同規則，兩個時脈域各用 2 級正反器。
- 單一事件：toggle 訊號 + 2 級正反器。包括畫面開始（`frame_tick`，`clk_pix` → `clk_mem`）、請讀下一行（`clk_pix` → `clk_mem`）、寫完一張（`clk_mem` → `clk_pix`，給 `fps_counter`）。
- 只會從 0 變 1、之後保持的狀態位元：2 級正反器。包括 `underflow` 和 `sdram_alive`（`clk_mem` → `clk_pix`）。
- 動畫狀態 `anim_state`（多個位元）`clk_pix` → `clk_mem`：畫面開始事件時鎖住 `frame_tick` 更新後的值，用握手傳過去，傳送時保持不變。
- 像素資料 `clk_mem` → `clk_pix`：雙時脈 M9K（line buffer）。

fps 是多位元的數字，不直接跨時脈域：只傳「寫完一張」事件，在 `clk_pix` 計數。

### VGA 640×480 @ 60 Hz 時序

| 方向 | 可見 | front porch | sync | back porch | 總數 |
| --- | --- | --- | --- | --- | --- |
| 水平（像素） | 640 | 16 | 96 | 48 | 800 |
| 垂直（行） | 480 | 10 | 2 | 33 | 525 |

25 MHz ÷ (800 × 525) ≈ 59.5 Hz。

`frame_tick` 在第 480 行畫完時發出。之後的 45 行（約 1.4 ms）是垂直遮沒區，`clk_mem` 在這段時間換緩衝區，並先把第 0、1 行讀進 line buffer。

### 內部記憶體（M9K）預算

| 用途 | 大小 | 計算 |
| --- | --- | --- |
| 貓的圖塊 ROM | 96 Kbit | 2 份 × 6 格 × 64×32 × 4 bit（格數與尺寸以素材為準） |
| 星星圖塊 ROM | 2 Kbit | 2 份 × 4 格 × 8×8 × 4 bit |
| 調色盤 | 1,152 bit | 2 份 × 3 組 × 16 色 × 12 bit；可以用 LUT 做 |
| line buffer（E1） | 20 Kbit | 2 行 × 640 × 16 bit |
| 寫入 FIFO（E1，v2） | 約 8 Kbit | 估計 512 × 16 bit，實作時再定；放在`sdram_arbiter`的寫入口 |

前三列是 `renderer_core` 裡的東西，所以有兩份：核心路徑一份，E1 的 `frame_writer` 裡一份。

圖塊寬高補到 2 的次方（64×32），ROM 位址就是 `{frame, sy, sx}` 的位元拼接，不需要乘法器。

為什麼 E1 一定要 SDRAM：一張 640×480、16 bit 的畫面是 4.9 Mbit，前後兩張是 9.8 Mbit，遠超過 M9K 的 1.6 Mbit。

### SDRAM 配置（E1）

SDRAM 是 64 MB、16-bit 資料寬度：4 個 bank × 8,192 row × 1,024 column。一行畫面 640 個像素剛好放進一個 row，所以位址配置如下：

- `bank` = 緩衝區編號（0 或 1）
- `row` = y（畫面的第幾行）
- `column` = x

讀一行只要開一次 row。Intel IP 在連續存取同一個 row 時會讓 row 保持開著，接近每個時脈一個 word；存取一中斷或換 bank，就要多花關開 row 的時脈，這也是效能提升 bonus 要改善的地方。頻寬預估：VGA 每秒要讀 640 × 480 × 60 ≈ 18.4 M 個 word，約占 100 MHz 峰值的 18%，其餘給寫入和 refresh。refresh 要在 64 ms 內跑完 8,192 個 row，平均每 7.8 µs 一次。

## 分工

4 人分成三塊。平台端負責所有需要時序思維的模組：時脈、VGA 時序、SDRAM、延遲對齊、頂層整合。繪圖邏輯端：組員 1 寫座標換算和四個圖層，組員 2 寫圖塊 ROM、圖層合成和調色盤。控制與顯示端：組員 3 寫輸入同步、控制 FSM 和七段顯示。組員寫的都是組合邏輯，或照範本寫的 FSM 和 ROM，每個人至少負責一項核心功能。

| 角色 | 負責模組 | 對應功能與 bonus | Q&A 準備範圍 |
| --- | --- | --- | --- |
| 平台：[Brian Duan](https://github.com/iceice666) | `clk_gen`、`vga_timing`、`renderer_core`、`out_mux`、`frame_writer`、`line_buffer`、`sdram_arbiter`、`fps_counter`、SDRAM IP 整合、頂層邏輯（reset、延遲線、0.5 秒計時）、頂層整合與腳位、testbench 框架、範本 | C1、E1、E2；進階 I/O 整合、效能提升（有時間再做） | VGA 時序、PLL、延遲對齊、`renderer_core` 怎麼接各模組、SDRAM、跨時脈域、雙緩衝 |
| 組員 1（姓名） | `coord_scale`、`layer_cat`、`layer_stars`、`layer_rainbow`、`layer_bg`、GIF 轉 .hex 工具 | C2（貓、彩虹、背景）、C3；降低資源（彩虹用邏輯產生） | 座標換算、圖塊範圍判斷、ROM 位址計算、星星移動與閃爍、彩虹波浪怎麼由座標算出 |
| 組員 2（姓名） | `tile_rom`、`layer_mix`、`palette` | C2（圖塊 ROM、圖層合成、調色盤）；降低資源（ROM 格式、調色盤） | ROM 格式與 .hex、透明色、圖層優先順序、調色盤索引、3 組配色、資源用量比較 |
| 組員 3（姓名） | `input_sync`、`ctrl_fsm`、`hex_led` | C4、C5 | 同步與邊緣偵測、FSM 狀態與轉移、二進位轉 BCD |

分工規則：

- 平台先交出 testbench 框架、範本和彩條版本，組員從第一週就能在模擬裡開發，不用等上板。
- 組員的模組照「平台與內容的邊界」的規則寫。
- 每人在自己的 branch 開發、自己 commit，用 pull request 合併，由另一位組員看過。commit 紀錄就是「程式是自己寫的」的證據。
- Q&A 也會問系統架構，每個人都要能講方塊圖和自己模組的上下游。
- 報告和簡報中「各模組設計」由負責人自己寫。

## 驗證計畫

每個模組先在電腦上模擬通過才上板。平台提供 testbench 框架：把圖層模組放進去，就會掃描整張畫面、把每個像素寫成 `.ppm` 圖檔，直接用圖片檢視器打開。每個人還是要為自己的模組寫 testbench（規定要交），只是用這個框架。模擬用 Icarus Verilog + GTKWave，合成用 Quartus Prime Lite。Quartus 不支援 macOS，Icarus 在 macOS 和 Linux 都能跑，全組用 `flake.nix` 鎖定同一個版本；目錄和指令見 [project-structure.md](project-structure.md)。

| 模組 | testbench 做什麼 | 通過條件 | 負責 |
| --- | --- | --- | --- |
| `vga_timing` | 跑 2 張畫面，計算 hsync 週期、vsync 行數、active 區域 | 每行 800 個時脈、每張 525 行、active 剛好 640×480 | 平台 |
| `layer_cat`、`layer_stars` | 放進框架輸出 `.ppm`；不同 `anim_frame`、`star_phase` 各一張 | 圖和預期一樣；存成標準答案檔，之後改程式時自動比對 | 組員 1 |
| `layer_rainbow`、`layer_bg` | 放進框架輸出 `.ppm`；不同 `anim_frame` 各一張 | 色帶位置、波浪偏移正確 | 組員 1 |
| `tile_rom`、`layer_mix` | 用已知內容的 `.hex` 和測試索引檢查 | ROM 讀出的索引正確；透明色和優先順序正確 | 組員 2 |
| `palette` | 每組配色的 16 個索引逐一檢查 | 輸出顏色和表一致 | 組員 2 |
| `input_sync` | 模擬按住按鈕多個時脈再放開，連按數次 | 每次按下只出一個 `key_press` 脈波 | 組員 3 |
| `ctrl_fsm` | 依序送 `key_press`、`sw` 和 `frame_tick`；在兩個 `frame_tick` 之間按 KEY1、撥 SW8 | 狀態轉移、速度、暫停都符合設計；輸出只在 `frame_tick` 改變；`step_count` 到 9999 後回到 0 | 組員 3 |
| `hex_led` | 送入 0–9999 的數值；HEX4 送 0–15 和暫停；送 `tick_500ms` | 七段編碼正確；HEX4 顯示 0–F 和 P；LEDR9 每收到一次 `tick_500ms` 翻轉 | 組員 3 |
| `renderer_core` | 用簡單的測試圖層檢查接線與 `LAT` 延遲對齊 | 各圖層和 ROM 輸出對齊、沒有左右偏移 | 平台 |
| SDRAM IP 整合 | 接 Platform Designer 產生的 SDRAM 模擬模型，寫入後讀回 | 資料一致 | 平台 |
| `line_buffer`、`sdram_arbiter` | 兩個不同頻率的時脈同時寫讀 | 資料不遺失、不重複；故意讓讀取來不及時 `underflow` 會亮 | 平台 |
| 頂層 | 含 SDRAM 模型跑 3 張畫面，輸出 `.ppm` | SW9 = 0 和 SW9 = 1 輸出的圖一樣 | 平台 |

上板順序（每一步通過才做下一步）：

1. 彩條：確認 VGA 時序和腳位。
2. 繪圖器：貓、彩虹、星星。
3. 輸入與七段、LED。
4. SDRAM 自我測試：LED 顯示通過或失敗。
5. SDRAM frame buffer：用 SW9 和直接繪圖對照。

上板除錯用 Quartus 的 Signal Tap 看內部訊號。

## Bonus 計畫

三項 bonus 加起來最多 25%，但規定上限是 20%。優先順序：進階 I/O 整合（做完 E1 就有）→ 降低資源（不用 SDRAM 也能做）→ 效能提升。

| 項目 | 上限 | 改善前（v1） | 改善後（v2） | 量測方式 | 負責 |
| --- | --- | --- | --- | --- | --- |
| 進階 I/O 整合 | 5% | — | VGA 從 SDRAM frame buffer 讀畫面 | demo 時用 SW9 切換來源 | 平台 |
| 降低資源 | 10% | 圖塊 ROM 每個像素直接存 12-bit 顏色；彩虹存成圖 | 改存 4-bit 調色盤索引 + 調色盤查表；彩虹用邏輯產生 | fitter report 的 M9K bit 數、LE 數 | 組員 2（ROM 格式、調色盤）+ 組員 1（彩虹） |
| 效能提升 | 10% | 寫入器每筆寫入等 SDRAM IP 收下才送下一筆；line buffer 的讀取和寫入器的寫入一筆一筆輪流 | 繪圖器副本管線化，寫入連續送出；讀寫各自分批，減少換 bank。IP 在連續存取同一個 row 時會讓 row 保持開著 | E2 的寫入 fps；timing report | 平台 |

照規定要做到的事：

- v1 和 v2 都要有 commit，打 tag（`v1-core`、`v1-sdram`、`v2-palette`、`v2-stream`）方便找。
- 兩個版本都留 fitter report、timing report 截圖和實測數據。
- 報告附兩個版本的關鍵 RTL，說明改了什麼、為什麼會比較好。
- v1 必須是合理的寫法。上面兩個 v1 都是常見的第一版做法，但是否算數由助教判斷，提案時可以先問。

## 時程與里程碑

提案前就先建 repo 開始 commit，讓開發過程從一開始就留在紀錄裡。實作期約一個月，1/5（二）期末報告與 demo。前兩週做到兩個 bonus 的改善前版本（v1），第三週做改善後版本（v2），最後幾天只修 bug、準備 demo。12/25、1/1 放假。

| 日期 | 里程碑 |
| --- | --- |
| 11/22–12/7 | 提案準備：定案功能清單、方塊圖、分工；repo 已加助教為 collaborator |
| 12/8 | 提案，順便問助教 bonus 的 v1 是否算合理、書面報告何時交 |
| 12/13 | 平台交 `renderer_core` 框架、`tile_rom` 範本、testbench `.ppm` 框架；C1 彩條上板 |
| 12/16 | 里程碑 1：C1 + C2 上板，貓會動；SDRAM IP 讀寫自我測試通過 |
| 12/20 | 里程碑 2：C1–C5 完成，tag `v1-core`。保底版本，也是降低資源的改善前版本，存 fitter report |
| 12/23 | 里程碑 3：E1 + E2 完成，tag `v1-sdram`。效能提升的改善前版本，存寫入 fps 和 timing report |
| 12/24–12/30 | 里程碑 4：tag `v2-palette`、`v2-stream`，收集兩個版本的報告與數據 |
| 12/31–1/4 | 停止加功能，只修 bug；錄 demo 影片、寫報告、做簡報、各自準備 Q&A |
| 1/5 | 期末報告與 demo |

各人每週要做的事：

| 期間 | 平台 | 組員 1 | 組員 2 | 組員 3 |
| --- | --- | --- | --- | --- |
| 第 1 週 12/10–12/16 | `clk_gen`、`vga_timing`、`out_mux`、頂層邏輯（reset、延遲線、0.5 秒計時）、彩條上板；框架、範本、testbench 框架；接 SDRAM IP 做自我測試 | GIF 轉 .hex 工具、`coord_scale`、`layer_bg`、`layer_rainbow` | `tile_rom`（照範本）、`palette`、`layer_mix` | `input_sync`、`ctrl_fsm`、`hex_led`，上板確認開關和按鈕 |
| 第 2 週 12/17–12/23 | `frame_writer` v1、`line_buffer`、`fps_counter` | `layer_cat`、`layer_stars`、彩虹波動 | 3 組配色、整合圖層合成 | 接上速度和暫停狀態，HEX 顯示各模式 |
| 第 3 週 12/24–12/30 | `v2-stream` | `v2-palette` 的彩虹改用邏輯產生 | `v2-palette` 的圖塊 ROM 改存 4-bit 索引 | 在教室螢幕實測；整理報告段落 |

進度落後時的取捨：

- E1 第 2 週沒做完：`v1-sdram` 最晚拖到 12/27，效能提升直接放棄。
- `v2-stream` 到 12/30 還不穩定：放棄，不拖進 12/31 以後。
- 核心卡住：先停 v2，全組回來顧 `v1-core`。系統完整性占 45%，比 bonus 重要。

## 風險與備案

最大的風險是 SDRAM，所以它只出現在延伸功能；最差情況下 E1 做不出來，核心功能仍然完整可 demo。

| 風險 | 影響 | 備案 |
| --- | --- | --- |
| 平台進度落後，全組被卡住 | 組員沒有環境可以開發或測試 | 平台最先交 testbench 框架和範本，組員先在模擬裡開發；核心路徑的平台模組很小，SDRAM 只在延伸功能 |
| 工作量不平均，助教質疑分工 | Q&A 和分工評分受影響 | 分工表寫出每位組員模組的實際內容（圖層判斷、圖塊 ROM 與調色盤、FSM 狀態）；每人都至少負責一項核心功能 |
| `DRAM_CLK` 相位調不好 | E1、E2、進階 I/O 整合和效能提升做不出來 | 參考 Terasic 範例的設定再上板實測；SDRAM 只在延伸，核心不受影響 |
| 螢幕不接受 25.000 MHz | 畫面不顯示 | PLL 調到接近 25.175 MHz；demo 前在教室的螢幕先測 |
| 繪圖器延遲和 sync 沒對齊 | 畫面左右偏移幾個像素 | 送到 `out_mux` 的東西都延遲 `LAT` 拍（頂層延遲線、`line_buffer` 補拍）；頂層 testbench 檢查 SW9 兩邊的輸出一樣 |
| 圖層模組寫出 latch | 合成結果和模擬不同 | `always @*` 開頭先給預設值；看 Quartus 的 latch 警告 |
| 跨時脈域沒處理好 | 偶發雜點或畫面錯亂 | 只在平台內處理；單一位元用 2 級正反器，多位元用雙時脈 RAM 或握手；timing report 加上正確的時脈約束 |
| 被懷疑程式是 AI 產生 | 個人或全組扣分 | Verilog 和 testbench 由組員自己寫，AI 用在文件、簡報和行政工作；持續小量 commit；報告註明用過的 AI 工具與用途（包括這份 spec 的草稿） |
| 組員答不出別人模組的問題 | Q&A 個人分數 | demo 前互相講解自己的模組，每人都能講方塊圖 |
| 組員進度落後 | 整合延後 | 介面先定死；每週整合一次；落後的功能往延伸功能移（需助教同意） |

## 待確認事項

- [ ] 組員姓名與角色對應（平台 + 組員 1–3）
- [x] SDRAM 控制器：用 Intel SDRAM Controller IP
- [x] Intel SDRAM IP 有沒有「初始化完成」的狀態訊號：沒有（Altera《Embedded Peripherals IP User Guide》2011 版，只有 `waitrequest` 讓存取等待），LEDR8 改顯示 `sdram_alive`
- [ ] `star_phase` 的意義與寬度：組員 1、3 在提案前決定
- [x] 期末報告與 demo：1/5（二）
- [ ] 書面報告的繳交日期
- [ ] 彩虹貓素材的來源、實際尺寸與格數（影響 ROM 大小）
- [x] repo 已加助教為 collaborator
- [x] 全組共用的模擬工具：Icarus Verilog（macOS、Linux 都能跑），合成用 Quartus Prime Lite
- [x] E3 遊戲模式：不寫進提案
- [x] demo 用的螢幕和線材：教室提供；螢幕不能借回家，線材可以
