"""Cuts the name of The Stamp Mystery out of a brush font, as outlines the game can fill.

    uv run --with fonttools --with 'shapely>=2.1' python tools/stamp_mystery_title.py CaveatBrush-Regular.ttf

The font is Caveat Brush, under the SIL Open Font License:
https://github.com/google/fonts/tree/main/ofl/caveatbrush

It writes src/stamp_mystery_view/title.txt. Each line is one outline: the number of its word,
then x and y in turn. A capital is about 100 high, y runs down, and the baseline is at 0. A
letter with a hole is cut in two through the middle of the hole, so no outline has one.
"""

import sys
from pathlib import Path

from fontTools.pens.recordingPen import DecomposingRecordingPen
from fontTools.ttLib import TTFont
from shapely import Polygon, box, make_valid, union_all

WORDS = ["The", "Stamp", "Mystery"]
OUT = Path(__file__).parent.parent / "src/stamp_mystery_view/title.txt"
CURVE_STEPS = 12
ROUGH = 0.22  # How far a simplified outline may stray.
LAP = 12  # In the font's own units.


def contours(glyphs, name):
    """The closed loops of a letter, with its curves cut into short lines."""
    pen = DecomposingRecordingPen(glyphs)
    glyphs[name].draw(pen)
    loops, here = [], None
    for verb, points in pen.value:
        if verb == "moveTo":
            loops.append([points[0]])
        elif verb == "lineTo":
            loops[-1].append(points[0])
        elif verb == "curveTo":
            a, b, c = points
            loops[-1] += [cubic(here, a, b, c, k / CURVE_STEPS) for k in range(1, CURVE_STEPS + 1)]
        elif verb == "qCurveTo":
            start = here
            for i, control in enumerate(points[:-1]):
                last = i == len(points) - 2
                after = points[-1] if last else middle(control, points[i + 1])
                steps = range(1, CURVE_STEPS + 1)
                loops[-1] += [quadratic(start, control, after, k / CURVE_STEPS) for k in steps]
                start = after
        if points:
            here = points[-1]
    return loops


def middle(a, b):
    return ((a[0] + b[0]) / 2, (a[1] + b[1]) / 2)


def quadratic(a, b, c, t):
    s = 1 - t
    return tuple(s * s * p + 2 * s * t * q + t * t * r for p, q, r in zip(a, b, c))


def cubic(a, b, c, d, t):
    s = 1 - t
    return tuple(
        s**3 * p + 3 * s * s * t * q + 3 * s * t * t * r + t**3 * u
        for p, q, r, u in zip(a, b, c, d)
    )


def letter(glyphs, name):
    """A letter as one area. Loops that run against the largest are holes."""
    loops = [loop for loop in contours(glyphs, name) if len(loop) > 2]
    rings = [Polygon(loop) for loop in loops]
    turn = max(rings, key=lambda ring: ring.area).exterior.is_ccw
    solid = union_all([make_valid(r) for r in rings if r.exterior.is_ccw == turn])
    holes = [make_valid(r) for r in rings if r.exterior.is_ccw != turn]
    return solid.difference(union_all(holes)) if holes else solid


def without_holes(area):
    pieces = [area] if area.geom_type == "Polygon" else [p for p in area.geoms if p.area > 0]
    for piece in pieces:
        if not piece.interiors:
            yield piece
            continue
        x = piece.interiors[0].centroid.x
        left, low, right, high = piece.bounds
        # The halves overlap a little, so no line shows between them.
        yield from without_holes(piece.intersection(box(left - 1, low - 1, x + LAP, high + 1)))
        yield from without_holes(piece.intersection(box(x - LAP, low - 1, right + 1, high + 1)))


def main():
    font = TTFont(sys.argv[1])
    glyphs, codes = font.getGlyphSet(), font.getBestCmap()
    scale = 100 / font["OS/2"].sCapHeight
    lines, corners = [], 0
    for number, word in enumerate(WORDS):
        across = 0
        for char in word:
            name = codes[ord(char)]
            area = letter(glyphs, name).simplify(ROUGH / scale)
            for piece in without_holes(area):
                points = list(piece.exterior.coords)[:-1]
                corners += len(points)
                flat = [f"{v:.1f}" for x, y in points for v in ((x + across) * scale, -y * scale)]
                lines.append(" ".join([str(number), *flat]))
            across += glyphs[name].width
    OUT.write_text("\n".join(lines) + "\n")
    print(f"{len(lines)} outlines, {corners} corners")


main()
