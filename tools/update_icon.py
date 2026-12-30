"""Draw the icon that updates the games: an arrow coming down into a tray. Needs Pillow.

    python3 tools/update_icon.py
"""

from pathlib import Path

from PIL import Image, ImageDraw

SIZE = 256
# Drawn large and shrunk, so that the edges are smooth.
LARGE = SIZE * 4

picture = Image.new("RGBA", (LARGE, LARGE))
draw = ImageDraw.Draw(picture)
draw.rounded_rectangle((0, 0, LARGE - 1, LARGE - 1), 200, fill="#232a63")
draw.rounded_rectangle((40, 40, LARGE - 41, LARGE - 41), 164, fill="#2f7f86")

for grow, colour in [(26, "#232a63"), (0, "#ffd34d")]:
    draw.rectangle((432 - grow, 190 - grow, 592 + grow, 470), fill=colour)
    draw.polygon(
        [(272 - grow * 2.2, 440 - grow), (752 + grow * 2.2, 440 - grow), (512, 690 + grow * 1.5)],
        fill=colour,
    )
for grow, colour in [(26, "#232a63"), (0, "#fff6e0")]:
    draw.rounded_rectangle((222 - grow, 740 - grow, 802 + grow, 826 + grow), 30, fill=colour)

out = Path(__file__).resolve().parent.parent / "packaging" / "update.png"
picture.resize((SIZE, SIZE), Image.LANCZOS).save(out)
print(out)
