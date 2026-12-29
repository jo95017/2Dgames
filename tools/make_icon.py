"""Make a game's desktop icon from the picture the game draws of itself.

    python3 tools/make_icon.py clean-plate      # needs Pillow, and a release build
"""

import subprocess
import sys
import tempfile
from pathlib import Path

from PIL import Image, ImageDraw

ROOT = Path(__file__).resolve().parent.parent
SIZE = 256

game = sys.argv[1]
with tempfile.TemporaryDirectory() as folder:
    shot = Path(folder) / "icon.png"
    subprocess.run([ROOT / "target/release" / game, "--mute", "--render-scale", "1.5",
                    "--screen", "icon", "--capture", shot, "--at", "1"], check=True)
    picture = Image.open(shot).convert("RGB")

side = picture.height
left = (picture.width - side) // 2
square = picture.crop((left, 0, left + side, side)).resize((SIZE, SIZE), Image.LANCZOS)

# Rounded corners, drawn large and shrunk so that they are smooth.
mask = Image.new("L", (SIZE * 4, SIZE * 4))
ImageDraw.Draw(mask).rounded_rectangle((0, 0, SIZE * 4 - 1, SIZE * 4 - 1), 200, fill=255)
square.putalpha(mask.resize((SIZE, SIZE), Image.LANCZOS))

out = ROOT / "packaging" / game / f"{game}.png"
out.parent.mkdir(parents=True, exist_ok=True)
square.save(out)
print(out)
