"""Cuts the games' names out of fonts, as outlines the games can fill.

    uv run --with fonttools --with uharfbuzz --with 'shapely>=2.1' \\
        python tools/title_lettering.py FOLDER [GAME ...]

FOLDER keeps the fonts: any that is not there yet is fetched into it. Name games to cut only
those. NAMES lists the games, and where each font comes from. They are all from Google Fonts,
under the SIL Open Font License, but for Luckiest Guy, which is under the Apache License 2.0.

It writes src/<game>_view/title.txt, which src/shared/title.rs reads. Each line is one outline:
the number of its word, the number of its layer from the back, then x and y in turn. A capital is
about 100 high, y runs down, and the baseline is at 0. A letter with a hole is cut in two through
the middle of the hole, so no outline has one.

To add a game, add it to NAMES, run this for it, and give it a title.rs like the others'.
"""

import sys
from dataclasses import dataclass, field
from itertools import pairwise
from pathlib import Path
from urllib.parse import unquote
from urllib.request import urlopen

import uharfbuzz as hb
from fontTools.pens.basePen import BasePen
from fontTools.ttLib import TTFont
from shapely import Polygon, box, make_valid, union_all
from shapely.affinity import affine_transform, translate

SOURCE = "https://raw.githubusercontent.com/google/fonts/main/"
SRC = Path(__file__).parent.parent / "src"
CURVE_STEPS = 12

# All of these are in hundredths of a capital's height.
ROUGH = 0.22  # How far a simplified outline may stray.
SHADOW_ROUGH = 0.4  # The same for shadows, where less shows.
SPECK = 6.0  # A hole with no more area than this is filled.
LAP = 1.82  # How far the halves of a cut letter overlap, so no line shows between them.
SHADOW = 5.5  # How far a shadow falls, to the right and down.


def with_shadow(letters, name):
    """A hard shadow, joined to the letters that cast it, and the letters."""
    return [[swept(area.buffer(name.rim), SHADOW) for area in letters], letters]


def bare(letters, name):
    return [letters]


def trail(letters, name):
    """What a snail leaves: a dark edge, a thick wet line, and the light along the top of it."""
    line = union_all(letters)
    wet = line.buffer(3.2)
    light = translate(line.buffer(-1.6), -1.2, 1.6)
    return [[swept(wet.buffer(2.6), 3.4)], [wet.simplify(ROUGH)], [light.simplify(ROUGH)]]


@dataclass
class Name:
    font: str  # Its address, after SOURCE.
    words: list[str]
    layers: callable = with_shadow  # Makes layers of a word's letters, from the back.
    bolder: float = 0  # Added all round each letter.
    rim: float = 0  # How far a shadow shows all round, where the picture behind is busy.
    kern: dict[str, float] = field(default_factory=dict)  # Added between two letters.
    spread: float = 0  # Added between all letters.
    shaped: bool = True  # Whether the font's own kerning and joins are used.


NAMES = {
    "creature_detective": Name(
        "ofl/limelight/Limelight-Regular.ttf", ["CREATURE", "DETECTIVE"], bolder=0.5
    ),
    "fairy_lights": Name("ofl/griffy/Griffy-Regular.ttf", ["Fairy", "Lights"], bolder=1.3),
    "legion_bridge": Name(
        "ofl/caesardressing/CaesarDressing-Regular.ttf",
        ["LEGION", "BRIDGE"],
        bolder=1.6,
        rim=1.6,
        kern={"DG": 5, "GE": 2},
    ),
    "moon_cheese": Name(
        "apache/luckiestguy/LuckiestGuy-Regular.ttf", ["MOON", "CHEESE"], spread=2.5
    ),
    "petrel": Name("ofl/racingsansone/RacingSansOne-Regular.ttf", ["STORM", "PETREL"]),
    "picnic_chess": Name(
        "ofl/spicyrice/SpicyRice-Regular.ttf", ["PICNIC", "CHESS"], spread=1, kern={"SS": 3}
    ),
    "river_hop": Name(
        "ofl/galindo/Galindo-Regular.ttf", ["RIVER", "HOP"], spread=1, kern={"RI": 3, "IV": 5}
    ),
    "robot_orders": Name("ofl/audiowide/Audiowide-Regular.ttf", ["ROBOT", "ORDERS"], bolder=1.2),
    "snail_trail": Name(
        "ofl/playwritefrmoderne/PlaywriteFRModerne%5Bwght%5D.ttf",
        ["Snail", "Trail"],
        layers=trail,
    ),
    "stamp_mystery": Name(
        "ofl/caveatbrush/CaveatBrush-Regular.ttf",
        ["The", "Stamp", "Mystery"],
        layers=bare,
        shaped=False,
    ),
    "tea_tray_derby": Name(
        "ofl/sancreek/Sancreek-Regular.ttf", ["TEA TRAY", "DERBY"], rim=1.2, spread=2
    ),
    "tile_palace": Name(
        "ofl/cinzeldecorative/CinzelDecorative-Bold.ttf", ["TILE", "PALACE"], kern={"TI": 15}
    ),
}


class Loops(BasePen):
    """Collects the closed loops of a letter, with its curves cut into short lines."""

    def __init__(self, glyphs):
        super().__init__(glyphs)
        self.loops = []

    def _moveTo(self, at):
        self.loops.append([at])

    def _lineTo(self, at):
        self.loops[-1].append(at)

    def _qCurveToOne(self, b, c):
        a = self.loops[-1][-1]
        self._bend(lambda s, t: (s * s * p + 2 * s * t * q + t * t * r for p, q, r in zip(a, b, c)))

    def _curveToOne(self, b, c, d):
        a = self.loops[-1][-1]
        self._bend(
            lambda s, t: (
                s**3 * p + 3 * s * s * t * q + 3 * s * t * t * r + t**3 * u
                for p, q, r, u in zip(a, b, c, d)
            )
        )

    def _bend(self, curve):
        steps = [k / CURVE_STEPS for k in range(1, CURVE_STEPS + 1)]
        self.loops[-1] += [tuple(curve(1 - t, t)) for t in steps]


def letter(glyphs, name):
    """A letter as one area. Loops that run against the largest are holes."""
    pen = Loops(glyphs)
    glyphs[name].draw(pen)
    rings = [Polygon(loop) for loop in pen.loops if len(loop) > 2]
    if not rings:
        return Polygon()
    turn = max(rings, key=lambda ring: ring.area).exterior.is_ccw
    solid = union_all([make_valid(r) for r in rings if r.exterior.is_ccw == turn])
    holes = [make_valid(r) for r in rings if r.exterior.is_ccw != turn]
    return solid.difference(union_all(holes)) if holes else solid


def set_line(path, font, name, word):
    """The letters of a word, each where the font says it goes."""
    shaper = hb.Font(hb.Face(path.read_bytes()))
    run = hb.Buffer()
    run.add_str(word)
    run.guess_segment_properties()
    hb.shape(shaper, run, {} if name.shaped else {"kern": False, "calt": False, "liga": False})

    glyphs = font.getGlyphSet()
    tall = font["OS/2"].sCapHeight or letter(glyphs, font.getBestCmap()[ord("H")]).bounds[3]
    scale = 100 / tall
    across, letters = 0, []
    for k, (glyph, place) in enumerate(zip(run.glyph_infos, run.glyph_positions)):
        area = letter(glyphs, font.getGlyphName(glyph.codepoint))
        if name.bolder:
            area = area.buffer(name.bolder / scale)
        area = area.simplify(ROUGH / scale)
        x = across + place.x_offset * scale
        letters.append(affine_transform(area, [scale, 0, 0, scale, x, place.y_offset * scale]))
        across += place.x_advance * scale + name.spread + name.kern.get(word[k : k + 2], 0)
    return letters


def swept(area, far):
    """All that an area passes over on its way down and to the right."""
    bands = []
    for piece in parts(area):
        for ring in [piece.exterior, *piece.interiors]:
            edges = list(ring.coords)
            bands += [
                Polygon([a, b, (b[0] + far, b[1] - far), (a[0] + far, a[1] - far)])
                for a, b in pairwise(edges)
            ]
    whole = [band for band in bands if band.is_valid and band.area > 0]
    return union_all([area, translate(area, far, -far), *whole]).simplify(SHADOW_ROUGH)


def parts(area):
    """An area's separate polygons, without the specks that cutting leaves."""
    pieces = getattr(area, "geoms", [area])
    return [piece for piece in pieces if piece.geom_type == "Polygon" and piece.area > 0.05]


def without_holes(area):
    for piece in parts(area):
        holes = [hole for hole in piece.interiors if Polygon(hole).area > SPECK]
        if not holes:
            yield Polygon(piece.exterior)
            continue
        x = holes[0].centroid.x
        start, _, end, _ = holes[0].bounds
        lap = min(LAP, 0.9 * (x - start), 0.9 * (end - x))  # Both halves must open the hole.
        left, low, right, high = piece.bounds
        yield from without_holes(piece.intersection(box(left - 1, low - 1, x + lap, high + 1)))
        yield from without_holes(piece.intersection(box(x - lap, low - 1, right + 1, high + 1)))


def written(piece):
    """A polygon's corners as text, without those that rounding has brought together."""
    corners = [f"{x:.1f} {-y:.1f}" for x, y in piece.exterior.coords]
    return [corner for corner, after in pairwise(corners) if corner != after]


def fetched(folder, address):
    path = folder / unquote(Path(address).name)
    if not path.exists():
        folder.mkdir(parents=True, exist_ok=True)
        with urlopen(SOURCE + address) as answer:
            path.write_bytes(answer.read())
    return path


def cut(folder, game):
    name = NAMES[game]
    path = fetched(folder, name.font)
    font = TTFont(path)
    lines, corners = [], 0
    for number, word in enumerate(name.words):
        for layer, areas in enumerate(name.layers(set_line(path, font, name, word), name)):
            for piece in (p for area in areas for p in without_holes(area)):
                points = written(piece)
                corners += len(points)
                lines.append(" ".join([str(number), str(layer), *points]))
    (SRC / f"{game}_view/title.txt").write_text("\n".join(lines) + "\n")
    print(f"{game}: {len(lines)} outlines, {corners} corners")


def main():
    if len(sys.argv) < 2:
        sys.exit(__doc__)
    unknown = [game for game in sys.argv[2:] if game not in NAMES]
    if unknown:
        sys.exit(f"no name for {', '.join(unknown)}: choose from {', '.join(NAMES)}")
    for game in sys.argv[2:] or NAMES:
        cut(Path(sys.argv[1]), game)


main()
