"""Pack the rendered pictures into the few files the game loads.

    python3 tools/legion_bridge_art/pack.py RENDERS      # needs Pillow and numpy

Everything but the countries goes on one sheet, so that the game can draw it all at once.
pictures.txt says where on the sheet each is: its name, its place and size in pixels, then the
place of its top left corner and its size in the game's units.
"""

import sys
from pathlib import Path

import numpy
from PIL import Image, ImageDraw, ImageEnhance, ImageFilter

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "assets/legion-bridge/pictures"
WIDE, APART = 2048, 2

renders = Path(sys.argv[1])
OUT.mkdir(parents=True, exist_ok=True)


def bleed(picture, times=3):
    """Gives clear pixels the colour of their neighbours, so that soft edges have no dark rim."""
    data = numpy.asarray(picture).astype(float)
    known = (data[..., 3:] > 0).astype(float)
    colour = data[..., :3] * known
    for _ in range(times):
        total, count = numpy.zeros_like(colour), numpy.zeros_like(known)
        for down in (-1, 0, 1):
            for along in (-1, 0, 1):
                total += numpy.roll(colour * known, (down, along), (0, 1))
                count += numpy.roll(known, (down, along), (0, 1))
        fresh = (known == 0) & (count > 0)
        colour = numpy.where(fresh, total / numpy.maximum(count, 1), colour)
        known = numpy.maximum(known, fresh)
    whole = numpy.concatenate([colour, data[..., 3:]], 2)
    return Image.fromarray(whole.round().astype("uint8"), "RGBA")


pieces = []
for path in sorted(renders.glob("*.png")):
    note = path.with_suffix(".txt")
    if not note.exists() or path.stem.startswith(("look", "icon")):
        continue
    left, top, scale = map(float, note.read_text().split())
    picture = Image.open(path)
    if path.stem.startswith("land"):
        # 256 colours, scattered to hide the steps, make a much smaller file.
        rich = ImageEnhance.Color(picture.convert("RGB")).enhance(1.22)
        rich = ImageEnhance.Contrast(rich).enhance(1.1)
        palette = rich.quantize(256, method=Image.Quantize.MEDIANCUT)
        few = rich.quantize(palette=palette, dither=Image.Dither.FLOYDSTEINBERG)
        few.save(OUT / path.name, optimize=True)
        continue
    picture = picture.convert("RGBA")
    if path.stem != "wall":
        faint = picture.getchannel("A").point(lambda a: 255 if a > 4 else 0)
        x0, y0, x1, y1 = faint.getbbox()
        box = (max(x0 - 2, 0), max(y0 - 2, 0),
               min(x1 + 2, picture.width), min(y1 + 2, picture.height))
        left, top = left + box[0] / scale, top + box[1] / scale
        picture = bleed(picture.crop(box))
    pieces.append((path.stem, picture, left, top, scale))

# A soft round shadow, and white for the game's flat shapes.
steps = numpy.linspace(-1, 1, 96)
away = numpy.hypot(*numpy.meshgrid(steps, steps))
soft = numpy.zeros((96, 96, 4), "uint8")
soft[..., 3] = 255 * numpy.clip(1 - away, 0, 1) ** 1.3
pieces.append(("shadow", Image.fromarray(soft, "RGBA"), -32, -32, 1.5))
pieces.append(("white", Image.new("RGBA", (12, 12), "white"), 0, 0, 1.5))

pieces.sort(key=lambda piece: (-piece[1].height, piece[0]))
x = y = row = 0
places = []
for _, picture, *_ in pieces:
    if x + picture.width > WIDE:
        x, y, row = 0, y + row + APART, 0
    places.append((x, y))
    x += picture.width + APART
    row = max(row, picture.height)
tall = y + row
if tall > 4096:
    sys.exit(f"the sheet is {tall} pixels tall, and a Raspberry Pi's limit is 4096")

sheet = Image.new("RGBA", (WIDE, tall))
lines = []
for (name, picture, left, top, scale), at in zip(pieces, places):
    sheet.paste(picture, at)
    lines.append(f"{name} {at[0]} {at[1]} {picture.width} {picture.height} {left:.2f} {top:.2f} "
                 f"{picture.width / scale:.2f} {picture.height / scale:.2f}")
sheet.save(OUT / "sheet.png", optimize=True)
(OUT / "pictures.txt").write_text("\n".join(sorted(lines)) + "\n")
print(f"{len(pieces)} pictures on a sheet of {WIDE}x{tall}")

# The desktop icon: a soldier close to, before Rome.
hero, back = renders / "icon_roman.png", renders / "land1.png"
if hero.exists() and back.exists():
    land = Image.open(back).convert("RGB")
    side = land.height * 3 // 4
    left = land.width // 20
    icon = land.crop((left, 0, left + side, side)).resize((1024, 1024), Image.LANCZOS)
    icon = icon.filter(ImageFilter.GaussianBlur(5)).convert("RGBA")
    hero = Image.open(hero).convert("RGBA")
    hero = hero.crop(hero.getbbox())
    hero = hero.resize((round(hero.width * 1500 / hero.height), 1500), Image.LANCZOS)
    icon.alpha_composite(hero, ((1024 - hero.width) // 2, 40))
    mask = Image.new("L", icon.size)
    ImageDraw.Draw(mask).rounded_rectangle((0, 0, 1023, 1023), 200, fill=255)
    icon.putalpha(mask)
    icon = icon.resize((256, 256), Image.LANCZOS)
    icon.save(ROOT / "packaging/legion-bridge/legion-bridge.png")
    print("and the icon")
