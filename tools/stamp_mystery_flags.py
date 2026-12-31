"""Makes src/stamp_mystery/facts/flags.bin from a folder of SVG files, one for each country's code.

    uv run --with pillow --with rasterio --with 'shapely>=2.1' tools/stamp_mystery_flags.py COUNTRY-FLAGS/svg

The folder is that of github.com/hampusborgos/country-flags, whose flags are in the public domain.
Needs rsvg-convert. Each flag is drawn large without soft edges, each patch of one colour becomes
an outline, and the outlines are kept from the back to the front. A hole is not cut: whatever is
seen through it is painted later.

The file, all little-endian, has for each country, in the order of countries.tsv, the flag as it is
shown large and then small. Each is u16 width and u16 height in tenths, u16 layers, and for each
layer three bytes of colour, u16 points and u16 pairs in tenths. The longer side is 1000.
"""

import io
import re
import struct
import subprocess
import sys
from collections import Counter
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path

import numpy
import rasterio.features
import shapely
from PIL import Image
from shapely.geometry import Polygon, box, shape
from shapely.geometry.polygon import orient

FACTS = Path(__file__).resolve().parent.parent / "src/stamp_mystery/facts"
SIDE = 1000
# For the large and the small one: how much is smoothed away, the smallest patch kept, and the
# most points. A flag with more than that is made again with less detail.
DETAIL = [(1.6, 14, 4000), (6.0, 160, 600)]


def pixels(code):
    svg = (Path(sys.argv[1]) / f"{code.lower()}.svg").read_text(encoding="utf-8")
    # Without soft edges every pixel has one of the flag's own colours.
    svg = re.sub(r"<svg\b", '<svg shape-rendering="crispEdges"', svg, count=1)
    made = subprocess.run(
        ["rsvg-convert", "--keep-aspect-ratio", "-w", str(SIDE), "-h", str(SIDE)],
        check=True,
        capture_output=True,
        input=svg.encode(),
    )
    flag = numpy.array(Image.open(io.BytesIO(made.stdout)).convert("RGBA")).astype(int)
    colours = Counter(map(tuple, flag.reshape(-1, 4)[:, :3][flag.reshape(-1, 4)[:, 3] > 127]))
    # Shades that differ by less than can be seen are one.
    palette = []
    for colour, count in colours.most_common(60):
        if count > 12 and all(sum(abs(a - b) for a, b in zip(colour, p)) > 40 for p in palette):
            palette.append(colour)
    apart = numpy.abs(flag[:, :, None, :3] - numpy.array(palette)[None, None]).sum(axis=3)
    index = apart.argmin(axis=2).astype(numpy.uint8)
    index[flag[:, :, 3] <= 127] = 255
    return index, palette


def layers(index, palette, smooth, least, most):
    while True:
        data, count = cut(index, palette, smooth, least)
        if count <= most:
            return data, count
        smooth, least = smooth * 1.12, least * 1.3


def cut(index, palette, smooth, least):
    # A patch that is too small takes the colour of the largest beside it, and leaves no gap.
    # It is done from the smallest up, since only a patch that is large enough can take another.
    size = 4
    while size < least:
        index = rasterio.features.sieve(index, int(size), connectivity=4)
        size *= 1.5
    index = rasterio.features.sieve(index, int(least), connectivity=4)
    height, width = index.shape
    patches = [
        (shape(outline), int(value))
        for outline, value in rasterio.features.shapes(index, connectivity=4)
    ]
    simple = shapely.coverage_simplify([patch for patch, _ in patches], smooth)
    frame = box(0, 0, width, height)
    made = []
    for patch, (_, value) in zip(simple, patches):
        if value == 255:
            continue
        # Each goes a little way under the next, so that no gap shows between them.
        filled = Polygon(patch.exterior).buffer(0.5, join_style="mitre").intersection(frame)
        for part in getattr(filled, "geoms", [filled]):
            if part.geom_type == "Polygon":
                part = orient(part.simplify(0.25))
                made.append((part.area, palette[value], list(part.exterior.coords)[:-1]))
    made.sort(key=lambda layer: -layer[0])
    data = struct.pack("<HHH", width * 10, height * 10, len(made))
    for _, colour, points in made:
        data += struct.pack("<3BH", *colour, len(points))
        data += struct.pack(f"<{2 * len(points)}H", *(round(v * 10) for p in points for v in p))
    return data, sum(len(points) for *_, points in made)


def flag(code):
    index, palette = pixels(code)
    large, small = (layers(index, palette, *detail) for detail in DETAIL)
    return code, large, small


def main():
    lines = (FACTS / "countries.tsv").read_text(encoding="utf-8").splitlines()
    codes = [line.split("\t")[0] for line in lines if not line.startswith("#")]
    with ProcessPoolExecutor(6) as pool:
        flags = list(pool.map(flag, codes, chunksize=4))
    (FACTS / "flags.bin").write_bytes(b"".join(large[0] + small[0] for _, large, small in flags))
    for name, size in [("large", 1), ("small", 2)]:
        counts = sorted(((made[size][1], made[0]) for made in flags), reverse=True)
        print(name, sum(count for count, _ in counts), "points, most:", counts[:14])


if __name__ == "__main__":
    main()
