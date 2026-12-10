# Timing constraints for nyancat-on-DE10lite.

# 50 MHz board oscillator (CLOCK_50, PIN_P11).
create_clock -name CLOCK_50 -period 20.000 [get_ports {CLOCK_50}]

# Create the PLL clocks from the PLL settings once clk_gen exists.
# Proposal in docs/spec.md, not yet agreed by the group: one 25 MHz clock
# shared by the CPU and VGA. The SDRAM clock and DRAM_CLK (X2) are still open.
derive_pll_clocks
derive_clock_uncertainty

# TODO: SDRAM input/output delays for DRAM_* (X2),
# and false paths for the asynchronous SW / KEY inputs.
