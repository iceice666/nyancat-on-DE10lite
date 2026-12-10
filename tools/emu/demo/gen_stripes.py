"""One-off generator for the stripes demo program (not the project assembler).

Writes the stripes demo .hex: diagonal color stripes that move one step per
frame, for NFRAMES frames, then halt. Waits for vblank by polling the swap
flag at 0xFF48 (interfaces.md P6), so it needs no interrupt.
"""
import sys

OP = {
    "halt": 0x01, "pushraw": 0x11, "dup": 0x14, "drop": 0x15,
    "radd": 0x20, "rand": 0x22, "rshl": 0x26, "rshr": 0x27, "req": 0x29,
    "jmp": 0x40, "brnil": 0x42,
    "load_32": 0x52, "store_32": 0x55, "load_abs": 0x56, "store_abs": 0x57,
}
IMM = {"pushraw", "jmp", "brnil", "load_abs", "store_abs"}

NFRAMES = 32
VAR_F = 0x3000   # frame counter (raw)
VAR_X = 0x3004   # word in the row, 0..19
VAR_Y = 0x300c   # row, 0..119
VAR_A = 0x3008   # frame buffer address of word W
TABLE = None     # set below: 16 words, color c repeated in all 8 pixels

ENTRY_NAMES = ["type_error", "overflow", "div_zero", "bounds", "heap_full", "invalid",
               "alignment", "bad_frame", "unimpl", "reserved", "reserved", "reserved",
               "reserved", "reserved", "reserved", "vblank"]

prog = []  # items: ("label", name) | (op, imm_or_label, note) | ("word", value, note)


def L(name):
    prog.append(("label", name))


def I(op, imm=0, note=""):
    prog.append((op, imm, note))


def W(value, note=""):
    prog.append(("word", value, note))


# ---- trap entry table: every trap halts, so an error stops at entry 4n ----
I("jmp", "start", "reset：跳到程式開頭")
for n, e in enumerate(ENTRY_NAMES, start=1):
    I("halt", 0, f"第 {n} 號進入點（{e}）：出錯就停在這裡")

# ---- init ----
L("start")
I("pushraw", 0); I("store_abs", 0xFF40, "目前 task = 0")
I("pushraw", 0); I("store_abs", 0xFF44, "顯示中的 task = 0")
I("pushraw", 0); I("store_abs", VAR_F, "F = 0")

# ---- one frame ----
L("frame")
I("pushraw", 0); I("store_abs", VAR_Y, "Y = 0")
I("pushraw", 0x10); I("pushraw", 16); I("rshl", 0, "0x00100000")
I("store_abs", VAR_A, "A = frame buffer 視窗的開頭")

L("row")
I("pushraw", 0); I("store_abs", VAR_X, "X = 0")

L("pixel")
I("load_abs", VAR_A, "[A]")
I("load_abs", VAR_X)
I("load_abs", VAR_Y); I("pushraw", 3); I("rshr", 0, "Y >> 3")
I("radd", 0, "X + (Y >> 3)")
I("load_abs", VAR_F); I("radd", 0, "X + (Y >> 3) + F")
I("pushraw", 15); I("rand", 0, "c = (X + (Y >> 3) + F) & 15")
I("pushraw", 2); I("rshl", 0, "c * 4")
I("pushraw", "table"); I("radd", 0, "TABLE + 4c")
I("load_32", 0, "[A, 8 個像素都是 c 的字]")
I("store_32", 0, "寫進 frame buffer")
I("load_abs", VAR_A); I("pushraw", 4); I("radd"); I("store_abs", VAR_A, "A += 4")
I("load_abs", VAR_X); I("pushraw", 1); I("radd"); I("dup"); I("store_abs", VAR_X, "X += 1，留一份比較")
I("pushraw", 20); I("req", 0, "X == 20 ?")
I("brnil", "pixel", "這一列還沒畫完就繼續")
I("load_abs", VAR_Y); I("pushraw", 1); I("radd"); I("dup"); I("store_abs", VAR_Y, "Y += 1，留一份比較")
I("pushraw", 120); I("req", 0, "Y == 120 ?")
I("brnil", "row", "還沒畫完就畫下一列")

# ---- swap and wait for vblank ----
I("pushraw", 1); I("store_abs", 0xFF48, "請求交換")
L("wait")
I("load_abs", 0xFF48); I("pushraw", 1); I("rand", 0, "記號")
I("pushraw", 0); I("req", 0, "記號 == 0 ? (vblank 已經對調)")
I("brnil", "wait", "還沒到 vblank 就繼續等")

# ---- next frame ----
I("load_abs", VAR_F); I("pushraw", 1); I("radd"); I("dup"); I("store_abs", VAR_F, "F += 1，留一份比較")
I("pushraw", NFRAMES); I("req", 0, f"F == {NFRAMES} ?")
I("brnil", "frame", "還沒畫完就畫下一張")
I("halt", 0, "畫完了")

# ---- data ----
L("table")
for c in range(16):
    W(c * 0x11111111, f"顏色 {c}，8 個像素都一樣")


def assemble():
    labels, addr = {}, 0
    for item in prog:
        if item[0] == "label":
            labels[item[1]] = addr
        else:
            addr += 4
    out, addr = [], 0
    for item in prog:
        if item[0] == "label":
            out.append(f"// {item[1]}:")
            continue
        if item[0] == "word":
            _, value, note = item
            out.append(f"{value:08x}  // {addr:08x}  .word {value:#010x}    ; {note}")
        else:
            op, imm, note = item
            if isinstance(imm, str):
                text_imm, imm = imm, labels[imm]
            else:
                text_imm = f"{imm:#06x}"
            assert 0 <= imm <= 0xFFFF, (op, imm)
            word = (OP[op] << 24) | (imm if op in IMM else 0)
            text = f"{op} {text_imm}" if op in IMM else op
            line = f"{word:08x}  // {addr:08x}  {text:<20}"
            out.append((line + f" ; {note}" if note else line).rstrip())
        addr += 4
    assert addr < VAR_F, "program overlaps the variables"
    return labels, out


labels, body = assemble()
header = [
    "// stripes: 45 度的彩色斜條紋，每張畫面往左移 8 個像素，畫 %d 張後 halt。" % NFRAMES,
    "// 第 Y 列第 X 個字（8 個像素）的顏色 c = (X + (Y >> 3) + F) & 15，F 是第幾張。每 8 列往右移一個字（8 個像素），所以是 45 度。",
    "// 一個字的 8 個像素同一個顏色，所以像素順序怎麼定都不影響畫面。",
    "// 等 vblank 用讀 0xFF48 的記號（interfaces.md 的 P6），不用中斷。變數放在 0x3000（F）、0x3004（X）、0x3008（A）、0x300c（Y）。",
    "// 一張畫面約 2400 x 28 + 120 x 10 = 68,400 條指令，比預設的 84,000 條一次 vblank 少，所以每次 vblank 都畫得完一張。",
    "// 每行：機器碼  // 位址  指令  說明",
]
with open(sys.argv[1], "w") as f:
    f.write("\n".join(header + body) + "\n")
print({k: hex(v) for k, v in labels.items()})
