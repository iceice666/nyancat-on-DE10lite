# 介面關係圖與接線表

2026-12-07 · 依 [spec.md](spec.md) v7 整理

這份文件把 spec 的「模組規格與介面」畫成接線圖，每一條線都寫出訊號名稱、寬度和時脈域。想先看整體怎麼接，讀「偽代碼版接線」那一節。第一版畫圖時找到 13 個 spec 沒寫清楚的地方，討論後的決定已經寫回 spec v5，整理在最後的「已決定事項」。少數板上腳位的細節（七段的小數點、SDRAM 控制線名稱）來自 DE10-Lite 腳位表，表裡有註明。

## 怎麼看這三張圖

- **框線顏色**代表負責人：粉紅是平台，黃色是組員 1，綠色是組員 2，藍色是組員 3，灰色虛線框是 Intel IP 或板上硬體。粉紅虛線框是平台在頂層做、沒有獨立模組的邏輯（reset 產生、延遲線、0.5 秒計時）。
- **線的顏色**代表時脈域：黑色是 `clk_pix`，橘色是 `clk_mem`。
- **圓圈**標在跨時脈域的地方，數字是同步方法：① 2 級正反器、② toggle + 2 級正反器、③ 握手、④ 雙時脈 M9K。
- **紅字 `[?]`** 是寬度還沒定：`star_phase` 由組員 1、3 在提案前決定；`rom_addr` 和 Avalon `address` 等素材和 IP 設定定了再填。

| 圖 | 範圍 | 給誰看 |
| --- | --- | --- |
| 圖 1 | 頂層：時脈、reset、核心路徑 C1–C5 | 全組，Q&A 講方塊圖用 |
| 圖 2 | `renderer_core` 內部 | 組員 1、組員 2、平台 |
| 圖 3 | E1、E2 的 SDRAM 路徑和跨時脈域 | 平台；組員 3 看 `hex_led` 的三條輸入 |

## 偽代碼版接線

圖太密的時候先看這一節。內容和三張圖、三張接線表相同，只是換一種寫法；寬度和備註仍然查接線表。

讀法：

- 每一行是 `輸出 = 模組(輸入)`。一行就是一個模組和它全部的線。
- 同一個名字出現在兩行，代表這兩個模組之間有一條線。
- 時脈和 reset 不寫。每一段的標題寫了時脈域，那一段的模組都接那個時脈和它的 reset；`renderer_core`（含 `tile_rom`）和 `out_mux` 不接 reset。
- 中文名字的動作（拼接、延遲、0.5 秒計時）是平台在頂層做的邏輯，沒有獨立模組。
- ①②③④ 和圖上的圓圈相同。名字後面的 `@mem`、`@pix` 表示「已經同步到那個時脈域」。
- 接線表沒有名字的線，這裡取的名字（`rgb_direct`、`rgb_sdram`、`x_d`、`rst_pix`、`cat_idx` 這些）只是方便讀，不是定案的訊號名稱。
- 這不是 Verilog，不能拿來合成。頂層和 `renderer_core` 的例化仍由平台自己寫。

### 頂層（對應圖 1、T1–T33）

```text
# ── 時脈和 reset ─────────────────────────────────────────────
clk_pix, clk_mem, DRAM_CLK, locked = clk_gen(CLOCK_50)

reset 請求 = KEY[0] 按下  或  locked 還沒拉高
rst_pix    = ①(reset 請求)                  # 同步到 clk_pix
rst_mem    = ①(reset 請求)                  # 同步到 clk_mem

# ── 核心路徑：全部在 clk_pix ─────────────────────────────────
sw, key_press = input_sync(SW, KEY[1])      # 裡面做 ① 和邊緣偵測

x, y, active, hsync, vsync, frame_tick = vga_timing()

anim_frame, star_phase, palette_sel, paused, test_mode, step_count
        = ctrl_fsm(sw, key_press, frame_tick)

anim_state = 拼接(star_phase, palette_sel, anim_frame)      # 高位 → 低位
rgb_direct = renderer_core(x, y, anim_state)                # 晚 LAT 拍出來

x_d, hsync_d, vsync_d, active_d = 延遲 LAT 拍(x, hsync, vsync, active)
tick_500ms = 0.5 秒計時()

VGA_R, VGA_G, VGA_B, VGA_HS, VGA_VS
        = out_mux(rgb_direct, rgb_sdram,                    # 兩個畫面來源
                  x_d, hsync_d, vsync_d, active_d,
                  test_mode, sw[9])

HEX0–HEX5, LEDR
        = hex_led(palette_sel, sw[3:0], sw[9], paused, anim_frame, step_count,
                  tick_500ms,
                  fps, underflow@pix, sdram_alive@pix)      # 這三條來自 E1、E2
```

### `renderer_core` 內部（對應圖 2、R1–R15）

```text
renderer_core(x, y, anim_state) → rgb：

    anim_frame, palette_sel, star_phase = 拆開(anim_state)
    lx, ly = coord_scale(x, y)

    # 四個圖層：同一組輸入，各自回答「要不要畫、畫什麼」
    cat_in_box,  cat_rom_addr  = layer_cat    (lx, ly, anim_frame, star_phase)
    star_in_box, star_rom_addr = layer_stars  (lx, ly, anim_frame, star_phase)
    rb_hit,      rb_idx        = layer_rainbow(lx, ly, anim_frame, star_phase)
    bg_idx                     = layer_bg     (lx, ly)

    # ROM 是同步讀取，結果晚出來；另外五條線延遲同樣的拍數
    cat_idx, star_idx = tile_rom(cat_rom_addr, star_rom_addr)
    cat_in_box', star_in_box', rb_hit', rb_idx', bg_idx'
            = 對齊暫存器(cat_in_box, star_in_box, rb_hit, rb_idx, bg_idx)

    idx = layer_mix(cat_in_box',  cat_idx,                  # 貓 > 星星 > 彩虹 > 背景
                    star_in_box', star_idx,
                    rb_hit',      rb_idx',
                    bg_idx')
    rgb = palette(idx, palette_sel)                         # palette_sel 不用延遲

    # 從 x、y 進來到 rgb 出去，總共 LAT 拍
```

### E1、E2（對應圖 3、S1–S21）

```text
# ── clk_pix 端 ───────────────────────────────────────────────
rgb_sdram, 請讀下一行 = line_buffer.讀端(x, y)              # 輸出補到 LAT 拍
fps = fps_counter(寫完一張@pix, tick_500ms)

# ── 跨時脈域：E1、E2 的每一條都列在這裡 ──────────────────────
畫面開始@mem    = ②(frame_tick)                             # clk_pix → clk_mem
anim_state@mem  = ③(anim_state，畫面開始時鎖住)              # clk_pix → clk_mem
請讀下一行@mem  = ②(請讀下一行)                             # clk_pix → clk_mem
寫完一張@pix    = ②(寫完一張)                               # clk_mem → clk_pix
underflow@pix   = ①(underflow)                              # clk_mem → clk_pix
sdram_alive@pix = ①(sdram_alive)                            # clk_mem → clk_pix
像素資料：④，在 line_buffer 裡面                             # clk_mem → clk_pix

# ── clk_mem 端 ───────────────────────────────────────────────
有寫入請求, 寫入位址, 寫入資料, 前緩衝區編號, 寫完一張
        = frame_writer(anim_state@mem, 畫面開始@mem, 寫入收下了)
          # 自己掃描 640×480 的座標，交給裡面第二份 renderer_core 算顏色
          # 有東西要寫才拉起「有寫入請求」；看到「寫入收下了」才換下一個像素

address, read, write, writedata, 寫入收下了, underflow, sdram_alive
        = sdram_arbiter(有寫入請求, 寫入位址, 寫入資料, 前緩衝區編號,
                        畫面開始@mem, 請讀下一行@mem,
                        waitrequest, readdatavalid)

readdata, readdatavalid, waitrequest, DRAM_*
        = SDRAM IP(address, read, write, writedata)

line_buffer.寫端(readdata, readdatavalid)                   # 寫進雙時脈 M9K
```

## 圖 1　頂層接線

![圖 1　頂層接線：核心路徑](interface-top.svg)

| # | 訊號 | 寬度 | 從 | 到 | 時脈域 | 備註 |
| --- | --- | --- | --- | --- | --- | --- |
| T1 | `CLOCK_50` | 1 | 板上振盪器 | `clk_gen` | 50 MHz | 只給 PLL 用 |
| T2 | `clk_pix` | 1 | `clk_gen` | 核心模組、`line_buffer` 讀端、`fps_counter` | — | 25 MHz |
| T3 | `clk_mem` | 1 | `clk_gen` | `frame_writer`、SDRAM IP、`line_buffer` 寫端、`sdram_arbiter` | — | 100 MHz |
| T4 | `DRAM_CLK` | 1 | `clk_gen` | SDRAM 晶片 | — | 100 MHz，相位偏移要上板調 |
| T5 | `locked` | 1 | `clk_gen` | reset 產生 | 非同步 → 兩個時脈域 ① | |
| T6 | `KEY[0]` | 1 | 板上按鈕 | reset 產生 | 非同步 → 兩個時脈域 ① | 按下為 0 |
| T7 | reset（`clk_pix` 用） | 1 | reset 產生 | `clk_pix` 的模組 | `clk_pix` | 高電位有效、同步 reset |
| T8 | reset（`clk_mem` 用） | 1 | reset 產生 | `clk_mem` 的模組，含 SDRAM IP | `clk_mem` | 高電位有效、同步 reset |
| T9 | `SW[9:0]` | 10 | 板上開關 | `input_sync` | 非同步 → `clk_pix` ① | |
| T10 | `KEY[1]` | 1 | 板上按鈕 | `input_sync` | 非同步 → `clk_pix` ① | 板上已有硬體防彈跳 |
| T11 | `sw` | 10 | `input_sync` | `ctrl_fsm` | `clk_pix` | SW[3:0] 速度、SW4 暫停、SW8 測試模式 |
| T12 | `sw[9]` | 1 | `input_sync` | `out_mux`、`hex_led` | `clk_pix` | 選畫面來源；同時切換 HEX3–HEX0 |
| T13 | `sw[3:0]` | 4 | `input_sync` | `hex_led` | `clk_pix` | HEX4 顯示速度 |
| T14 | `key_press` | 1 | `input_sync` | `ctrl_fsm` | `clk_pix` | 每次按下一個脈波 |
| T15 | `frame_tick` | 1 | `vga_timing` | `ctrl_fsm`、畫面開始事件（圖 3） | `clk_pix` | 第 480 行畫完時一個脈波 |
| T16 | `x`、`y` | 10 + 10 | `vga_timing` | `renderer_core`、`line_buffer` 讀端 | `clk_pix` | |
| T17 | `x`、`hsync`、`vsync`、`active` | 10 + 1 + 1 + 1 | `vga_timing` | 延遲線 | `clk_pix` | |
| T18 | 延遲後的 `x`、`hsync`、`vsync`、`active` | 10 + 1 + 1 + 1 | 延遲線 | `out_mux` | `clk_pix` | 延遲 `LAT` 拍，和 `rgb` 對齊；彩條用這個 `x` |
| T19 | `anim_frame` | 3 | `ctrl_fsm` | 頂層拼成 `anim_state`（T33）、`hex_led` | `clk_pix` | 只在 `frame_tick` 更新 |
| T20 | `star_phase` | `[?]` | `ctrl_fsm` | 頂層拼成 `anim_state`（T33） | `clk_pix` | 意義和寬度由組員 1、3 決定 |
| T21 | `palette_sel` | 2 | `ctrl_fsm` | 頂層拼成 `anim_state`（T33）、`hex_led` | `clk_pix` | 只在 `frame_tick` 更新；按 KEY1 先記住 |
| T22 | `test_mode` | 1 | `ctrl_fsm` | `out_mux` | `clk_pix` | 由 SW8 決定，只在 `frame_tick` 切換 |
| T23 | `paused` | 1 | `ctrl_fsm` | `hex_led` | `clk_pix` | 暫停時 HEX4 顯示 P |
| T24 | `step_count` | 14 | `ctrl_fsm` | `hex_led` | `clk_pix` | 動畫累計前進的格數，0–9999 |
| T25 | `tick_500ms` | 1 | 0.5 秒計時 | `hex_led`、`fps_counter` | `clk_pix` | 每 0.5 秒一個脈波 |
| T26 | `rgb` | 12 | `renderer_core` | `out_mux` | `clk_pix` | 直接繪圖來源，延遲 `LAT` |
| T27 | `rgb`（SDRAM 來源） | 12 | `line_buffer` 讀端 | `out_mux` | `clk_pix` | E1；補到 `LAT` 拍 |
| T28 | `fps`、`underflow`、`sdram_alive` | `[?]` + 1 + 1 | 圖 3 | `hex_led` | `clk_pix` | 見 S13、S15、S16 |
| T29 | `VGA_R`、`VGA_G`、`VGA_B` | 各 4 | `out_mux` | VGA 接頭 | `clk_pix` | 非 active 區域輸出黑色 |
| T30 | `VGA_HS`、`VGA_VS` | 各 1 | `out_mux` | VGA 接頭 | `clk_pix` | 負極性 |
| T31 | `HEX0`–`HEX5` | 各 8 | `hex_led` | 七段顯示器 | `clk_pix` | 低電位亮；第 7 位是小數點（DE10-Lite 腳位表） |
| T32 | `LEDR` | 10 | `hex_led` | LED | `clk_pix` | [5:0] 目前動畫格、7 underflow、8 `sdram_alive`、9 心跳 |
| T33 | `anim_state` | 5 + `[?]` | 頂層拼接 | `renderer_core`、`frame_writer`（經 ③） | `clk_pix` | `[2:0]` `anim_frame`、`[4:3]` `palette_sel`、`[?:5]` `star_phase` |

七段和 LED 的內容：

| 位置 | 內容 |
| --- | --- |
| HEX5 | 配色編號（`palette_sel`） |
| HEX4 | 速度，十六進位 0–F（`sw[3:0]`）；暫停時顯示 P |
| HEX3–HEX0 | `sw[9]` = 0：動畫累計格數 `step_count`；`sw[9]` = 1：寫入 fps |
| LEDR[5:0] | 目前動畫格，一次亮一顆（`anim_frame`） |
| LEDR7 | 出過 underflow 就保持亮 |
| LEDR8 | SDRAM 第一次回傳讀取資料後保持亮 |
| LEDR9 | 每收到一次 `tick_500ms` 翻轉，每秒閃一次 |

## 圖 2　`renderer_core` 內部

![圖 2　renderer_core 內部接線](interface-renderer.svg)

`renderer_core` 是平台的框架。除了 `tile_rom`，組員的模組都只用 `assign` 和 `always @*`；`tile_rom` 照平台提供的範本寫，是 M9K 同步讀取，會有讀取延遲。平台把另外五個訊號延遲同樣的時脈數，讓它們和 ROM 輸出同一拍到達 `layer_mix`，所以組員的模組都不用處理延遲。

| # | 訊號 | 寬度 | 從 | 到 | 備註 |
| --- | --- | --- | --- | --- | --- |
| R1 | `x`、`y` | 10 + 10 | `renderer_core` 輸入 | `coord_scale` | 核心路徑來自 `vga_timing`，E1 來自 `frame_writer` |
| R2 | `lx`、`ly` | 8 + 7 | `coord_scale` | 四個圖層 | 螢幕座標右移 2 位；範圍 0–159、0–119 |
| R3 | `anim_frame`、`star_phase` | 3 + `[?]` | 從 `anim_state` 拆出 | `layer_cat`、`layer_stars`、`layer_rainbow` | `layer_bg` 只用邏輯座標 |
| R4 | `rom_addr`（貓） | `[?]` | `layer_cat` | `tile_rom` | 等素材尺寸 |
| R5 | `rom_addr`（星星） | `[?]` | `layer_stars` | `tile_rom` | 等素材尺寸 |
| R6 | `in_box`（貓） | 1 | `layer_cat` | 對齊暫存器 → `layer_mix` | |
| R7 | `in_box`（星星） | 1 | `layer_stars` | 對齊暫存器 → `layer_mix` | |
| R8 | `hit`（彩虹） | 1 | `layer_rainbow` | 對齊暫存器 → `layer_mix` | |
| R9 | `idx`（彩虹） | 4 | `layer_rainbow` | 對齊暫存器 → `layer_mix` | |
| R10 | `idx`（背景） | 4 | `layer_bg` | 對齊暫存器 → `layer_mix` | 背景永遠有顏色，沒有 `hit` |
| R11 | `idx`（貓） | 4 | `tile_rom` | `layer_mix` | 索引 0 代表透明 |
| R12 | `idx`（星星） | 4 | `tile_rom` | `layer_mix` | 索引 0 代表透明 |
| R13 | `idx` | 4 | `layer_mix` | `palette` | 優先順序：貓 > 星星 > 彩虹 > 背景 |
| R14 | `palette_sel` | 2 | 從 `anim_state` 拆出 | `palette` | 只在 `frame_tick`（遮沒區）改變，不用延遲 |
| R15 | `rgb` | 12 | `palette` | `renderer_core` 輸出 | 從 R1 到這裡總共 `LAT` 個時脈 |

spec 的記憶體預算寫「ROM 位址就是 `{frame, sy, sx}` 的位元拼接」，所以 `rom_addr` 的寬度是三段位元數相加。照預算的尺寸推算，貓是 6 格 × 64×32，約 3 + 5 + 6 = 14 bit；星星是 4 格 × 8×8，約 2 + 3 + 3 = 8 bit。素材尺寸還沒定，所以圖上仍寫 `[?]`。

## 圖 3　E1、E2 與跨時脈域

![圖 3　E1、E2 接線與跨時脈域](interface-e1.svg)

| # | 訊號 | 寬度 | 從 | 到 | 時脈域 | 備註 |
| --- | --- | --- | --- | --- | --- | --- |
| S1 | `anim_state` | 5 + `[?]` | 頂層拼接 | `frame_writer` | `clk_pix` → `clk_mem` ③ | 畫面開始事件時鎖住 `frame_tick` 更新後的值，傳送時保持不變 |
| S2 | 畫面開始事件 | 1 | `frame_tick` | `frame_writer`、`sdram_arbiter` | `clk_pix` → `clk_mem` ② | 交換緩衝區、讀取行號歸零、先讀第 0、1 行 |
| S3 | 寫入請求：有請求、位址、資料 | 1 + `[?]` + 16 | `frame_writer` | `sdram_arbiter` | `clk_mem` | 「有請求」是 1 的時候位址和資料才算數；`frame_writer` 寫完一張、在等畫面開始事件時是 0。v2 先進寫入 FIFO |
| S4 | 前緩衝區編號 | 1 | `frame_writer` | `sdram_arbiter` | `clk_mem` | 同一個時脈域，直接接 |
| S5 | 請讀下一行事件 | 1 | `line_buffer` 讀端 | `sdram_arbiter` | `clk_pix` → `clk_mem` ② | 不帶行號，`sdram_arbiter`自己數 |
| S6 | `address` | `[?]` | `sdram_arbiter` | SDRAM IP | `clk_mem` | Avalon-MM；bank = 緩衝區、row = y、column = x |
| S7 | `read`、`write` | 各 1 | `sdram_arbiter` | SDRAM IP | `clk_mem` | |
| S8 | `writedata` | 16 | `sdram_arbiter` | SDRAM IP | `clk_mem` | 其中 12 bit 是顏色 |
| S9 | `waitrequest` | 1 | SDRAM IP | `sdram_arbiter` | `clk_mem` | IP 初始化期間也用它讓存取等待 |
| S10 | `readdatavalid` | 1 | SDRAM IP | `sdram_arbiter` | `clk_mem` | 用來判斷一行填完了沒、設 `sdram_alive` |
| S11 | `readdata`、`readdatavalid` | 16 + 1 | SDRAM IP | `line_buffer` 寫端 | `clk_mem` | |
| S12 | 像素資料 | — | `line_buffer` 寫端 | `line_buffer` 讀端 | `clk_mem` → `clk_pix` ④ | 雙時脈 M9K，兩行乒乓 |
| S13 | `underflow` | 1 | `sdram_arbiter` | `hex_led` → LEDR7 | `clk_mem` → `clk_pix` ① | 收到請讀下一行時上一行還沒填完就設；保持到 reset |
| S14 | 寫完一張事件 | 1 | `frame_writer` | `fps_counter` | `clk_mem` → `clk_pix` ② | |
| S15 | `fps` | `[?]` | `fps_counter` | `hex_led` | `clk_pix` | 每兩個 `tick_500ms` 結算一次；顯示 0–9999 |
| S16 | `sdram_alive` | 1 | `sdram_arbiter` | `hex_led` → LEDR8 | `clk_mem` → `clk_pix` ① | 第一次收到讀取資料就設；保持到 reset |
| S17 | `rgb`（SDRAM 來源） | 12 | `line_buffer` 讀端 | `out_mux` | `clk_pix` | 同 T27 |
| S18 | `DRAM_DQ` | 16，雙向 | SDRAM IP | SDRAM 晶片 | — | |
| S19 | `DRAM_ADDR`、`DRAM_BA` | 13 + 2 | SDRAM IP | SDRAM 晶片 | — | |
| S20 | `DRAM_CS_N`、`DRAM_RAS_N`、`DRAM_CAS_N`、`DRAM_WE_N`、`DRAM_CKE`、`DRAM_LDQM`、`DRAM_UDQM` | 各 1 | SDRAM IP | SDRAM 晶片 | — | 控制線；spec 只寫 `DRAM_*`，名稱照 DE10-Lite 腳位表 |
| S21 | 寫入收下了 | 1 | `sdram_arbiter` | `frame_writer` | `clk_mem` | 這一拍收下了目前的寫入請求。`frame_writer` 看到才換下一個像素，沒看到就讓位址和資料保持不變 |

## 已決定事項（2026-12-07）

| # | 原本的問題 | 決定 | 理由 |
| --- | --- | --- | --- |
| Q1 | reset 由誰產生、怎麼同步 | 頂層把「KEY0 按下或 `locked` 還沒拉高」合成 reset 請求，`clk_pix`、`clk_mem` 各用 2 級正反器同步 | reset 放開的時間點要對齊時脈，所有正反器才會在同一拍開始動；`input_sync` 自己也需要 reset，不能拿來產生 reset |
| Q2 | sync 怎麼和 `rgb` 對齊；彩條需要 `x` | 頂層延遲線把 `x`、`hsync`、`vsync`、`active` 延遲 `LAT` 拍交給 `out_mux`；`line_buffer` 輸出補到 `LAT` | 兩個畫面來源的延遲必須一樣，`out_mux` 只有一組 sync；對齊集中在頂層一個地方 |
| Q3 | `star_phase`、`rom_addr` 的寬度 | `star_phase` 由組員 1、3 在提案前決定；`rom_addr` 等素材尺寸 | 這兩個都屬於內容端的設計 |
| Q4 | `paused` 接到哪裡 | 接給 `hex_led`，暫停時 HEX4 顯示 P | 暫停時速度沒有作用，拿 HEX4 顯示 P 最清楚 |
| Q5 | `hex_led` 的輸入清單 | HEX4 十六進位；HEX3–HEX0 顯示 `step_count`，`sw[9]` = 1 時顯示 fps；平台做共用的 `tick_500ms` | 開關的 16 種速度都看得到；累計格數能證明速度和暫停有效；不用多佔開關 |
| Q6 | `palette_sel` 要不要延遲 | 不用。動畫狀態只在 `frame_tick` 更新 | `frame_tick` 在遮沒區，改變碰不到可見像素；兩條畫面路徑看到的狀態也一定相同 |
| Q7 | 換緩衝區用哪個訊號 | `frame_tick` 用 toggle 傳到 `clk_mem`；`frame_tick` 定在第 480 行畫完時 | 整個系統只有一個「畫面邊界」；之後的 45 行遮沒區（約 1.4 ms）夠換緩衝區和先讀第 0、1 行 |
| Q8 | 讀取端怎麼知道前緩衝區 | `frame_writer` 在 `clk_mem` 內直接接給`sdram_arbiter`；`sdram_arbiter`自己數行號 | 兩者同一個時脈域，不用跨；行號是多位元，不傳 |
| Q9 | `fps` 怎麼傳到 `hex_led` | 只傳寫完一張事件（②），`fps_counter` 改到 `clk_pix` 計數 | 多位元的數字跨時脈域會讀到拼湊的值，改成只傳 1 位元的事件 |
| Q10 | LEDR8 顯示什麼 | `sdram_alive`：第一次收到讀取資料後保持亮 | Intel SDRAM IP 沒有初始化完成的訊號；畫面本身已能證明資料正確 |
| Q11 | 寫入 FIFO 放哪裡 | `sdram_arbiter`的寫入口，v2 才加 | 排程的判斷集中在一個模組，bonus 的改善前後比較好說明 |
| Q12 | 測試模式由誰決定 | `ctrl_fsm` 讀 SW8，輸出 `test_mode` 給 `out_mux` | 只有一個地方決定模式；切換也只在 `frame_tick`，不會出現半張貓、半張彩條 |
| Q13 | `underflow` 在哪一端判斷 | `sdram_arbiter`（`clk_mem`）：收到請讀下一行時上一行還沒填完就設 | 沿用已經有的請讀下一行，不用新增 toggle；記號只會從 0 變 1，2 級正反器就能傳 |
| Q14 | `renderer_core` 的動畫狀態要分開接還是包成一組 | 頂層拼成 `anim_state`：`[2:0]` `anim_frame`、`[4:3]` `palette_sel`、`[?:5]` `star_phase`；`renderer_core` 在裡面拆開 | E1 握手時整組一起傳，三個欄位一定屬於同一張畫面；`star_phase` 寬度定案時只改總寬度，放最高位讓前兩個欄位不用移動 |
| Q15 | `renderer_core`、`out_mux`、`tile_rom` 要不要接 reset | 不接 | 只讓資料流過、不記狀態，reset 放開後 `LAT` 拍內就換成正確的值；最多影響第一張畫面開頭幾個像素 |
| Q16 | `frame_writer` 和 `sdram_arbiter` 之間一筆寫入怎麼交接 | `frame_writer` 送 1 位元的「有寫入請求」，`sdram_arbiter` 回 1 位元的「寫入收下了」；兩者同在 `clk_mem`，直接接。同一拍兩個都是 1，這筆才算寫進去 | `frame_writer` 寫完一張後要等畫面開始事件，這段時間沒有東西要寫，光看位址和資料分不出來。SDRAM IP 只有一個 Avalon 口，讀和寫都由 `sdram_arbiter` 送出去，`waitrequest` 只有它看得到；而且它在送讀取的時候，`waitrequest` 放下不代表寫入被收下 |

Q10 的根據：Altera《Embedded Peripherals IP User Guide》2011 年 6 月版第 2 章，SDRAM Controller Core 的方塊圖只有時脈、Avalon-MM（含 `waitrequest`、`readdatavalid`）和接 SDRAM 的腳位。新版 Quartus 的 IP 埠清單要在 Platform Designer 產生後再確認一次。

## 還沒定的事

- `star_phase` 的意義與寬度：組員 1、3 在提案前決定。
- `rom_addr` 的寬度：等素材尺寸。
- Avalon `address` 的寬度：等 Platform Designer 的 IP 設定。
- `fps` 的寬度：顯示範圍是 0–9999，實作時再定。
