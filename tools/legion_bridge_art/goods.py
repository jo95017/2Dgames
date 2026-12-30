"""Everything that is not a country or a person: the bridge, the lunch and the wall.

The bridge is modelled where it stands in the picture. Smaller things stand on the origin,
and anything on the wall lies flat with its top left corner there.
"""

import math
import random

import bmesh
from mathutils import Vector

import folk
from kit import ball, box, paint, place, plain, prism, put, rgb, stone, tube, turned

V = Vector
PITCH = .13             # one stone of mosaic
STONES = 10
HEART = place(720, 428)
OUTER, INNER = (2.30, 1.22), (1.76, .74)

TEAL, GOLD, IVORY, CLAY = rgb(0x1f8c94), rgb(0xf0ae28), rgb(0xf6ecd8), rgb(0xb8452f)


# --- the bridge --------------------------------------------------------------

def on_arch(turn, size):
    angle = math.pi * (1 - turn)
    return HEART[0] + math.cos(angle) * size[0], HEART[1] + math.sin(angle) * size[1]


def limestone():
    return stone("limestone", rgb(0xf4e4c2), rgb(0xc0a47a), 1.6, .8)


def voussoir(k):
    """One stone of the arch."""
    a, b = k / STONES + .0016, (k + 1) / STONES - .0016
    turns = [a + (b - a) * i / 6 for i in range(7)]
    outline = [on_arch(t, OUTER) for t in turns] + [on_arch(t, INNER) for t in reversed(turns)]
    prism(limestone(), outline, 0, 1.3, .035)
    # A panel left standing proud of its face.
    turns = [a + (b - a) * (.14 + .72 * i / 6) for i in range(7)]
    grow = lambda size, by: (size[0] + by, size[1] + by)
    outline = [on_arch(t, grow(OUTER, -.09)) for t in turns] + [on_arch(t, grow(INNER, .09)) for t in reversed(turns)]
    prism(limestone(), outline, -.05, .1, .03)


def road():
    """The stonework over the arch, the road and a low wall on its far side."""
    chance = random.Random(4)
    fill = stone("fill", rgb(0xe0bd8c), rgb(0xa57c52), 1.8)
    left, right = place(490, 0)[0], place(950, 0)[0]
    z, row = -.2, 0
    while z > -1.05:
        x = left - .1 - (.17 if row % 2 else 0)
        while x < right + .1:
            wide = chance.uniform(.26, .4)
            middle = x + wide / 2
            off = (middle - HEART[0]) / OUTER[0]
            top = HEART[1] + OUTER[1] * math.sqrt(max(0, 1 - off * off)) if abs(off) < 1 else -9
            if z > top - .12 and left - .05 < middle < right + .05:
                box(fill, (middle, .6 + chance.uniform(-.012, .012), z - .085), (wide - .012, 1.1, .165), bevel=.014)
            x += wide
        z -= .175
        row += 1
    long, middle = right - left + .3, (left + right) / 2
    box(limestone(), (middle, .62, -.13), (long, 1.4, .1), bevel=.02)
    slabs = stone("slabs", rgb(0xd8c8ac), rgb(0x9a8668), 2)
    x = left - .15
    while x < right + .1:
        wide = min(chance.uniform(.3, .5), right + .15 - x)
        box(slabs, (x + wide / 2, .62, -.045), (wide - .012, 1.36, .09), bevel=.016)
        x += wide
    for k in range(13):
        x = left + .02 + (right - left - .04) * k / 12
        tall = .42 if k % 4 == 0 else .3
        box(limestone(), (x, 1.32, tall / 2), (.11, .13, tall), bevel=.015)
        if k % 4 == 0:
            ball(limestone(), (x, 1.32, tall + .06), (.075, .075, .075))
    box(limestone(), (middle, 1.32, .3), (right - left + .1, .17, .06), bevel=.015)


def scaffold():
    """The wooden frame that holds the stones until the last is in."""
    wood = folk.WOOD()
    frame = (INNER[0] - .06, INNER[1] - .06)
    rope = plain("rope", rgb(0xd0b078), .9)
    for y in (.15, 1.1):
        for k in range(20):
            a, b = on_arch(k / 20, frame), on_arch((k + 1) / 20, frame)
            middle = ((a[0] + b[0]) / 2, y, (a[1] + b[1]) / 2)
            long = math.dist(a, b)
            box(wood, middle, (long + .02, .13, .085), turn=(0, -math.degrees(math.atan2(b[1] - a[1], b[0] - a[0])), 0), bevel=.01)
        for t in (.14, .32, .5, .68, .86):
            x, z = on_arch(t, frame)
            tube(wood, (x, y, -1.95), (x, y, z), .05, .045, 14)
            for j in range(3):
                folk.ring(rope, (x, y, z - .13 - .03 * j), (.054, 0, 0), (0, .054, 0), .014, None)
        for a, b in ((.14, .32), (.32, .5), (.68, .5), (.86, .68)):
            tube(wood, (on_arch(a, frame)[0], y - .05, HEART[1] - .02), (on_arch(b, frame)[0], y - .05, on_arch(b, frame)[1] - .04), .032, .03, 12)
    for k in range(1, 20):
        x, z = on_arch(k / 20, frame)
        box(wood, (x, .62, z + .02), (.1, 1.2, .035), turn=(0, -math.degrees(math.atan2(-(x - HEART[0]) * frame[1] ** 2, (z - HEART[1]) * frame[0] ** 2 + 1e-6)), 0), bevel=.006)


# --- things that stand about -------------------------------------------------

def lunch():
    """A basket of bread, cheese and apples, with a checked cloth."""
    cane = stone("cane", rgb(0xd8a050), rgb(0x8a5826), 6, .6)
    wide, deep, tall = .33, .2, .24
    for row in range(8):
        t = row / 7
        grow = .84 + .16 * t
        for k in range(44):
            turn = math.tau * k / 44
            out = 1 + (.035 if (k + row) % 2 else -.02)
            ball(cane, (math.cos(turn) * wide * grow * out, math.sin(turn) * deep * grow * out, .018 + tall * t), (.027, .021, .019), turn=(0, 0, math.degrees(turn) + 90), detail=2)
    for j in range(2):
        folk.ring(cane, (0, 0, tall + .035 + .02 * j), (wide * 1.03, 0, 0), (0, deep * 1.05, 0), .02, None)
    box(plain("shade", rgb(0x4a2c14), .9), (0, 0, .1), (wide * 1.1, deep * 1.1, .2))
    # The handle, over the top.
    for y in (-.02, .02):
        folk.ring(cane, (0, y, tall + .02), (wide, 0, 0), (0, 0, .3), .014, None, .5, -.25)
    # A cloth with red checks, hung over the front.
    def check(p):
        split = p.node("SeparateXYZ")
        p.links.new(p.node("TexCoord").outputs["UV"], split.inputs[0])
        colour = IVORY
        for axis in ("X", "Y"):
            wave = p.node("Math", operation="SINE")
            scaled = p.node("Math", operation="MULTIPLY")
            p.links.new(split.outputs[axis], scaled.inputs[0])
            scaled.inputs[1].default_value = math.tau * (5 if axis == "X" else 3)
            p.links.new(scaled.outputs[0], wave.inputs[0])
            colour = p.blend(colour, rgb(0xd02820), p.ramp(wave.outputs[0], (.48, (0, 0, 0)), (.52, (.6, .6, .6))))
        p.colour(colour).set(Roughness=.85)
        p.bumps((p.noise(240, 2), .2, .001))
    mesh = bmesh.new()
    layer = mesh.loops.layers.uv.new("UVMap")
    grid = []
    for j in range(17):
        v = j / 16
        row = []
        for k in range(33):
            u = k / 32
            a = math.radians(-155 + 130 * u)
            fold = .012 * math.sin(u * 26) * v
            over = min(1, v / .3)
            down = max(0, v - .3) * .3 * (.72 + .28 * math.sin(u * math.pi))
            out = .78 + .34 * over + fold * 3
            row.append(mesh.verts.new((math.cos(a) * wide * out, math.sin(a) * deep * out * 1.04, tall + .075 - down - .03 * (1 - over))))
        grid.append(row)
    for j in range(16):
        for k in range(32):
            face = mesh.faces.new((grid[j][k], grid[j][k + 1], grid[j + 1][k + 1], grid[j + 1][k]))
            for loop, (u, v) in zip(face.loops, ((k, j), (k + 1, j), (k + 1, j + 1), (k, j + 1))):
                loop[layer].uv = (u / 32, v / 16)
    folk.thick(put(mesh, paint("check", check), smooth=True), .008)
    # Bread, cheese, apples and grapes.
    crust = stone("crust", rgb(0xe8a850), rgb(0x9a5820), 5, .6)
    folk.sweep(crust, [((-.3, .03, .27), .02, .02), ((-.2, .03, .33), .075, .07), ((.0, .03, .41), .08, .075), ((.13, .03, .47), .06, .055), ((.18, .03, .5), .015, .015)], (0, 0, 1))
    for k in range(4):
        at = V((-.17 + .085 * k, -.035, .39 + .035 * k))
        ball(plain("crumb", rgb(0xf6dca0), .8), at, (.013, .03, .026), turn=(0, -24, 20), detail=3)
    cheese = plain("cheese", rgb(0xf8c838), .4, soft=.3)
    prism(cheese, [(.06, .27), (.3, .27), (.3, .42)], -.09, .05, .012)
    for x, z, size in ((.25, .32, .022), (.2, .3, .015), (.275, .36, .013)):
        ball(plain("hole", rgb(0xb87c10), .7), (x, -.091, z), (size, .008, size), detail=3)
    for at in ((-.06, -.1, .32), (.04, -.12, .3)):
        apple(rgb(0xc81c1c), at, .07)
    grape = plain("grape", rgb(0x5a2070), .2, coat=1.0, soft=.3)
    chance = random.Random(2)
    for k in range(22):
        ball(grape, (-.22 + chance.gauss(0, .035), -.12 + chance.gauss(0, .02), .3 + chance.gauss(0, .025)), (.022, .022, .022), detail=3)


def apple(colour, at=(0, 0, 0), size=.16):
    """`at` is the apple's middle."""
    def make(p):
        streak = p.noise(26, 5, stretch=(1, 1, .12))
        pale = tuple(c * .5 + g * .5 for c, g in zip(colour, rgb(0xf0c040)))
        p.colour(p.ramp(streak, (.4, colour), (.75, pale))).set(Roughness=.22)
        p.shader.inputs["Coat Weight"].default_value = .8
    x, y, z = at
    body = [(.001, .72), (.12, .78), (.34, .93), (.62, .92), (.9, .6), (1, .15), (.95, -.3), (.74, -.72), (.46, -.92), (.2, -.9), (.001, -.82)]
    turned(paint(f"apple{colour[0]:.2f}", make), [(r * size, h * size) for r, h in reversed(body)], at)
    tube(stone("stalk", rgb(0x6a4424), rgb(0x3a2410), 3), (x, y, z + .7 * size), (x + .1 * size, y, z + 1.25 * size), .045 * size, .06 * size, 10)
    leaf = plain("leaf", rgb(0x58a030), .4, soft=.2)
    folk.sweep(leaf, [((x + .08 * size, y - .02, z + 1.02 * size), .01 * size, .012 * size), ((x + .34 * size, y - .05, z + 1.2 * size), .16 * size, .02 * size),
                      ((x + .66 * size, y - .05, z + 1.14 * size), .01 * size, .008 * size)], (0, 0, 1), 14)


def standard():
    """The legion's eagle, its wreath and its banner."""
    gold, wood = folk.BRASS(), folk.WOOD()
    gilt = folk.metal("gilded", rgb(0xffc040), .2, .3)
    tube(wood, (0, 0, 0), (0, 0, 2.02), .02, .018, 16)
    turned(gold, [(.001, -.02), (.03, 0), (.03, .08), (.02, .12)], (0, 0, 0), 20)
    # The banner hangs from a bar.
    tube(gilt, (-.27, -.03, 1.72), (.27, -.03, 1.72), .014, .014, 14)
    for side in (-1, 1):
        ball(gilt, (side * .28, -.03, 1.72), (.026, .026, .026))
    mesh = bmesh.new()
    rows = []
    for j in range(25):
        v = j / 24
        rows.append([mesh.verts.new((-.235 + .47 * k / 32, -.045 + .02 * v * math.sin(k * .55 + v * 3), 1.71 - .52 * v)) for k in range(33)])
    for a, b in zip(rows, rows[1:]):
        for k in range(32):
            mesh.faces.new((a[k], a[k + 1], b[k + 1], b[k]))
    folk.thick(put(mesh, folk.SCARLET(), smooth=True), .008)
    for z in (1.66, 1.24):
        box(plain("braid", rgb(0xf4bc38), .5), (0, -.066, z), (.47, .012, .025), bevel=.004)
    for k in range(17):
        x = -.225 + .45 * k / 16
        tube(plain("braid", rgb(0xf4bc38), .5), (x, -.05, 1.19), (x, -.055, 1.11), .009, .013, 8)
    folk.ring(gilt, (0, -.075, 1.45), (.105, 0, 0), (0, 0, .105), .013, None)
    # An X for the Tenth, which every child here can read.
    for turn in (-32, 32):
        box(gilt, (0, -.078, 1.45), (.034, .02, .16), turn=(0, turn, 0), bevel=.005)
    # The eagle, with its wings up.
    z = 2.06
    box(gilt, (0, 0, z - .03), (.13, .09, .04), bevel=.01)
    folk.sweep(gilt, [((0, .01, z), .03, .03), ((0, 0, z + .07), .055, .05), ((0, -.01, z + .16), .045, .045), ((.0, -.015, z + .21), .028, .03)], (0, -1, 0))
    ball(gilt, (.008, -.025, z + .235), (.034, .036, .032))
    tube(gilt, (.034, -.03, z + .235), (.07, -.035, z + .218), .013, .002, 10)
    for side in (-1, 1):
        for f in range(7):
            a = math.radians(18 + 13 * f)
            root = V((side * .035, .01, z + .15))
            tip = root + V((side * math.cos(a) * (.27 - .012 * f), .02, math.sin(a) * (.27 - .012 * f) - .02))
            folk.sweep(gilt, [(root, .02, .012), (root.lerp(tip, .55), .026, .012), (tip, .006, .006)], (0, -1, 0), 12)


def stake(colour):
    """A post with a pennant on it, about half as tall as a soldier."""
    tube(folk.WOOD(), (0, 0, -.05), (0, 0, .62), .03, .026, 14)
    tube(folk.WOOD(), (0, 0, .62), (0, 0, .7), .026, .001, 14)
    mesh = bmesh.new()
    rows = []
    for k in range(17):
        u = k / 16
        half = .115 * (1 - u) + .003
        y = -.03 + .035 * math.sin(u * 6)
        rows.append([mesh.verts.new((.02 + .36 * u, y, .5 - .03 * u + half * s)) for s in (-1, 0, 1)])
    for a, b in zip(rows, rows[1:]):
        for k in range(2):
            mesh.faces.new((a[k], b[k], b[k + 1], a[k + 1]))
    folk.thick(put(mesh, folk.cloth(f"pennant{colour[0]:.2f}{colour[1]:.2f}", colour), smooth=True), .01)


# --- the wall ----------------------------------------------------------------

def tesserae(x, z, wide, tall, paints, seed=0, y=0.0):
    """Mosaic: small stones laid by hand, so no two sit quite alike. `paints` picks by place."""
    chance = random.Random(seed)
    across, down = round(wide / PITCH), round(tall / PITCH)
    for j in range(down):
        for k in range(across):
            colour = paints(k, j)
            if colour is None:
                continue
            shade = chance.randrange(4)
            tone = tuple(c * (.78 + .12 * shade) for c in colour)
            box(plain(f"tile{colour[0]:.3f}{shade}", tone, .22, coat=.6), (x + (k + .5) * PITCH, y - .015, z - (j + .5) * PITCH),
                (PITCH * chance.uniform(.8, .9), .05, PITCH * chance.uniform(.8, .9)), turn=(chance.uniform(-4, 4), chance.uniform(-3, 3), chance.uniform(-4, 4)), bevel=.014)


def marble():
    def make(p):
        vein = p.noise(1.1, 12, .62, warp=1.6)
        cloud = p.noise(.8, 5)
        base = p.ramp(cloud, (.3, rgb(0xf4e6cc)), (.7, rgb(0xfff8e8)))
        line = p.ramp(vein, (.47, (1, 1, 1)), (.5, (.8, .76, .72)), (.53, (1, 1, 1)))
        p.colour(p.blend(base, line, .4, "MULTIPLY")).set(Roughness=.2)
        p.shader.inputs["Coat Weight"].default_value = .4
        p.shader.inputs["Subsurface Weight"].default_value = .1
    return paint("marble", make)


def slab(across, down):
    """A sheet of marble in a frame of mosaic, `across` by `down` stones."""
    wide, tall = across * PITCH, down * PITCH
    box(plain("mortar", rgb(0x6a5a4c), .9), (wide / 2, .06, -tall / 2), (wide, .12, tall), bevel=.03)
    def frame(k, j):
        edge = min(k, j, across - 1 - k, down - 1 - j)
        if edge == 0:
            return TEAL
        if edge == 1:
            return GOLD if (k + j) % 2 else IVORY
        return None
    tesserae(0, 0, wide, tall, frame, across)
    inset = 2.1 * PITCH
    box(marble(), (wide / 2, .0, -tall / 2), (wide - 2 * inset, .16, tall - 2 * inset), bevel=.035)


def wall():
    """The whole wall below the river: 12.8 by 2.36."""
    def fresco(p):
        broad, fine = p.noise(1.3, 9, .65), p.noise(30, 6, .7)
        base = p.ramp(broad, (.3, rgb(0x7c2418)), (.55, rgb(0xb03e28)), (.75, rgb(0xc65a3a)))
        crack = p.ramp(p.noise(2.2, 10, .7, warp=2.2), (.488, (1, 1, 1)), (.5, (.5, .42, .4)), (.512, (1, 1, 1)))
        p.colour(p.blend(base, crack, .7, "MULTIPLY")).set(Roughness=.75)
        p.bumps((broad, .3, .03), (fine, .4, .004))
    box(paint("fresco", fresco), (6.4, .2, -1.3), (13.4, .3, 3.0), bevel=0)
    # A stone ledge along the top, and a border of mosaic under it.
    chance = random.Random(3)
    ledge = stone("ledge", rgb(0xf0dcb4), rgb(0xb89468), 1.6)
    x = -.2
    while x < 13:
        wide = chance.uniform(.8, 1.4)
        box(ledge, (x + wide / 2, -.02, .02), (wide - .015, .3, .1), bevel=.02)
        x += wide
    pattern = [TEAL, TEAL, IVORY, GOLD, IVORY]
    # The marble and the buttons cover the rest of the border's length.
    tesserae(-.05, -.06, 13.0, PITCH * .99, lambda k, j: pattern[k % 5], 1, .05)


def button(colour):
    """A blank button, 104 by 45."""
    body = plain(f"button{colour[0]:.3f}{colour[2]:.3f}", colour, .3, grain=.1, coat=.5)
    box(plain("bronze", rgb(0x8a5a2c), .35, .8), (.52, .1, -.225), (1.04, .1, .45), bevel=.05)
    box(body, (.52, .0, -.22), (.98, .2, .39), bevel=.055)


def small_arch(colour, metal):
    """A bridge, 36 by 26, to count bridges with."""
    paint_ = plain(f"count{colour[0]:.3f}", colour, .3, metal, .15)
    for k in range(5):
        turns = [(k + .06 + .88 * i / 4) / 5 for i in range(5)]
        on = lambda t, r: (.18 - math.cos(math.pi * t) * r, -.25 + math.sin(math.pi * t) * r)
        prism(paint_, [on(t, .165) for t in turns] + [on(t, .095) for t in reversed(turns)], -.05, .05, .01)
    box(paint_, (.18, 0, -.045), (.36, .12, .055), bevel=.012)
