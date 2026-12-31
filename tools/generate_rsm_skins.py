"""Generate 4 crisp 64x64 Anime/RPG Character Skin PNG textures for Rust Steve Model (RSM).
Each skin matches our Bedrock .geo.json Box-UV layout (Head, Layered Hair, Twin-Tails/Scarf,
Tunic/Skirt/Armor, Cape, Slim Arms, and Boots) with expressive anime eyes & shaded fabrics!
"""
import os
from PIL import Image, ImageDraw

OUT_DIR = os.path.join(
    os.path.dirname(os.path.dirname(os.path.abspath(__file__))),
    "mods",
    "rust_steve_model",
    "assets",
    "rust_steve_model",
    "textures",
    "entity",
)
os.makedirs(OUT_DIR, exist_ok=True)


def fill_box_uv(draw, u, v, dx, dy, dz, base_col, shade_col=None, hi_col=None):
    if shade_col is None:
        shade_col = tuple(max(0, int(c * 0.78)) for c in base_col[:3]) + (base_col[3],)
    if hi_col is None:
        hi_col = tuple(min(255, int(c * 1.15)) for c in base_col[:3]) + (base_col[3],)
    # Up & Down
    draw.rectangle([u + dz, v, u + dz + dx - 1, v + dz - 1], fill=hi_col)
    draw.rectangle([u + dz + dx, v, u + dz + 2 * dx - 1, v + dz - 1], fill=shade_col)
    # West, North (Front), East, South (Back)
    draw.rectangle([u, v + dz, u + dz - 1, v + dz + dy - 1], fill=shade_col)
    draw.rectangle([u + dz, v + dz, u + dz + dx - 1, v + dz + dy - 1], fill=base_col)
    draw.rectangle([u + dz + dx, v + dz, u + 2 * dz + dx - 1, v + dz + dy - 1], fill=shade_col)
    draw.rectangle([u + 2 * dz + dx, v + dz, u + 2 * dz + 2 * dx - 1, v + dz + dy - 1], fill=base_col)


def draw_anime_face(img, eye_col, hair_col, skin_col, blush_col=(246, 174, 174, 255), beard_col=None):
    px = img.load()
    # Front face of 8x8x8 Head at box UV (0,0) -> North face is x in [8..15], y in [8..15]
    # Bangs fringe across y=8..9
    for x in range(8, 16):
        px[x, 8] = hair_col
        if x in (8, 9, 12, 14, 15):
            px[x, 9] = hair_col
    if beard_col is None:
        # Expressive anime eyes (2x2 each with bright white highlight!)
        for ex in (9, 13):
            px[ex, 11] = (45, 32, 38, 255)
            px[ex + 1, 11] = (45, 32, 38, 255)
            px[ex, 12] = eye_col
            px[ex + 1, 12] = (248, 252, 255, 255) if ex == 9 else eye_col
            if ex == 13:
                px[ex, 12] = (248, 252, 255, 255)
            px[ex, 13] = tuple(min(255, int(c * 1.25)) for c in eye_col[:3]) + (255,)
            px[ex + 1, 13] = eye_col
        # Soft blush & gentle smile
        px[8, 13] = blush_col
        px[15, 13] = blush_col
        px[11, 14] = (210, 138, 132, 255)
        px[12, 14] = (210, 138, 132, 255)
    else:
        # Rugged Blacksmith eyes & thick warm beard
        px[9, 11] = (32, 26, 22, 255)
        px[10, 11] = eye_col
        px[13, 11] = eye_col
        px[14, 11] = (32, 26, 22, 255)
        for x in range(9, 15):
            px[x, 10] = beard_col
        for y in range(13, 16):
            for x in range(8, 16):
                px[x, y] = beard_col
        px[11, 13] = skin_col
        px[12, 13] = skin_col


def make_skin(filename, pal):
    img = Image.new("RGBA", (64, 64), (0, 0, 0, 0))
    d = ImageDraw.Draw(img)

    # 1. Head (8x8x8 at UV 0,0)
    fill_box_uv(d, 0, 0, 8, 8, 8, pal["skin"])
    # Cover back, top & sides of head with hair
    d.rectangle([8, 0, 15, 7], fill=pal["hair_hi"])    # top
    d.rectangle([0, 8, 7, 15], fill=pal["hair"])       # right side
    d.rectangle([16, 8, 23, 15], fill=pal["hair"])     # left side
    d.rectangle([24, 8, 31, 15], fill=pal["hair_sh"])  # back
    draw_anime_face(img, pal["eye"], pal["hair"], pal["skin"], beard_col=pal.get("beard"))

    # 2. Hair Accessory / Twin-Tails / Crown Layer (UV 32,0 -> 8x8x8 + 3x10x3 tails at UV 0,32)
    fill_box_uv(d, 32, 0, 8, 8, 8, pal["hair"], pal["hair_sh"], pal["hair_hi"])
    # Clear front face of hair-hat so anime eyes shine through!
    d.rectangle([40, 10, 47, 15], fill=(0, 0, 0, 0))
    # Cute bangs + gold hairpin / ribbon accent on hair-hat
    d.rectangle([40, 8, 47, 9], fill=pal["hair_hi"])
    d.rectangle([41, 9, 42, 10], fill=pal["accent"])
    d.rectangle([45, 9, 46, 10], fill=pal["accent"])

    # 3. Torso / Tunic (8x12x4 at UV 16,16)
    fill_box_uv(d, 16, 16, 8, 12, 4, pal["tunic"], pal["tunic_sh"])
    # Gold belt + neckline collar on front torso (x=20..27, y=20..31)
    d.rectangle([20, 20, 27, 21], fill=pal["trim"])
    d.rectangle([23, 20, 24, 23], fill=pal["accent"])
    d.rectangle([20, 28, 27, 29], fill=pal["accent"])
    d.rectangle([23, 28, 24, 29], fill=(255, 240, 180, 255))

    # 4. Slim Arms (3x12x4 at UV 40,16)
    fill_box_uv(d, 40, 16, 3, 12, 4, pal["sleeve"])
    # Hands at bottom of arms (y=29..31) + cuff trim
    d.rectangle([40, 28, 53, 28], fill=pal["accent"])
    d.rectangle([40, 29, 53, 31], fill=pal["skin"])

    # 5. Legs & Boots (4x12x4 at UV 0,16)
    fill_box_uv(d, 0, 16, 4, 12, 4, pal["legging"])
    d.rectangle([0, 25, 15, 31], fill=pal["boot"])
    d.rectangle([0, 25, 15, 25], fill=pal["accent"])

    # 6. Twin-Tails / Scarf / Flowing Hair Strands (3x10x3 at UV 0,32)
    fill_box_uv(d, 0, 32, 3, 10, 3, pal["hair"], pal["hair_sh"], pal["hair_hi"])
    d.rectangle([0, 35, 11, 36], fill=pal["accent"])  # hair ribbon tie!

    # 7. Pleated Skirt / Coat Tail (10x6x6 at UV 16,36)
    fill_box_uv(d, 16, 36, 10, 6, 6, pal["skirt"], pal["skirt_sh"])
    d.rectangle([16, 47, 47, 47], fill=pal["accent"])  # gold hem trim!

    # 8. Fluttering Adventure Cape / Shawl (10x12x1 at UV 32,48 -> keep within 64x64: UV 38,34!)
    fill_box_uv(d, 38, 34, 10, 12, 1, pal["cape"], pal["cape_sh"])
    d.rectangle([39, 45, 58, 46], fill=pal["accent"])

    path = os.path.join(OUT_DIR, filename)
    img.save(path)
    print(f"Generated 64x64 RSM skin: {path}")


# 1. Aria — Player Anime Swordswoman (Crimson-Gold Dawn Knight + Silver-Blonde Twin-Tails)
make_skin("vaeloria_aria.png", {
    "skin": (252, 224, 206, 255),
    "hair": (244, 214, 152, 255),
    "hair_hi": (255, 236, 186, 255),
    "hair_sh": (208, 168, 108, 255),
    "eye": (64, 168, 240, 255),
    "tunic": (176, 44, 58, 255),
    "tunic_sh": (124, 28, 40, 255),
    "trim": (246, 238, 224, 255),
    "accent": (236, 192, 82, 255),
    "sleeve": (242, 234, 222, 255),
    "legging": (52, 46, 58, 255),
    "boot": (78, 48, 36, 255),
    "skirt": (152, 34, 48, 255),
    "skirt_sh": (106, 22, 34, 255),
    "cape": (198, 52, 64, 255),
    "cape_sh": (132, 30, 42, 255),
})

# 2. Kael — Player Anime Swordsman (Midnight-Indigo & Bronze Coat + Dark Swept Hair)
make_skin("vaeloria_kael.png", {
    "skin": (248, 216, 194, 255),
    "hair": (44, 48, 72, 255),
    "hair_hi": (72, 82, 118, 255),
    "hair_sh": (26, 28, 44, 255),
    "eye": (240, 176, 62, 255),
    "tunic": (46, 68, 104, 255),
    "tunic_sh": (30, 44, 72, 255),
    "trim": (224, 214, 196, 255),
    "accent": (224, 174, 76, 255),
    "sleeve": (56, 78, 116, 255),
    "legging": (42, 40, 46, 255),
    "boot": (68, 46, 32, 255),
    "skirt": (40, 58, 92, 255),
    "skirt_sh": (26, 38, 64, 255),
    "cape": (146, 48, 48, 255),
    "cape_sh": (98, 30, 32, 255),
})

# 3. Lyra — Companion Starlight Cartographer (Silky Sky-White Hair + Aether Cyan Cape & Ribbon)
make_skin("lyra_starlight.png", {
    "skin": (254, 228, 214, 255),
    "hair": (214, 232, 248, 255),
    "hair_hi": (240, 248, 255, 255),
    "hair_sh": (162, 190, 222, 255),
    "eye": (118, 92, 236, 255),
    "tunic": (48, 96, 152, 255),
    "tunic_sh": (32, 66, 112, 255),
    "trim": (244, 240, 232, 255),
    "accent": (244, 206, 98, 255),
    "sleeve": (236, 242, 250, 255),
    "legging": (238, 234, 242, 255),
    "boot": (82, 56, 44, 255),
    "skirt": (42, 84, 138, 255),
    "skirt_sh": (28, 56, 98, 255),
    "cape": (82, 172, 226, 255),
    "cape_sh": (52, 122, 176, 255),
})

# 4. Garrick — Master Blacksmith of Solbrook (Leather Apron, Forge Embers, Rugged Beard)
make_skin("garrick_smith.png", {
    "skin": (232, 186, 156, 255),
    "hair": (96, 76, 62, 255),
    "hair_hi": (128, 104, 86, 255),
    "hair_sh": (64, 48, 38, 255),
    "beard": (84, 64, 52, 255),
    "eye": (236, 148, 54, 255),
    "tunic": (98, 58, 38, 255),
    "tunic_sh": (68, 38, 24, 255),
    "trim": (168, 160, 152, 255),
    "accent": (236, 138, 44, 255),
    "sleeve": (196, 150, 118, 255),
    "legging": (56, 48, 44, 255),
    "boot": (48, 34, 26, 255),
    "skirt": (82, 48, 32, 255),
    "skirt_sh": (56, 32, 20, 255),
    "cape": (72, 58, 52, 255),
    "cape_sh": (48, 38, 34, 255),
})
