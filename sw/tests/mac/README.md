# 64 維 signed INT8 內積：CPU vs Streaming MAC

兩版都從主記憶體讀同一份 packed 資料，從零開始算一次，不假設 X 已在周邊。
`data.asm` 每組從低 byte 到高 byte 分別是 X = (i, −i, 127, −128)、
W = (i, 2, −1, 1)，i = 1…16。第 i 組貢獻 i² − 2i − 255，
總和 1496 − 272 − 4080 = **−2856**（raw `0xfffff4d8`）。

- `cpu.asm`：每組把兩個 word 暫存在 RAM，展開四個 lane。左移到最高 byte 再算術右移 24 位以保留正負號，轉為 FIXNUM 做 `fxmul`、`fxadd`。最後轉回 raw。成本包含拆包與暫存存取，不是單測乘法器。
- `mac.asm`：依暫定映射寫 `0xff78` 清零，逐組先寫 X（`0xff80 + offset`），再寫 W（`0xffc0 + offset`）觸發累加，最後讀 `0xff7c`。offset 是 byte 數，從 0 到 60，每次加 4。
- `check.asm`：比對完整 32 位元並保留結果在 stack。停機後 LEDR[9] 亮，LEDR[1] 亮代表通過，LEDR[2] 亮代表不符。若只有 LEDR[9] 亮，不算通過。
- `timing.asm`：直接 halt，不依賴讀回值。只用來量指令路徑。

## 重跑（repo 根目錄，Bash）

```bash
(cd tools && cargo build -p asm -p emu)
d=sw/tests/mac
mkdir -p build/mac
for k in cpu mac; do
  for f in check timing; do
    tools/target/debug/asm -o build/mac/$k-$f.hex "$d/data.asm" "$d/$k.asm" "$d/$f.asm"
  done
done
tools/target/debug/emu --min --max-steps 3000 build/mac/cpu-check.hex
iverilog -g2001 -s tb_cpu -o build/mac/cpu.vvp sim/tb/tb_cpu.v rtl/cpu/*.v
for k in cpu mac; do
  vvp -n build/mac/cpu.vvp +MEM_WAIT=0 +HEX=build/mac/$k-timing.hex +TRACE=build/mac/$k.trace
  wc -l build/mac/$k.trace
done
```

`tb_cpu` 的 trace 行數是本測試執行的指令數。將 `$finish` 的時間（ps）除以 10000 得到模擬總拍數，包含 reset、入口跳轉與停機。兩版用相同設定，不含 LED 檢查。

**限制**：`emu` 未支援 MAC 位址；`tb_cpu` 把 MMIO 當 RAM，MAC 版讀回 `xxxxxxxx` 是預期現象。這個比較只量 CPU 端零等待成本。要驗證實際讀回，需在含 MAC 的 top 用 `mac-check.hex` 作為 `main_ram` 初始映像；上板前確認 Quartus 已納入 `rtl/mac/` 的五個模組。不要用 `mac-timing.hex` 判定正確性。
