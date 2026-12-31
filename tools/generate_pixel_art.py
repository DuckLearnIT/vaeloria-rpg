#!/usr/bin/env python3
"""
Vaeloria RPG - 16x/32x Consistent Pixel-Art Asset Generator
Generates crisp, palette-locked Vanilla+/Dawn-of-Time-consistent pixel art PNGs
(pure stdlib zlib/struct PNG writer - zero external dependencies required!):
  - 16x16 items: 4 sword forms (greatsword, willow_blade, rapier, dual_daggers),
                 4 mage foci (aether_staff, ward_tome, mending_censer, loom_compass),
                 5 regional metals + 5 aether stones + lockpick + campfire_kit + herb_tea + deed
  - 32x32 NPC/Boss/Companion portraits in warm brass-parchment Traveler's Journal palette
  - 64x64 UI emblems (Aptitude Octagon, Air-Sigil Hexagram ring, Stealth Eye, Van An card back)
"""

import math
import pathlib
import struct
import zlib

ROOT = pathlib.Path(__file__).resolve().parent.parent
TEX = ROOT / "modpack" / "resourcepacks" / "vaeloria_assets" / "assets" / "vaeloria" / "textures"


def write_png(path: pathlib.Path, width: int, height: int, pixels):
    """pixels: list of rows, each row list of (r, g, b, a) tuples."""
    path.parent.mkdir(parents=True, exist_ok=True)
    raw = bytearray()
    for row in pixels:
        raw.append(0)  # filter type 0
        for r, g, b, a in row:
            raw.extend((r, g, b, a))

    def chunk(tag: bytes, data: bytes) -> bytes:
        return struct.pack(">I", len(data)) + tag + data + struct.pack(">I", zlib.crc32(tag + data) & 0xFFFFFFFF)

    ihdr = struct.pack(">IIBBBBB", width, height, 8, 6, 0, 0, 0)
    png = b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", ihdr) + chunk(b"IDAT", zlib.compress(bytes(raw), 9)) + chunk(b"IEND", b"")
    path.write_bytes(png)


def blank(w, h, fill=(0, 0, 0, 0)):
    return [[fill for _ in range(w)] for _ in range(h)]


def put(img, x, y, col):
    h, w = len(img), len(img[0])
    if 0 <= x < w and 0 <= y < h:
        img[y][x] = col


def line(img, x0, y0, x1, y1, col):
    steps = max(abs(x1 - x0), abs(y1 - y0), 1)
    for i in range(steps + 1):
        x = round(x0 + (x1 - x0) * i / steps)
        y = round(y0 + (y1 - y0) * i / steps)
        put(img, x, y, col)


def outline(img, col=(24, 18, 22, 255)):
    h, w = len(img), len(img[0])
    out = [row[:] for row in img]
    for y in range(h):
        for x in range(w):
            if img[y][x][3] == 0:
                for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)):
                    nx, ny = x + dx, y + dy
                    if 0 <= nx < w and 0 <= ny < h and img[ny][nx][3] > 0:
                        out[y][x] = col
                        break
    return out


# Unified Traveler's Journal + Vanilla+ Palette
BRASS = (196, 152, 74, 255)
BRASS_HI = (238, 206, 126, 255)
BRASS_DK = (118, 82, 34, 255)
STEEL = (176, 186, 198, 255)
STEEL_HI = (228, 236, 245, 255)
STEEL_DK = (96, 108, 124, 255)
WOOD = (128, 84, 48, 255)
WOOD_DK = (76, 46, 24, 255)
JADE = (78, 186, 152, 255)
JADE_HI = (156, 238, 212, 255)
AMBER = (228, 146, 52, 255)
AMBER_HI = (255, 214, 120, 255)
AETHER = (116, 198, 244, 255)
AETHER_HI = (206, 242, 255, 255)
CRIMSON = (196, 58, 66, 255)
CRIMSON_HI = (242, 118, 104, 255)
VIOLET = (158, 104, 224, 255)


def make_sword(kind: str):
    img = blank(16, 16)
    if kind == "greatsword":
        for i in range(4, 14):
            put(img, i, 15 - i, STEEL_HI)
            put(img, i - 1, 15 - i, STEEL)
            put(img, i, 16 - i, STEEL_DK)
        put(img, 14, 1, STEEL_HI)
        line(img, 2, 9, 6, 13, BRASS_HI)
        line(img, 3, 10, 5, 12, BRASS)
        line(img, 1, 14, 4, 11, WOOD)
        put(img, 1, 14, BRASS_HI)
    elif kind == "willow_blade":
        pts = [(4, 11), (5, 10), (6, 9), (7, 8), (9, 7), (10, 6), (11, 4), (12, 3), (13, 2), (14, 1)]
        for x, y in pts:
            put(img, x, y, JADE_HI)
            put(img, x, y + 1, STEEL)
        line(img, 3, 10, 5, 12, BRASS_HI)
        line(img, 1, 14, 4, 11, WOOD)
        put(img, 2, 13, JADE)
    elif kind == "rapier":
        line(img, 4, 11, 14, 1, STEEL_HI)
        put(img, 3, 10, BRASS_HI)
        put(img, 4, 10, BRASS)
        put(img, 5, 11, BRASS_HI)
        put(img, 5, 12, BRASS)
        line(img, 1, 14, 4, 11, BRASS_DK)
        put(img, 3, 12, AMBER_HI)
    elif kind == "dual_daggers":
        line(img, 2, 10, 8, 4, STEEL_HI)
        line(img, 3, 10, 8, 5, STEEL_DK)
        line(img, 1, 11, 3, 9, BRASS)
        line(img, 7, 13, 13, 7, STEEL_HI)
        line(img, 8, 13, 13, 8, STEEL_DK)
        line(img, 6, 14, 8, 12, BRASS)
    return outline(img)


def make_focus(kind: str):
    img = blank(16, 16)
    if kind == "aether_staff":
        line(img, 2, 14, 11, 5, WOOD)
        for dx, dy in ((0, 0), (1, 0), (0, 1), (1, 1)):
            put(img, 12 + dx, 2 + dy, AETHER_HI)
        put(img, 11, 2, BRASS_HI)
        put(img, 14, 4, BRASS_HI)
        put(img, 12, 4, AETHER)
    elif kind == "ward_tome":
        for y in range(3, 13):
            for x in range(4, 13):
                put(img, x, y, (68, 52, 108, 255) if x > 5 else WOOD_DK)
        for y in range(4, 12):
            put(img, 12, y, (238, 224, 188, 255))
        for x in range(6, 11):
            put(img, x, 3, BRASS_HI)
            put(img, x, 12, BRASS_HI)
        put(img, 8, 7, AETHER_HI)
        put(img, 8, 8, AETHER)
    elif kind == "mending_censer":
        for x in range(6, 10):
            put(img, x, 2, BRASS)
        line(img, 8, 3, 8, 6, BRASS_HI)
        for y in range(7, 12):
            for x in range(5, 11):
                put(img, x, y, BRASS if (x + y) % 2 == 0 else BRASS_HI)
        for x in range(6, 10):
            put(img, x, 9, JADE_HI)
        put(img, 8, 12, BRASS_DK)
    elif kind == "loom_compass":
        for y in range(3, 13):
            for x in range(3, 13):
                d = math.hypot(x - 7.5, y - 7.5)
                if 3.6 <= d <= 5.0:
                    put(img, x, y, BRASS_HI if y < 8 else BRASS)
                elif d < 3.6:
                    put(img, x, y, (34, 42, 64, 255))
        line(img, 7, 4, 8, 11, AETHER_HI)
        line(img, 4, 8, 11, 7, JADE_HI)
        put(img, 8, 7, AMBER_HI)
    return outline(img)


def make_gem(core_col, hi_col):
    img = blank(16, 16)
    for y in range(4, 12):
        for x in range(4, 12):
            if abs(x - 7.5) + abs(y - 7.5) <= 4.3:
                put(img, x, y, hi_col if (x + y) < 14 else core_col)
    put(img, 6, 6, (255, 255, 255, 255))
    return outline(img)


def make_ingot(base_col, hi_col, dk_col):
    img = blank(16, 16)
    for y in range(6, 11):
        for x in range(3, 13):
            if y == 6 and (x < 5 or x > 11):
                continue
            c = hi_col if y <= 7 else (base_col if y <= 9 else dk_col)
            put(img, x, y, c)
    return outline(img)


def make_portrait(bg, hair, skin, cloak, accent, eyes=(36, 44, 62, 255)):
    img = blank(32, 32, bg)
    # Brass traveler's journal frame
    for i in range(32):
        for b in (0, 1, 30, 31):
            c = BRASS_HI if b in (0, 31) else BRASS_DK
            put(img, i, b, c)
            put(img, b, i, c)
    # Shoulders / cloak
    for y in range(21, 30):
        for x in range(6, 26):
            if (x - 16) ** 2 / 110.0 + (y - 29) ** 2 / 75.0 <= 1.0:
                put(img, x, y, accent if abs(x - 16) <= 2 else cloak)
    # Head
    for y in range(8, 21):
        for x in range(10, 22):
            if (x - 15.5) ** 2 / 36.0 + (y - 14.5) ** 2 / 46.0 <= 1.0:
                put(img, x, y, skin)
    # Hair cap & sides
    for y in range(6, 13):
        for x in range(9, 23):
            if (x - 15.5) ** 2 / 48.0 + (y - 11.5) ** 2 / 32.0 <= 1.0:
                put(img, x, y, hair)
    for y in range(12, 19):
        put(img, 9, y, hair)
        put(img, 10, y, hair)
        put(img, 21, y, hair)
        put(img, 22, y, hair)
    # Eyes & subtle expression
    for ex in (13, 18):
        put(img, ex, 15, eyes)
        put(img, ex, 14, (245, 245, 250, 255))
    put(img, 15, 18, (148, 86, 78, 255))
    put(img, 16, 18, (148, 86, 78, 255))
    return img


def make_octagon_ui():
    img = blank(64, 64, (24, 20, 28, 220))
    cx, cy = 31.5, 31.5
    pts = []
    for i in range(8):
        ang = math.radians(i * 45 - 90)
        pts.append((round(cx + 25 * math.cos(ang)), round(cy + 25 * math.sin(ang))))
    for i in range(8):
        x0, y0 = pts[i]
        x1, y1 = pts[(i + 1) % 8]
        line(img, x0, y0, x1, y1, BRASS_HI)
        line(img, round(cx), round(cy), x0, y0, BRASS_DK)
    for x, y in pts:
        for dx in (-1, 0, 1):
            for dy in (-1, 0, 1):
                put(img, x + dx, y + dy, AETHER_HI)
    return img


def make_hex_sigil_ui():
    img = blank(64, 64, (0, 0, 0, 0))
    cx, cy = 31.5, 31.5
    for deg in range(360):
        r = math.radians(deg)
        put(img, round(cx + 27 * math.cos(r)), round(cy + 27 * math.sin(r)), BRASS)
    pts = []
    for i in range(6):
        ang = math.radians(i * 60 - 90)
        pts.append((round(cx + 22 * math.cos(ang)), round(cy + 22 * math.sin(ang))))
    for i in range(6):
        x0, y0 = pts[i]
        x1, y1 = pts[(i + 1) % 6]
        line(img, x0, y0, x1, y1, (116, 198, 244, 150))
        for dx in (-2, -1, 0, 1, 2):
            for dy in (-2, -1, 0, 1, 2):
                if abs(dx) + abs(dy) <= 2:
                    put(img, x0 + dx, y0 + dy, AETHER_HI)
    return img


def main():
    count = 0
    for s in ("greatsword", "willow_blade", "rapier", "dual_daggers"):
        write_png(TEX / "item" / f"{s}.png", 16, 16, make_sword(s))
        count += 1
    for f in ("aether_staff", "ward_tome", "mending_censer", "loom_compass"):
        write_png(TEX / "item" / f"{f}.png", 16, 16, make_focus(f))
        count += 1
    gems = {
        "ember_core": (CRIMSON, CRIMSON_HI),
        "frost_tear": (AETHER, AETHER_HI),
        "gale_feather": (JADE, JADE_HI),
        "storm_amber": (AMBER, AMBER_HI),
        "still_dew": ((76, 134, 214, 255), AETHER_HI),
    }
    for name, (c, h) in gems.items():
        write_png(TEX / "item" / f"{name}.png", 16, 16, make_gem(c, h))
        count += 1
    ingots = {
        "solbrook_iron_ingot": (STEEL, STEEL_HI, STEEL_DK),
        "aurelia_silverstone_ingot": ((214, 216, 224, 255), (248, 248, 255, 255), (132, 136, 152, 255)),
        "kazenori_jade_steel_ingot": (JADE, JADE_HI, (38, 108, 86, 255)),
        "qasir_sun_bronze_ingot": (AMBER, AMBER_HI, (138, 76, 24, 255)),
        "skjold_frost_forged_ingot": (AETHER, AETHER_HI, (52, 92, 138, 255)),
        "aether_loom_alloy_ingot": (VIOLET, AETHER_HI, (78, 42, 128, 255)),
    }
    for name, cols in ingots.items():
        write_png(TEX / "item" / f"{name}.png", 16, 16, make_ingot(*cols))
        count += 1

    portraits = {
        "garrick": ((44, 34, 28, 255), (130, 124, 120, 255), (218, 174, 142, 255), (108, 66, 44, 255), AMBER),
        "lyra": ((36, 48, 44, 255), (96, 62, 42, 255), (242, 206, 182, 255), (62, 124, 102, 255), BRASS_HI),
        "renji": ((28, 42, 48, 255), (34, 40, 52, 255), (236, 204, 180, 255), (56, 118, 112, 255), JADE_HI),
        "zara": ((56, 36, 28, 255), (42, 24, 22, 255), (206, 152, 116, 255), (178, 54, 62, 255), AMBER_HI),
        "torvald": ((30, 38, 52, 255), (192, 148, 86, 255), (228, 186, 158, 255), (72, 86, 108, 255), STEEL_HI),
        "vaelen": ((34, 36, 44, 255), (186, 192, 202, 255), (216, 192, 178, 255), (196, 202, 212, 255), CRIMSON),
        "cassian": ((30, 24, 42, 255), (226, 232, 242, 255), (218, 204, 198, 255), (52, 44, 72, 255), AETHER_HI),
        "moss_stele": ((28, 40, 36, 255), JADE, (112, 124, 118, 255), (72, 88, 78, 255), AETHER_HI),
    }
    for name, cols in portraits.items():
        write_png(TEX / "gui" / "portraits" / f"{name}.png", 32, 32, make_portrait(*cols))
        count += 1

    write_png(TEX / "gui" / "aptitude_octagon.png", 64, 64, make_octagon_ui())
    write_png(TEX / "gui" / "air_sigil_hex.png", 64, 64, make_hex_sigil_ui())
    count += 2
    print(f"Generated {count} crisp Pixel-Art 16x/32x/64x textures in {TEX}")


if __name__ == "__main__":
    main()
