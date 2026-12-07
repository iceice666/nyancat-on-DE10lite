# nyancat-on-DE10lite task runner.
# Simulation recipes run on macOS and Linux (inside `nix develop`, or with direnv).
# Quartus recipes need Quartus Prime Lite on PATH, so they only work on Linux/Windows.
# Layout and rules: docs/project-structure.md

set shell := ["bash", "-euo", "pipefail", "-c"]

# Same language level for both tools: Quartus Lite parses Verilog-2001 by default.
std := "-g2001"
out := "sim/out"
qproj := "nyancat"

# List recipes.
default:
    @just --list

# Compile and run one testbench: `just sim tb_vga_timing`. Output goes to sim/out/<tb>/.
sim tb:
    #!/usr/bin/env bash
    set -euo pipefail
    tb_file="sim/tb/{{tb}}.v"
    [ -f "$tb_file" ] || { echo "no such testbench: $tb_file" >&2; exit 1; }
    mkdir -p "{{out}}/{{tb}}"
    # Hand-written RTL, shared testbench helpers (sim/lib/) and sim stand-ins for Quartus IP.
    # Generated IP sim models are compiled only if listed in sim/ip-models.f.
    # -s picks the testbench as the only root, so unused modules are not elaborated.
    find rtl sim/lib sim/models -name '*.v' | sort > "{{out}}/{{tb}}/files.f"
    if [ -f sim/ip-models.f ]; then grep -v -e '^#' -e '^$' sim/ip-models.f >> "{{out}}/{{tb}}/files.f" || true; fi
    iverilog {{std}} -Wall -I rtl -I sim/tb -s "{{tb}}" \
        -o "{{out}}/{{tb}}/{{tb}}.vvp" -c "{{out}}/{{tb}}/files.f" "$tb_file"
    # Run from the repo root, so relative paths in $readmemh / $fopen start at the repo root.
    vvp -n "{{out}}/{{tb}}/{{tb}}.vvp"

# Run every testbench in sim/tb/.
sim-all:
    #!/usr/bin/env bash
    set -euo pipefail
    shopt -s nullglob
    tbs=(sim/tb/tb_*.v)
    [ ${#tbs[@]} -gt 0 ] || { echo "no testbenches in sim/tb/ yet"; exit 0; }
    for f in "${tbs[@]}"; do just sim "$(basename "$f" .v)"; done

# Syntax-check all RTL with Icarus (and Verilator if `verilator=1`).
lint verilator="0":
    #!/usr/bin/env bash
    set -euo pipefail
    files=$(find rtl sim/lib sim/models -name '*.v' | sort)
    [ -n "$files" ] || { echo "no .v files in rtl/ yet"; exit 0; }
    iverilog {{std}} -Wall -I rtl -o /dev/null $files
    if [ "{{verilator}}" = "1" ]; then
        # Stricter check on rtl/ only; stand-ins in sim/models/ are found by module name.
        rtl_files=$(find rtl -name '*.v' | sort)
        [ -z "$rtl_files" ] || verilator --lint-only --no-timing -Wall -Wno-MULTITOP -Wno-STMTDLY -y sim/models $rtl_files
    fi
    echo "lint ok"

# Open a testbench's waveform: `just wave tb_vga_timing` (viewer=surfer for Surfer).
wave tb viewer="gtkwave":
    {{viewer}} "{{out}}/{{tb}}/{{tb}}.vcd"

# Delete simulation output.
clean:
    rm -rf "{{out}}"

# Run swim in the Spade playground: `just spade test`, `just spade build`. Needs `nix develop .#spade`.
spade +args="test":
    cd playground/spade && swim {{args}}

# Full Quartus compile (synthesis, fit, assemble, timing). Needs Quartus on PATH.
build:
    cd quartus && quartus_sh --flow compile {{qproj}}

# Program the board over USB-Blaster with the last build.
program:
    cd quartus && quartus_pgm -m jtag -o "p;output_files/{{qproj}}.sof"

# Delete Quartus build output.
clean-quartus:
    cd quartus && rm -rf db incremental_db output_files simulation greybox_tmp qdb
