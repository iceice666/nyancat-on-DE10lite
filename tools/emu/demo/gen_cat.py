"""One-off generator for the rainbow cat demo (not the project assembler).

An original pixel cat with a rainbow trail, drawn here in Python as 4
animation frames (rainbow wave, cat bob, stars moving left). The SLM32
program only copies frame (F & 3) into the frame buffer each vblank, so the
picture data can later be swapped for the output of the GIF-to-hex script.

Pixel order: the leftmost pixel of a word is in the highest 4 bits, the
same as the emulator's current image output. Palette: the emulator's
temporary 16-color table.
"""
import sys

W_PIX, H_PIX = 160, 120
BG, STAR, OUTLINE, FUR, PINK, WHITE = 1, 15, 0, 7, 13, 15
RAINBOW = [12, 6, 14, 10, 9, 5]  # red, brown/orange, yellow, green, blue, purple
NFRAMES = 32
NANIM = 4

OP = {
    "halt": 0x01, "pushraw": 0x11, "dup": 0x14,
    "radd": 0x20, "rand": 0x22, "rshl": 0x26, "req": 0x29,
    "jmp": 0x40, "brnil": 0x42,
    "load_32": 0x52, "store_32": 0x55, "load_abs": 0x56, "store_abs": 0x57,
}
IMM = {"pushraw", "jmp", "brnil", "load_abs", "store_abs"}
VAR_F, VAR_S, VAR_A, VAR_N = 0xFE00, 0xFE04, 0xFE08, 0xFE0C
ENTRY_NAMES = ["type_error", "overflow", "div_zero", "bounds", "heap_full", "invalid",
               "alignment", "bad_frame", "unimpl", "reserved", "reserved", "reserved",
               "reserved", "reserved", "reserved", "vblank"]


# ---------------------------------------------------------------- picture
def in_ellipse(x, y, cx, cy, rx, ry):
    return ((x - cx) / rx) ** 2 + ((y - cy) / ry) ** 2 <= 1.0


def in_triangle(x, y, a, b, c):
    def side(p, q, r):
        return (p[0] - r[0]) * (q[1] - r[1]) - (q[0] - r[0]) * (p[1] - r[1])
    d1, d2, d3 = side((x, y), a, b), side((x, y), b, c), side((x, y), c, a)
    neg = d1 < 0 or d2 < 0 or d3 < 0
    pos = d1 > 0 or d2 > 0 or d3 > 0
    return not (neg and pos)


STARS = [(10, 10), (40, 25), (75, 8), (120, 18), (150, 35), (20, 95),
         (55, 108), (95, 100), (135, 90), (150, 112), (5, 60), (140, 62)]


def draw(frame):
    img = [[BG] * W_PIX for _ in range(H_PIX)]

    # stars: move 8 px left per frame, twinkle between a dot and a plus
    for sx, sy in STARS:
        x = (sx - 8 * frame) % W_PIX
        pts = [(0, 0)] if (sx + frame) % 2 else [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)]
        for dx, dy in pts:
            if 0 <= x + dx < W_PIX and 0 <= sy + dy < H_PIX:
                img[sy + dy][x + dx] = STAR

    bob = frame % 2  # the cat moves down 1 px on odd frames

    # rainbow: 6 bands of 4 px, each 8-px column block waves up or down
    top = 50 + bob
    for x in range(0, 66):
        wave = 2 if ((x // 8) + frame) % 2 else 0
        for i, color in enumerate(RAINBOW):
            for k in range(4):
                y = top + wave + 4 * i + k
                if 0 <= y < H_PIX:
                    img[y][x] = color

    # cat mask and colors
    cat = {}
    def put(x, y, c):
        cat[(x, y)] = c

    for y in range(H_PIX):
        for x in range(W_PIX):
            yy = y - bob
            body = 64 <= x <= 102 and 50 <= yy <= 74 and not (
                (x in (64, 102)) and (yy in (50, 74)))
            head = in_ellipse(x, yy, 110, 58, 15, 13)
            ear_l = in_triangle(x, yy, (97, 50), (100, 36), (108, 47))
            ear_r = in_triangle(x, yy, (112, 47), (120, 36), (123, 50))
            legs = 75 <= yy <= 79 and any(lx <= x <= lx + 4 for lx in
                   ((66, 76, 88, 96) if frame % 2 == 0 else (68, 78, 86, 94)))
            tail = 56 <= x <= 63 and 54 <= yy <= 57 + (1 if x % 4 < 2 else 0)
            if body or head or ear_l or ear_r or legs or tail:
                put(x, y, FUR)
            if in_triangle(x, yy, (100, 47), (101, 40), (105, 46)) or \
               in_triangle(x, yy, (115, 46), (119, 40), (120, 47)):
                put(x, y, PINK)

    # outline: cat pixels next to a non-cat pixel
    for (x, y), c in list(cat.items()):
        if any((x + dx, y + dy) not in cat for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1))):
            cat[(x, y)] = OUTLINE

    # face: eyes with a highlight, cheeks, mouth
    def face(x, y, c):
        cat[(x, y + bob)] = c
    for ex in (104, 115):
        for dx in (0, 1):
            for dy in (0, 1, 2):
                face(ex + dx, 54 + dy, OUTLINE)
        face(ex, 54, WHITE)
    for cx in (100, 101, 119, 120):
        face(cx, 61, PINK)
    face(110, 59, PINK)
    for mx, my in ((107, 62), (108, 63), (109, 62), (110, 63), (111, 62), (112, 63), (113, 62)):
        face(mx, my, OUTLINE)

    for (x, y), c in cat.items():
        if 0 <= x < W_PIX and 0 <= y < H_PIX:
            img[y][x] = c
    return img


def pack(img):
    words = []
    for y in range(H_PIX):
        for w in range(20):
            v = 0
            for i in range(8):
                v = (v << 4) | img[y][8 * w + i]  # leftmost pixel in the highest 4 bits
            words.append(v)
    return words


# ---------------------------------------------------------------- program
prog = []


def L(name):
    prog.append(("label", name))


def I(op, imm=0, note=""):
    prog.append((op, imm, note))


def Wd(value, note=""):
    prog.append(("word", value, note))


I("jmp", "start", "reset：跳到程式開頭")
for n, e in enumerate(ENTRY_NAMES, start=1):
    I("halt", 0, f"第 {n} 號進入點（{e}）：出錯就停在這裡")

L("start")
I("pushraw", 0); I("store_abs", 0xFF40, "目前 task = 0")
I("pushraw", 0); I("store_abs", 0xFF44, "顯示中的 task = 0")
I("pushraw", 0); I("store_abs", VAR_F, "F = 0")

L("frame")
I("load_abs", VAR_F); I("pushraw", NANIM - 1); I("rand", 0, "k = F & 3")
I("pushraw", 2); I("rshl", 0, "4k")
I("pushraw", "frames"); I("radd"); I("load_32", 0, "FRAMES[k]：第 k 張圖的開頭")
I("store_abs", VAR_S, "S = 來源位址")
I("pushraw", 0x10); I("pushraw", 16); I("rshl", 0, "0x00100000")
I("store_abs", VAR_A, "A = frame buffer 視窗的開頭")
I("pushraw", 0); I("store_abs", VAR_N, "N = 0")

L("copy")
I("load_abs", VAR_A); I("load_abs", VAR_S); I("load_32", 0, "[A, 圖的第 N 個字]")
I("store_32", 0, "寫進 frame buffer")
I("load_abs", VAR_A); I("pushraw", 4); I("radd"); I("store_abs", VAR_A, "A += 4")
I("load_abs", VAR_S); I("pushraw", 4); I("radd"); I("store_abs", VAR_S, "S += 4")
I("load_abs", VAR_N); I("pushraw", 1); I("radd"); I("dup"); I("store_abs", VAR_N, "N += 1，留一份比較")
I("pushraw", 2400); I("req", 0, "N == 2400 ?")
I("brnil", "copy", "還沒複製完就繼續")

I("pushraw", 1); I("store_abs", 0xFF48, "請求交換")
L("wait")
I("load_abs", 0xFF48); I("pushraw", 1); I("rand", 0, "記號")
I("pushraw", 0); I("req", 0, "記號 == 0 ? (vblank 已經對調)")
I("brnil", "wait", "還沒到 vblank 就繼續等")

I("load_abs", VAR_F); I("pushraw", 1); I("radd"); I("dup"); I("store_abs", VAR_F, "F += 1，留一份比較")
I("pushraw", NFRAMES); I("req", 0, f"F == {NFRAMES} ?")
I("brnil", "frame", "還沒畫完就畫下一張")
I("halt", 0, "畫完了")

L("frames")
for k in range(NANIM):
    Wd(f"img{k}", f"第 {k} 張圖的開頭")
for k in range(NANIM):
    L(f"img{k}")
    for j, v in enumerate(pack(draw(k))):
        Wd(v, f"第 {k} 張圖，第 {j // 20} 列第 {j % 20} 個字" if j % 20 == 0 else "")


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
            if isinstance(value, str):
                value = labels[value]
            line = f"{value:08x}  // {addr:08x}  .word {value:#010x}"
            out.append((line + f"    ; {note}" if note else line).rstrip())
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
    assert addr <= 0xFF00, f"program too big: {addr:#x}"
    assert addr <= VAR_F, "program overlaps the variables"
    return labels, out, addr


labels, body, end = assemble()
header = [
    "// cat: 自己設計的像素貓拖著 6 色彩虹，背景是深藍色和星星。4 張動畫（彩虹波動、貓上下晃、星星往左移），",
    f"// 循環播放 {NFRAMES} 張後 halt。圖由一次性的 Python 腳本畫好，放在 .hex 的資料區；程式每張畫面把第 (F & 3) 張",
    "// 複製進 frame buffer，再請求交換、讀 0xFF48 的記號等 vblank（interfaces.md 的 P6，不用中斷）。",
    "// 像素順序：一個字最左邊的像素在最高 4 bit（和模擬器目前存圖的順序一樣）。調色盤用模擬器暫定的 16 色。",
    "// 變數放在 0xFE00（F）、0xFE04（S 來源）、0xFE08（A 目的）、0xFE0C（N）。一張畫面約 2400 x 20 = 48,000 條指令。",
    "// 每行：機器碼  // 位址  指令  說明",
]
with open(sys.argv[1], "w") as f:
    f.write("\n".join(header + body) + "\n")
print({k: hex(v) for k, v in labels.items() if not k.startswith("img") or k == "img0"}, "end", hex(end))
