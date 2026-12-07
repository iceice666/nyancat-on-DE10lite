# Timing constraints for nyancat-on-DE10lite.

# 50 MHz board oscillator (CLOCK_50, PIN_P11).
create_clock -name CLOCK_50 -period 20.000 [get_ports {CLOCK_50}]

# Create clk_pix, clk_mem and DRAM_CLK from the PLL settings once clk_gen exists.
derive_pll_clocks
derive_clock_uncertainty

# TODO (platform): SDRAM input/output delays for DRAM_* (E1),
# and false paths for the asynchronous SW / KEY inputs.
