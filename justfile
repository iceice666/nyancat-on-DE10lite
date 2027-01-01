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

# --- Bad Apple (X2): the full video as SDRAM data ---------------------------
# Source: Bad Apple!! on YouTube (FtutLA63Cp8), 320x240, 30 fps, 219 s.
# Data format: docs/emulator.md「SDRAM 的位址」.

# Needs yt-dlp, which is not in the dev shell: install it separately, e.g.
# `pip install yt-dlp`. YouTube's signature challenge needs a JavaScript
# runtime, hence --js-runtimes node. 240p is enough, because the packer scales
# to 160x120 and keeps only 1 bit per pixel; H.264 (avc1) first, because the
# other codecs give slightly different pixels after scaling and packing.
# Download the video to build/badapple.mp4.
badapple-video:
    mkdir -p build
    yt-dlp --js-runtimes node --no-playlist -f "bv*[height<=240][vcodec^=avc1]/bv*[height<=240]" -o "build/badapple.mp4" "https://www.youtube.com/watch?v=FtutLA63Cp8"

# scripts/badapple_pack.py writes a 4-byte frame count, then 2,400 bytes per
# frame (120 rows of 5 words, 1 bit per pixel, leftmost pixel in the MSB,
# 1 = white). 30 fps is the whole video: 6,572 frames, 15,772,804 bytes
# (15.04 MB of the 64 MB SDRAM), about 7 seconds. Needs ffmpeg; the dev
# shell's python3 already has Pillow. For small test data use
# `python3 scripts/badapple_pack.py --demo 30 -o build/demo.bin` instead.
# To play it: emu --sdram build/badapple.bin <prog.hex>.
# Pack build/badapple.mp4 into the SDRAM image build/badapple.bin.
badapple-bin fps="30":
    python3 scripts/badapple_pack.py build/badapple.mp4 -o build/badapple.bin --fps {{fps}}

# Both steps, in order: download the video, then pack it.
badapple fps="30": badapple-video (badapple-bin fps)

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
