"""One-off generator for the jelly parkour demo (not the project assembler).

A green rounded-rectangle jelly (design given by Brian: dark green rounded
eyes and mouth) hops between three platforms and loops. The .hex holds one
background image, two jelly sprites (normal and squashed) with a mask, and a
path table with one entry per animation frame. Each frame the SLM32 program
copies the background into the frame buffer, then draws the sprite at the
path position as (background AND mask) OR sprite, so the background shows
around the rounded corners.

Pixel order: the leftmost pixel of a word is in the highest 4 bits, the
same as the emulator's current image output. Palette: the emulator's
temporary 16-color table.
"""
import sys

W_PIX, H_PIX = 160, 120
SKY, CLOUD, DIRT, DIRT_EDGE, GRASS = 11, 15, 6, 8, 2
JELLY, JELLY_DARK = 10, 2
NPATH = 32          # animation frames in the path; must be a power of two
NFRAMES = 64        # frames to run before halt (the path plays twice)
SPR_W, SPR_H = 4, 24  # sprite size in words (32 px) and rows

OP = {
    "halt": 0x01, "pushraw": 0x11, "dup": 0x14,
    "radd": 0x20, "rand": 0x22, "ror": 0x23, "rshl": 0x26, "req": 0x29,
    "jmp": 0x40, "brnil": 0x42,
    "load_32": 0x52, "store_32": 0x55, "load_abs": 0x56, "store_abs": 0x57,
}
IMM = {"pushraw", "jmp", "brnil", "load_abs", "store_abs"}
# variables, after the program and below the I/O registers
VAR = {name: 0xFE00 + 4 * i for i, name in enumerate(
    ["F", "S", "A", "N", "P", "Q", "M", "R", "C"])}
ENTRY_NAMES = ["type_error", "overflow", "div_zero", "bounds", "heap_full", "invalid",
               "alignment", "bad_frame", "unimpl", "reserved", "reserved", "reserved",
               "reserved", "reserved", "reserved", "vblank"]

# platforms: (x0, x1, top)
PLATFORMS = [(0, 47, 96), (64, 111, 80), (120, 159, 60)]
CLOUDS = [(30, 20, 14, 5), (95, 14, 18, 6), (140, 32, 12, 4), (70, 42, 10, 4)]


# ---------------------------------------------------------------- pictures
def background():
    img = [[SKY] * W_PIX for _ in range(H_PIX)]
    for cx, cy, rx, ry in CLOUDS:
        for y in range(H_PIX):
            for x in range(W_PIX):
                if ((x - cx) / rx) ** 2 + ((y - cy) / ry) ** 2 <= 1.0:
                    img[y][x] = CLOUD
    for x0, x1, top in PLATFORMS:
        for y in range(top, H_PIX):
            for x in range(x0, x1 + 1):
                if y < top + 3:
                    img[y][x] = GRASS
                elif x in (x0, x1) or (y - top) % 8 == 3:
                    img[y][x] = DIRT_EDGE
                else:
                    img[y][x] = DIRT
    return img


def in_round_rect(x, y, x0, y0, x1, y1, r):
    if not (x0 <= x <= x1 and y0 <= y <= y1):
        return False
    cx = min(max(x, x0 + r), x1 - r)
    cy = min(max(y, y0 + r), y1 - r)
    return (x - cx) ** 2 + (y - cy) ** 2 <= r * r


def jelly(squash):
    """32 x 24 sprite; None means transparent."""
    spr = [[None] * 32 for _ in range(SPR_H)]
    if squash:
        box = (0, 9, 31, 23)
    else:
        box = (3, 3, 28, 23)
    x0, y0, x1, y1 = box
    for y in range(SPR_H):
        for x in range(32):
            if in_round_rect(x, y, x0, y0, x1, y1, 5):
                edge = not all(in_round_rect(x + dx, y + dy, x0, y0, x1, y1, 5)
                               for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)))
                spr[y][x] = JELLY_DARK if edge else JELLY
    # face, relative to the body box
    midx = (x0 + x1) // 2
    ey = y0 + (4 if squash else 6)
    eh = 3 if squash else 5
    for ex in (midx - 8, midx + 4):          # two rounded eyes, 4 wide
        for y in range(ey, ey + eh):
            for x in range(ex, ex + 4):
                corner = (y in (ey, ey + eh - 1)) and (x in (ex, ex + 3))
                if not corner:
                    spr[y][x] = JELLY_DARK
    my = ey + eh + (2 if squash else 4)
    for x in range(midx - 3, midx + 3):     # mouth, lower middle
        spr[my][x] = JELLY_DARK
    spr[my - 1][midx - 4] = JELLY_DARK
    spr[my - 1][midx + 3] = JELLY_DARK
    return spr


def pack_image(img):
    words = []
    for y in range(H_PIX):
        for w in range(20):
            v = 0
            for i in range(8):
                v = (v << 4) | img[y][8 * w + i]  # leftmost pixel in the highest 4 bits
            words.append(v)
    return words


def pack_sprite(spr):
    """Per word: mask (1s where the background shows), then data."""
    out = []
    for y in range(SPR_H):
        for w in range(SPR_W):
            mask = data = 0
            for i in range(8):
                p = spr[y][8 * w + i]
                mask = (mask << 4) | (0xF if p is None else 0)
                data = (data << 4) | (0 if p is None else p)
            out += [mask, data]
    return out


# ---------------------------------------------------------------- path
def ground_y(wx):
    """Top row of the sprite box when standing on the platform under word column wx."""
    cx = 8 * wx + 16
    for x0, x1, top in PLATFORMS:
        if x0 <= cx <= x1:
            return top - SPR_H
    raise ValueError(wx)


def path():
    frames = []  # (wx, y, squash)
    def stand(wx, n, squash_first=False):
        for i in range(n):
            frames.append((wx, ground_y(wx), squash_first and i == 0))
    def hop(wa, wb, n, height):
        ya, yb = ground_y(wa), ground_y(wb)
        for i in range(1, n + 1):
            t = i / (n + 1)
            wx = round(wa + (wb - wa) * t)
            y = round(ya + (yb - ya) * t - 4 * height * t * (1 - t))
            frames.append((wx, y, False))
    stand(1, 3, squash_first=True)     # landed on platform 1
    hop(1, 9, 7, 28)                    # to platform 2
    stand(9, 2, squash_first=True)
    hop(9, 15, 7, 30)                   # to platform 3
    stand(15, 2, squash_first=True)
    hop(15, 1, 11, 22)                  # big jump back down to platform 1
    assert len(frames) == NPATH, len(frames)
    for wx, y, _ in frames:
        assert 0 <= wx <= 20 - SPR_W and 0 <= y <= H_PIX - SPR_H, (wx, y)
    return frames


# ---------------------------------------------------------------- program
prog = []
def L(name): prog.append(("label", name))
def I(op, imm=0, note=""): prog.append((op, imm, note))
def Wd(value, note=""): prog.append(("word", value, note))
def inc(var, step, note):
    I("load_abs", VAR[var]); I("pushraw", step); I("radd"); I("store_abs", VAR[var], note)


I("jmp", "start", "reset：跳到程式開頭")
for n, e in enumerate(ENTRY_NAMES, start=1):
    I("halt", 0, f"第 {n} 號進入點（{e}）：出錯就停在這裡")

L("start")
I("pushraw", 0); I("store_abs", 0xFF40, "目前 task = 0")
I("pushraw", 0); I("store_abs", 0xFF44, "顯示中的 task = 0")
I("pushraw", 0); I("store_abs", VAR["F"], "F = 0")

L("frame")
# 1. copy the background
I("pushraw", "bg"); I("store_abs", VAR["S"], "S = 背景的開頭")
I("pushraw", 0x10); I("pushraw", 16); I("rshl", 0, "0x00100000")
I("store_abs", VAR["A"], "A = frame buffer 視窗的開頭")
I("pushraw", 0); I("store_abs", VAR["N"], "N = 0")
L("copy")
I("load_abs", VAR["A"]); I("load_abs", VAR["S"]); I("load_32", 0, "[A, 背景的第 N 個字]")
I("store_32", 0, "寫進 frame buffer")
inc("A", 4, "A += 4")
inc("S", 4, "S += 4")
I("load_abs", VAR["N"]); I("pushraw", 1); I("radd"); I("dup"); I("store_abs", VAR["N"], "N += 1，留一份比較")
I("pushraw", 2400); I("req", 0, "N == 2400 ?")
I("brnil", "copy", "還沒複製完就繼續")

# 2. look up this frame's path entry: (frame buffer address, background address, sprite)
I("load_abs", VAR["F"]); I("pushraw", NPATH - 1); I("rand", 0, "k = F & 31")
I("dup"); I("radd"); I("dup"); I("radd", 0, "4k")
I("dup"); I("dup"); I("radd"); I("radd", 0, "12k：一筆 3 個字")
I("pushraw", "path"); I("radd", 0, "PATH + 12k")
I("dup"); I("load_32"); I("store_abs", VAR["P"], "P = 果凍左上角在 frame buffer 的位址")
I("dup"); I("pushraw", 4); I("radd"); I("load_32"); I("store_abs", VAR["Q"], "Q = 同一格在背景圖的位址")
I("pushraw", 8); I("radd"); I("load_32"); I("store_abs", VAR["M"], "M = 姿勢（遮罩和圖）的開頭")

# 3. draw the sprite: (background AND mask) OR data, row by row
I("pushraw", 0); I("store_abs", VAR["R"], "R = 0")
L("srow")
I("pushraw", 0); I("store_abs", VAR["C"], "C = 0")
L("scol")
I("load_abs", VAR["P"], "[P]")
I("load_abs", VAR["Q"]); I("load_32", 0, "背景")
I("load_abs", VAR["M"]); I("load_32", 0, "遮罩")
I("rand", 0, "背景 AND 遮罩")
I("load_abs", VAR["M"]); I("pushraw", 4); I("radd"); I("load_32", 0, "果凍")
I("ror", 0, "(背景 AND 遮罩) OR 果凍")
I("store_32", 0, "寫進 frame buffer")
inc("P", 4, "P += 4")
inc("Q", 4, "Q += 4")
inc("M", 8, "M += 8（遮罩和圖各一個字）")
I("load_abs", VAR["C"]); I("pushraw", 1); I("radd"); I("dup"); I("store_abs", VAR["C"], "C += 1")
I("pushraw", SPR_W); I("req", 0, f"C == {SPR_W} ?")
I("brnil", "scol", "這一列還沒畫完")
inc("P", 80 - 4 * SPR_W, "P 換到下一列")
inc("Q", 80 - 4 * SPR_W, "Q 換到下一列")
I("load_abs", VAR["R"]); I("pushraw", 1); I("radd"); I("dup"); I("store_abs", VAR["R"], "R += 1")
I("pushraw", SPR_H); I("req", 0, f"R == {SPR_H} ?")
I("brnil", "srow", "還有下一列")

# 4. swap and wait for vblank
I("pushraw", 1); I("store_abs", 0xFF48, "請求交換")
L("wait")
I("load_abs", 0xFF48); I("pushraw", 1); I("rand", 0, "記號")
I("pushraw", 0); I("req", 0, "記號 == 0 ? (vblank 已經對調)")
I("brnil", "wait", "還沒到 vblank 就繼續等")

I("load_abs", VAR["F"]); I("pushraw", 1); I("radd"); I("dup"); I("store_abs", VAR["F"], "F += 1，留一份比較")
I("pushraw", NFRAMES); I("req", 0, f"F == {NFRAMES} ?")
I("brnil", "frame", "還沒畫完就畫下一張")
I("halt", 0, "畫完了")

# ---- data ----
frames = path()
L("path")
for k, (wx, y, squash) in enumerate(frames):
    off = 4 * (y * 20 + wx)
    Wd(0x0010_0000 + off, f"第 {k} 張：第 {y} 列第 {wx} 個字" + ("，壓扁" if squash else ""))
    Wd(("bg", off), "背景的同一格")
    Wd("squash" if squash else "normal", "姿勢")
L("normal")
for i, v in enumerate(pack_sprite(jelly(False))):
    Wd(v, "一般姿勢：每格先遮罩再圖" if i == 0 else "")
L("squash")
for i, v in enumerate(pack_sprite(jelly(True))):
    Wd(v, "壓扁姿勢：每格先遮罩再圖" if i == 0 else "")
L("bg")
for i, v in enumerate(pack_image(background())):
    Wd(v, "背景：天空、雲、三個平台" if i == 0 else "")


def assemble():
    labels, addr = {}, 0
    for item in prog:
        if item[0] == "label":
            labels[item[1]] = addr
        else:
            addr += 4
    def resolve(v):
        if isinstance(v, str):
            return labels[v]
        if isinstance(v, tuple):
            return labels[v[0]] + v[1]
        return v
    out, addr = [], 0
    for item in prog:
        if item[0] == "label":
            out.append(f"// {item[1]}:")
            continue
        if item[0] == "word":
            _, value, note = item
            value = resolve(value)
            line = f"{value:08x}  // {addr:08x}  .word {value:#010x}"
            out.append((line + f"    ; {note}" if note else line).rstrip())
        else:
            op, imm, note = item
            text_imm = imm if isinstance(imm, str) else f"{imm:#06x}"
            imm = resolve(imm)
            assert 0 <= imm <= 0xFFFF, (op, imm)
            word = (OP[op] << 24) | (imm if op in IMM else 0)
            text = f"{op} {text_imm}" if op in IMM else op
            line = f"{word:08x}  // {addr:08x}  {text:<20}"
            out.append((line + f" ; {note}" if note else line).rstrip())
        addr += 4
    assert addr <= 0xFF00 and addr <= min(VAR.values()), f"program too big: {addr:#x}"
    return labels, out, addr


labels, body, end = assemble()
header = [
    "// parkour: 綠色圓角矩形的果凍（深綠色的圓角眼睛和嘴巴，造型由 Brian 指定）在三個平台之間跳躍，",
    f"// 路徑 {NPATH} 張循環播放，共 {NFRAMES} 張後 halt。每張畫面：把背景複製進 frame buffer，再照路徑表把果凍畫上去，",
    "// 每個字算 (背景 AND 遮罩) OR 果凍，所以圓角外面露出背景。最後請求交換、讀 0xFF48 的記號等 vblank（P6，不用中斷）。",
    "// 背景、兩個姿勢和路徑表由一次性的 Python 腳本產生，放在 .hex 的資料區。",
    "// 像素順序：一個字最左邊的像素在最高 4 bit（和模擬器目前存圖的順序一樣）。調色盤用模擬器暫定的 16 色。",
    "// 變數放在 0xFE00 – 0xFE20。一張畫面約 2400 x 20 + 96 x 35 = 51,000 條指令。",
    "// 每行：機器碼  // 位址  指令  說明",
]
with open(sys.argv[1], "w") as f:
    f.write("\n".join(header + body) + "\n")
print({k: hex(v) for k, v in labels.items()}, "end", hex(end))
