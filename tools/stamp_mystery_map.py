"""Makes src/stamp_mystery/facts/map.bin from Natural Earth's public domain map.

    uv run --with pyshp --with 'shapely>=2.1' --with mapbox-earcut tools/stamp_mystery_map.py GBR.shp DEFAULT.shp

GBR.shp is ne_10m_admin_0_countries_gbr, which draws borders as the United Kingdom sees them.
DEFAULT.shp is ne_10m_admin_0_countries, used only for the outlines of Kosovo and the
Golan Heights. Land that is not one of the game's countries, such as Greenland or Taiwan, is drawn
without a name and never asked for.

The file, all little-endian: u16 charts, then for each its lands and pins, then a land for each
country's own shape. A land is u16 country (65535 for none), u16 points, i16 pairs in tenths of a
unit, u16 rings, u16 ends of rings, u16 triangles, u16 triples.
"""

import math
import struct
import sys
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path

import mapbox_earcut
import numpy
import shapefile
import shapely
from shapely import affinity
from shapely.geometry import MultiPolygon, Point, box, shape
from shapely.ops import polylabel, unary_union

FACTS = Path(__file__).resolve().parent.parent / "src/stamp_mystery/facts"
WIDE, HIGH = 1000.0, 560.0
NOBODY = 65535

# Name, the middle in degrees, and how many degrees of latitude it is high.
# In the same order as NAMES in map.rs.
CHARTS = [
    ("The world", 11, 12, 168),
    ("Europe", 13, 52.5, 37),
    ("The Balkans and nearby", 20, 43.5, 13),
    ("The Middle East", 45, 28, 34),
    ("Central and South Asia", 76, 28, 58),
    ("East and South-East Asia", 118, 21, 66),
    ("North and West Africa", 2, 19, 40),
    ("Central and East Africa", 28, 3, 32),
    ("Southern Africa", 33, -20, 38),
    ("North America", -100, 42, 76),
    ("Central America", -86, 15, 18),
    ("The Caribbean", -68, 17, 18),
    ("South America", -60, -22, 74),
    ("Oceania", 172, -13, 70),
]
# A country whose largest circle is smaller than this is found by its pin.
SMALL = 13.0
REACH = 12.0


def parts(geometry):
    if geometry.is_empty:
        return []
    return [g for g in getattr(geometry, "geoms", [geometry]) if g.geom_type == "Polygon"]


def tidy(geometry, least):
    """Only polygons and holes that can be seen."""
    kept = []
    for part in parts(shapely.make_valid(geometry)):
        if part.area >= least:
            holes = [h for h in part.interiors if shapely.Polygon(h).area >= least]
            kept.append(shapely.Polygon(part.exterior, holes))
    return MultiPolygon(kept)


def land(country, geometry):
    points, ends, triangles = [], [], []
    for part in parts(geometry):
        first, rings, stops = len(points), [], []
        for ring in [part.exterior, *part.interiors]:
            corners = list(ring.coords)[:-1]
            rings += corners
            stops.append(len(rings))
            ends.append(first + len(rings))
        cut = mapbox_earcut.triangulate_float64(
            numpy.array(rings, dtype=numpy.float64), numpy.array(stops, dtype=numpy.uint32)
        )
        triangles += [first + int(i) for i in cut]
        points += rings
    assert len(points) < NOBODY, "too many points"
    tenths = [round(v * 10) for point in points for v in point]
    data = struct.pack("<HH", country, len(points))
    data += struct.pack(f"<{len(tenths)}h", *tenths)
    data += struct.pack(f"<H{len(ends)}H", len(ends), *ends)
    data += struct.pack(f"<H{len(triangles)}H", len(triangles) // 3, *triangles)
    return data


def read(path):
    for item in shapefile.Reader(path).shapeRecords():
        yield item.record.as_dict(), shape(item.shape.__geo_interface__).buffer(0)


def turned(geometry, middle):
    """Moves each part by a whole turn, to be as near to the middle as it can."""
    moved = []
    for part in parts(geometry):
        turns = round((middle - part.representative_point().x) / 360)
        moved.append(affinity.translate(part, turns * 360) if turns else part)
    if all(a is b for a, b in zip(moved, parts(geometry))):
        return geometry
    # Russia and Fiji are cut in two where the day begins. The hair's breadth closes the cut.
    return unary_union([part.buffer(1e-6) for part in moved])


def own_shape(geometry):
    """The main part of a country, without its far-off islands, to fit a square of WIDE."""
    largest = max(parts(geometry), key=lambda part: part.area)
    pieces = parts(turned(geometry, largest.centroid.x))
    pieces.sort(key=lambda part: -part.area)
    kept, rest = [pieces[0]], pieces[1:]
    grown = True
    while grown:
        west, south, east, north = unary_union(kept).bounds
        near = 0.9 * math.hypot(east - west, north - south)
        group = unary_union(kept)
        new = [p for p in rest if p.distance(group) <= near and p.area > kept[0].area / 3000]
        rest = [p for p in rest if p not in new]
        kept += new
        grown = bool(new)
    whole = unary_union(kept)
    west, south, east, north = whole.bounds
    narrow = math.cos(math.radians((south + north) / 2))
    scale = WIDE / max((east - west) * narrow, north - south)
    whole = affinity.affine_transform(
        whole, [scale * narrow, 0, 0, -scale, -scale * narrow * (west + east) / 2, scale * (south + north) / 2]
    )
    # Atolls are too thin to see without a little more land.
    if whole.area < 15_000:
        whole = whole.buffer(6)
    return tidy(whole.simplify(3.0), 40.0)


def chart(number, codes, lands):
    """The bytes of one chart, how many points it has, and who is easy to point at."""
    _, lon, lat, high = CHARTS[number]
    down = HIGH / high
    across = down * (math.cos(math.radians(lat)) if number else 0.80)
    frame = box(0, 0, WIDE, HIGH)
    names, placed = [], []
    for key, geometry in lands.items():
        moved = affinity.affine_transform(
            turned(geometry, lon), [across, 0, 0, -down, WIDE / 2 - across * lon, HIGH / 2 + down * lat]
        )
        if moved.intersects(frame):
            names.append(key)
            placed.append(moved)
    seen = [moved.intersection(frame.buffer(4, join_style="mitre")) for moved in placed]
    simple = shapely.coverage_simplify(seen, 1.7)

    data, count, points, pins, circles = b"", 0, 0, {}, {}
    for key, whole, drawn in zip(names, placed, simple):
        drawn = tidy(drawn, 2.5)
        if not drawn.is_empty:
            data += land(codes.index(key) if key in codes else NOBODY, drawn)
            count += 1
            points += shapely.get_num_coordinates(drawn)
        if key in codes:
            # A country can be asked for where most of it is, or where it fills much of the chart.
            main_part = max(parts(whole), key=lambda part: part.area)
            here = main_part.intersection(frame).area
            if here > 0.6 * main_part.area or here > 0.1 * frame.area:
                pins[key] = main_part
    for key, part in pins.items():
        middle = polylabel(part, tolerance=max(0.02, math.sqrt(part.area) / 50))
        circles[key] = (middle, middle.distance(part.exterior))
    small = {key for key, (_, radius) in circles.items() if radius < SMALL}
    clear = unary_union([circles[key][0].buffer(REACH) for key in small])

    data += struct.pack("<H", sum(1 for _ in pins))
    found = set()
    for key, (middle, _) in circles.items():
        if key in small:
            others = [circles[other][0].distance(middle) for other in small if other != key]
            easy = min(others, default=99) > 16.5 and frame.buffer(-9).contains(middle)
        else:
            room = parts(pins[key].intersection(frame.buffer(-1)).difference(clear))
            middle = polylabel(max(room, key=lambda part: part.area), tolerance=0.5)
            easy = middle.distance(clear) > 8.2 and middle.buffer(8.2).within(pins[key])
        if easy:
            found.add(key)
        data += struct.pack(
            "<HhhBB", codes.index(key), round(middle.x * 10), round(middle.y * 10), key in small, easy
        )
    return struct.pack("<H", count) + data, points, len(pins), found


def outline(country, geometry):
    return land(country, own_shape(geometry))


def main():
    rows = [line.rstrip("\n").split("\t") for line in open(FACTS / "countries.tsv", encoding="utf-8")]
    codes = [row[0] for row in rows if not row[0].startswith("#")]
    lands = {}
    for record, geometry in read(sys.argv[1]):
        code = record["ISO_A2_EH"]
        key = code if code in codes else record["ADM0_A3"]
        lands[key] = unary_union([lands[key], geometry]) if key in lands else geometry
    default = {record["ADM0_A3"]: geometry for record, geometry in read(sys.argv[2])}
    kosovo = default["KOS"]
    lands["RS"] = lands["RS"].difference(kosovo)
    lands["KOS"] = kosovo
    # Abyei, which both Sudans claim, is left out of the file.
    both = unary_union([lands["SD"], lands["SS"]])
    gaps = [shapely.Polygon(hole) for part in parts(both) for hole in part.interiors]
    lands["ABYEI"] = max(gaps, key=lambda gap: gap.area).difference(both)
    # The Golan Heights are left out of it too. The other file has them.
    around = unary_union([lands[key] for key in ("ISR", "SY", "LB", "JO", "PSX")])
    lands["GOLAN"] = max(parts(default["ISR"].difference(around)), key=lambda part: part.area)
    del lands["ATA"]
    # A hundredth of a degree is less than a unit on every chart.
    keys = list(lands)
    lands = dict(zip(keys, shapely.coverage_simplify(list(lands.values()), 0.01)))

    with ProcessPoolExecutor(max_workers=6) as pool:
        charts = [pool.submit(chart, number, codes, lands) for number in range(len(CHARTS))]
        shapes = list(pool.map(outline, range(len(codes)), [lands[code] for code in codes]))
        charts = [made.result() for made in charts]
    found = set()
    for (name, *_), (_, points, pins, easy) in zip(CHARTS, charts):
        print(f"{name}: {points} points, {pins} countries")
        found |= easy
    out = struct.pack("<H", len(CHARTS)) + b"".join(made[0] for made in charts) + b"".join(shapes)
    (FACTS / "map.bin").write_bytes(out)
    print(len(out), "bytes. Hard to point at:", [code for code in codes if code not in found] or "none")


if __name__ == "__main__":
    main()
