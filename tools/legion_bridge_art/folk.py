"""Romans and barbarians, posed joint by joint and dressed.

A figure faces along x in metres, with its left side at positive y, and is then turned
towards the viewer. Every pose is built afresh.
"""

import math
import random

import bmesh
import bpy
from mathutils import Matrix, Vector, noise

from kit import ball, box, paint, plain, put, rgb, stone, tube

V = Vector


# --- soft shapes -------------------------------------------------------------

def sweep(material, spine, front=(1, 0, 0), sides=28, parent=None, steps=5, close=True, shape=None):
    """A smooth body along a spine of (place, half width, half depth). Width is sideways and
    depth runs towards `front`. `shape` may push out each point, given its turn and length."""
    points = [V(p) for p, _, _ in spine]
    sizes = [(w, d) for _, w, d in spine]

    def curve(values, i, t):
        a, b, c, d = (values[min(max(i + k, 0), len(values) - 1)] for k in (-1, 0, 1, 2))
        return .5 * ((2 * b) + (c - a) * t + (2 * a - 5 * b + 4 * c - d) * t * t + (3 * b - a - 3 * c + d) * t ** 3)

    rows = []
    for i in range(len(spine) - 1):
        for s in range(steps + (i == len(spine) - 2)):
            t = s / steps
            rows.append((curve(points, i, t), curve([w for w, _ in sizes], i, t), curve([d for _, d in sizes], i, t)))
    mesh = bmesh.new()
    rings = []
    for k, (at, wide, deep) in enumerate(rows):
        way = (rows[min(k + 1, len(rows) - 1)][0] - rows[max(k - 1, 0)][0]).normalized()
        side = way.cross(V(front)).normalized()
        ahead = side.cross(way).normalized()
        ring = []
        for j in range(sides):
            turn = math.tau * j / sides
            push = shape(turn, k / (len(rows) - 1)) if shape else 1
            ring.append(mesh.verts.new(at + side * math.sin(turn) * max(wide, .001) * push + ahead * math.cos(turn) * max(deep, .001) * push))
        rings.append(ring)
    for a, b in zip(rings, rings[1:]):
        for j in range(sides):
            mesh.faces.new((a[j], a[(j + 1) % sides], b[(j + 1) % sides], b[j]))
    if close:
        mesh.faces.new(rings[0])
        mesh.faces.new(reversed(rings[-1]))
    return put(mesh, material, smooth=True, parent=parent)


def thick(thing, depth, bevel=0.0):
    solid = thing.modifiers.new("solid", "SOLIDIFY")
    solid.thickness = depth
    solid.offset = 0
    if bevel:
        edge = thing.modifiers.new("edge", "BEVEL")
        edge.width, edge.segments, edge.limit_method = bevel, 2, "ANGLE"
    return thing


def strands(material, roots, long, wide=.0035, droop=.0, curl=.0, seed=0, parent=None, cuts=3):
    """Hair: thin ribbons from (place, way) roots."""
    chance = random.Random(seed)
    mesh = bmesh.new()
    for at, way in roots:
        way = V(way).normalized()
        length = long * chance.uniform(.65, 1.2)
        side = way.cross(V((chance.gauss(0, 1), chance.gauss(0, 1), chance.gauss(0, 1)))).normalized()
        here, before = V(at), None
        for k in range(cuts + 1):
            t = k / cuts
            half = side * wide * (1 - .75 * t)
            pair = (mesh.verts.new(here - half), mesh.verts.new(here + half))
            if before:
                mesh.faces.new((before[0], before[1], pair[1], pair[0]))
            before = pair
            way = (way + V((chance.gauss(0, curl), chance.gauss(0, curl), chance.gauss(0, curl) - droop))).normalized()
            here = here + way * length / cuts
    return put(mesh, material, smooth=True, parent=parent)


# --- cloth, hide and metal ---------------------------------------------------

def skin(tone):
    def make(p):
        warm = tuple(min(1, c * s) for c, s in zip(tone, (1.05, .74, .66)))
        p.colour(p.ramp(p.noise(9, 5), (.35, warm), (.62, tone))).set(Roughness=.46)
        p.shader.inputs["Subsurface Weight"].default_value = .35
        p.shader.inputs["Subsurface Radius"].default_value = (.03, .011, .006)
        p.bumps((p.noise(70, 5), .16, .003))
    return paint(f"skin{tone[0]:.3f}", make)


def cloth(name, colour, weave=260):
    def make(p):
        deep = tuple(c * .55 for c in colour)
        p.colour(p.ramp(p.noise(5, 6), (.3, deep), (.7, colour))).set(Roughness=.88)
        p.shader.inputs["Sheen Weight"].default_value = .35
        p.bumps((p.noise(5, 5), .35, .02), (p.noise(weave, 2), .3, .0015))
    return paint(name, make)


def plaid(name, base, stripe, thin):
    """A woven check."""
    def make(p):
        split = p.node("SeparateXYZ")
        p.links.new(p.where, split.inputs[0])
        colour = base
        # Upright stripes are measured across the viewer's eye, so that they run down the leg.
        across = p.node("VectorMath", operation="DOT_PRODUCT")
        p.links.new(p.where, across.inputs[0])
        across.inputs[1].default_value = (.67, .74, 0)
        for source, every in ((split.outputs["Z"], 17), (across.outputs["Value"], 19)):
            for tint, shift, width in ((stripe, 0, .72), (thin, .5, .94)):
                wave = p.node("Math", operation="SINE")
                scaled = p.node("Math", operation="MULTIPLY_ADD")
                p.links.new(source, scaled.inputs[0])
                scaled.inputs[1].default_value = every * math.tau / 2
                scaled.inputs[2].default_value = shift * math.tau
                p.links.new(scaled.outputs[0], wave.inputs[0])
                band = p.ramp(wave.outputs[0], (width - .03, (0, 0, 0)), (width, (.62, .62, .62)))
                colour = p.blend(colour, tint, band)
        p.colour(colour).set(Roughness=.9)
        p.shader.inputs["Sheen Weight"].default_value = .4
        p.bumps((p.noise(6, 5), .5, .02), (p.noise(240, 2), .3, .0015))
    return paint(name, make)


def metal(name, colour, rough=.26, worn=.5):
    def make(p):
        broad = p.noise(7, 7)
        scratch = p.noise(40, 5, .6, stretch=(1, 1, 6))
        dull = tuple(c * (1 - worn) for c in colour)
        p.colour(p.ramp(broad, (.32, dull), (.6, colour))).set(Metallic=1.0)
        node = p.node("MapRange")
        node.inputs["To Min"].default_value = rough + .24
        node.inputs["To Max"].default_value = rough - .06
        p.links.new(broad, node.inputs["Value"])
        p.links.new(node.outputs[0], p.shader.inputs["Roughness"])
        p.bumps((broad, .14, .01), (scratch, .12, .002))
    return paint(name, make)


def leather(name, colour):
    def make(p):
        deep = tuple(c * .45 for c in colour)
        p.colour(p.ramp(p.noise(11, 7), (.3, deep), (.7, colour))).set(Roughness=.55)
        p.bumps((p.cells(95), .3, .002), (p.noise(12, 5), .3, .006))
    return paint(name, make)


def hair(name, root, tip):
    def make(p):
        p.colour(p.ramp(p.noise(38, 4), (.3, root), (.7, tip))).set(Roughness=.48)
        p.shader.inputs["Sheen Weight"].default_value = .3
    return paint(name, make)


STEEL = lambda: metal("steel", (.68, .71, .76), .24, .35)
BRASS = lambda: metal("brass", (.86, .58, .2), .22, .4)
IRON = lambda: metal("iron", (.36, .36, .4), .36, .5)
WOOD = lambda: stone("ash", rgb(0xb88a58), rgb(0x6c4526), 3, .55)
SCARLET = lambda: cloth("scarlet", rgb(0xb81c1a))


# Heads, hands and feet are larger than life, as in a cartoon.
HEAD, HAND, FOOT = 1.42, 1.35, 1.2


# --- a body ------------------------------------------------------------------

def bent(start, upper, lower, first, second, out=0.0):
    """A limb in two parts, hanging down and swung by angles in degrees: forwards at the top
    joint, then again at the middle one. Returns the middle joint and the end."""
    def way(angle):
        a = math.radians(angle)
        return V((math.sin(a) * math.cos(math.radians(out)), math.sin(math.radians(out)), -math.cos(a) * math.cos(math.radians(out))))
    middle = V(start) + way(first) * upper
    return middle, middle + way(first + second) * lower


def leg(flesh, hip, thigh, knee, parent, thickness=1.0, cover=None):
    """`knee` bends backwards. Returns the knee, the ankle and the shin's lean."""
    t = thickness
    joint, ankle = bent(hip, .43, .42, thigh, -knee)
    material = cover or flesh
    along = lambda a, b, s: a + (b - a) * s
    lean = math.radians(thigh - knee)
    back = V((-math.cos(lean), 0, -math.sin(lean))) * .022 * t
    sweep(material, [(V(hip) + V((0, 0, .06)), .095 * t, .1 * t), (along(V(hip), joint, .35), .092 * t, .1 * t),
                     (along(V(hip), joint, .8), .068 * t, .07 * t), (joint, .058 * t, .064 * t),
                     (along(joint, ankle, .14), .055 * t, .058 * t),
                     (along(joint, ankle, .36) + back, .064 * t, .068 * t),
                     (along(joint, ankle, .7) + back * .3, .045 * t, .047 * t), (ankle, .037 * t, .04 * t)], parent=parent)
    return joint, ankle, lean


def foot(flesh, ankle, tip, parent, boot=None, size=FOOT):
    """A foot, bare in a studded sandal or in a boot. `tip` lifts the heel, in degrees."""
    a = math.radians(tip)
    def on(x, y, z):
        return ankle + V((x * math.cos(a) + z * math.sin(a), y, -x * math.sin(a) + z * math.cos(a))) * size
    material = boot or flesh
    sweep(material, [(on(-.075, 0, -.055), .024, .02), (on(-.055, 0, -.05), .036, .036), (on(.02, 0, -.048), .037, .042),
                     (on(.1, 0, -.066), .046, .026), (on(.155, 0, -.072), .043, .018), (on(.19, 0, -.076), .022, .012)],
          front=(0, 0, 1), parent=parent, sides=20)
    hide = leather("strap", rgb(0x5a3218))
    sweep(hide, [(on(-.088, 0, -.079), .03, .008), (on(-.03, 0, -.079), .04, .009), (on(.08, 0, -.079), .052, .009),
                 (on(.17, 0, -.079), .046, .009), (on(.205, 0, -.079), .02, .007)], front=(0, 0, 1), parent=parent, sides=16)
    if boot:
        return
    for x, z, wide, deep in ((.13, -.07, .048, .022), (.085, -.062, .048, .032), (.04, -.05, .042, .044)):
        ring(hide, on(x, 0, z), (0, wide, 0), V((math.sin(a) * .3, 0, 1)) * deep, .0075, parent)
    for k, rise in enumerate((.0, .045, .09, .135)):
        ring(hide, ankle + V((0, 0, rise + .005)) * size, (0, .041 + .003 * k, 0), (.044 + .004 * k, 0, 0), .007, parent)


def ring(material, at, side, ahead, radius, parent, share=1.0, start=0.0):
    """A round band about a place, given its two half axes."""
    side, ahead = V(side), V(ahead)
    count = max(8, int(28 * share))
    way = side.cross(ahead).normalized()
    mesh = bmesh.new()
    rings = []
    for k in range(count + (share < 1)):
        turn = math.tau * (start + share * k / count)
        out = side * math.sin(turn) + ahead * math.cos(turn)
        middle, flat = V(at) + out, out.normalized()
        rings.append([mesh.verts.new(middle + (flat * math.cos(math.tau * j / 8) + way * math.sin(math.tau * j / 8)) * radius) for j in range(8)])
    pairs = list(zip(rings, rings[1:])) + ([(rings[-1], rings[0])] if share >= 1 else [])
    for a, b in pairs:
        for j in range(8):
            mesh.faces.new((a[j], a[(j + 1) % 8], b[(j + 1) % 8], b[j]))
    return put(mesh, material, smooth=True, parent=parent)


def arm(flesh, shoulder, swing, elbow, parent, out=8, thickness=1.0, cover=None):
    """`elbow` bends forwards. Returns the elbow and the wrist."""
    t = thickness
    joint, wrist = bent(shoulder, .3, .27, swing, elbow, out)
    along = lambda a, b, s: a + (b - a) * s
    s = V(shoulder)
    front = (1, 0, .001) if abs(swing) < 60 else (0, 0, 1)
    sweep(flesh, [(s + V((0, 0, .03)), .05 * t, .05 * t), (along(s, joint, .15), .062 * t, .064 * t),
                  (along(s, joint, .5), .052 * t, .062 * t), (along(s, joint, .85), .041 * t, .045 * t), (joint, .041 * t, .044 * t)], front, parent=parent)
    sweep(flesh, [(joint, .041 * t, .043 * t), (along(joint, wrist, .25), .048 * t, .05 * t),
                  (along(joint, wrist, .7), .034 * t, .036 * t), (wrist, .026 * t, .03 * t)], (0, 0, 1) if elbow > 40 else (1, 0, .001), parent=parent)
    if cover:
        sweep(cover, [(s + V((0, 0, .055)), .055 * t, .06 * t), (along(s, joint, .1), .078 * t, .082 * t),
                      (along(s, joint, .5), .078 * t, .084 * t), (along(s, joint, .62), .082 * t, .088 * t)], front, parent=parent,
              shape=lambda turn, u: 1 + .05 * u * math.sin(turn * 7), close=False)
    return joint, wrist


def fist(flesh, wrist, along, parent, size=HAND):
    """A hand closed round a shaft that runs `along`."""
    up = V(along).normalized()
    ahead = V((0, 0, 1)).cross(up) if abs(up.z) < .7 else V((1, 0, 0))
    ahead = ahead.normalized()
    side = up.cross(ahead)
    middle = V(wrist) + ahead * .035 * size
    ball(flesh, middle - ahead * .012 + side * .012, (.034 * size, .03 * size, .042 * size), parent)
    for k in range(4):
        at = middle + up * (.031 - .0205 * k) * size
        sweep(flesh, [(at - side * .026 * size + ahead * .004, .0095, .0095), (at - side * .012 * size + ahead * .031 * size, .0105, .0105),
                      (at + side * .012 * size + ahead * .034 * size, .0105, .0105), (at + side * .026 * size + ahead * .012, .009, .009)],
              up, sides=12, parent=parent)
    sweep(flesh, [(middle + up * .036 * size - side * .02, .012, .012), (middle + up * .05 * size + ahead * .018, .012, .012),
                  (middle + up * .046 * size + ahead * .036 + side * .012, .009, .009)], side, sides=12, parent=parent)


def head(flesh, at, parent, brow=0.0, nose=1.0, wide=1.0, shout=0.0, eye=0x5a3a1c):
    """A face looking along x: a skull pushed about into brows, nose, cheeks, lips and chin."""
    mesh = bmesh.new()
    bmesh.ops.create_icosphere(mesh, subdivisions=6, radius=1)
    size = V((.098, .078 * wide, .122))
    # Each is (sideways, up, how wide, how tall, how far out).
    lumps = [
        (0, .012, .0105, .03, .017 * nose), (0, -.012, .0125, .014, .03 * nose), (.0125, -.017, .008, .008, .011 * nose),
        (.03, .03, .024, .009, .009), (.03, .013, .0155, .012, -.014), (.045, -.012, .018, .015, .007),
        (0, -.043, .021, .0048, .0065), (0, -.055, .018, .005, .008), (0, -.049, .024, .0022 + .012 * shout, -.004 - .02 * shout),
        (0, -.085, .021, .014, .012), (.05, -.06, .02, .022, -.004), (0, -.033, .006, .008, -.002),
    ]
    for vert in mesh.verts:
        out = vert.co.copy()
        spot = V((out.x * size.x, out.y * size.y, out.z * size.z))
        if out.z < 0:
            # The jaw is narrower than the crown, and comes forward.
            spot.y *= 1 - .3 * (-out.z) ** 1.5
            spot.x = spot.x * (1 - .12 * -out.z) + .012 * -out.z
        elif out.x < 0:
            spot.x *= 1.06
        if out.x > 0:
            push = 0
            for y, z, w, h, far in lumps:
                for side in ((-1, 1) if y else (1,)):
                    push += far * math.exp(-((spot.y - side * y) / w) ** 2 / 2 - ((spot.z - z) / h) ** 2 / 2)
            spot += V((1, 0, 0)) * push * min(1, out.x * 2.2)
        vert.co = spot + V(at)
    put(mesh, flesh, smooth=True, parent=parent)
    at = V(at)
    white, dark = plain("eyewhite", (.82, .8, .76), .12, coat=1.0), plain(f"iris{eye}", rgb(eye), .08, coat=1.0)
    pupil = plain("pupil", (.004, .004, .004), .05, coat=1.0)
    for side in (-1, 1):
        middle = at + V((.0735, side * .0315, .016))
        # Eyes half as big again as life, so that they can be read from across a room.
        far = lambda spot: Vector(spot) * 1.5
        ball(white, middle, (.0205, .0215, .0215), parent)
        ball(dark, middle + far((.0088, side * .001, .0005)), (.0095, .0115, .0115), parent)
        ball(pupil, middle + far((.0126, side * .001, .0005)), (.0052, .0062, .0062), parent)
        # Lids above and below, and an ear.
        lid = sweep(flesh, [(middle + far((.004, side * .017, .002 - .004 * brow)), .003, .003), (middle + far((.0135, side * .008, .0095)), .0042, .004),
                            (middle + far((.0135, -side * .006, .0085 - .003 * brow)), .0042, .004), (middle + far((.006, -side * .015, .001)), .003, .003)], (1, 0, 0), 10, parent)
        sweep(flesh, [(middle + far((.004, side * .016, -.003)), .0025, .0025), (middle + far((.012, side * .002, -.0105)), .0034, .003),
                      (middle + far((.006, -side * .015, -.002)), .0025, .0025)], (1, 0, 0), 10, parent)
        ball(flesh, at + Vector((-.008, side * .078 * wide, -.004)), (.019, .008, .031), parent, turn=(0, -12, side * 14), detail=3)
    if shout:
        ball(plain("mouth", (.05, .008, .008), .5), at + V((.082, 0, -.049)), (.016, .02, .012 * shout + .002), parent)


def brows(material, at, parent, brow, seed=0, heavy=1.0):
    chance = random.Random(seed)
    roots = []
    for side in (-1, 1):
        for _ in range(int(150 * heavy)):
            t = chance.random()
            y = .009 + .038 * t
            z = .043 + .007 * math.sin(t * 2.6) - brow * .013 * (1 - t) + chance.gauss(0, .0022)
            x = .103 - .75 * y * y / .078 - .01 * t
            roots.append((V(at) + V((x, side * y, z)), (.35, side * .9, .15)))
    strands(material, roots, .015 * heavy, .0014, seed=seed, parent=parent, cuts=2)


# --- the legion --------------------------------------------------------------

def skirt(material, waist, hem, size, parent, legs, folds=11, seed=0, trim=None, flare=1.35):
    """A tunic below the belt, in folds, pushed out by the legs under it."""
    def make(low, high, out, name):
        mesh = bmesh.new()
        rings = []
        for r in range(15):
            u = low + (high - low) * r / 14
            z = waist + (hem - waist) * u
            ring_ = []
            for k in range(120):
                turn = math.tau * k / 120
                c, s = math.cos(turn), math.sin(turn)
                grow = 1 + (flare - 1) * u ** 1.2
                wave = .5 * math.sin(turn * folds + seed) + .5 * math.sin(turn * (folds * .63) + 1.7 + seed)
                fold = 1 + .1 * u * wave
                x, y = c * size[0] * grow * fold, s * size[1] * grow * fold
                for shift, side in legs:
                    near = max(0, 1 - abs(s - side * .55))
                    x += shift * u * near * (1 if shift * c > 0 else .35)
                ring_.append(mesh.verts.new((x * out, y * out, z - .012 * u * wave)))
            rings.append(ring_)
        for a, b in zip(rings, rings[1:]):
            for k in range(120):
                mesh.faces.new((a[k], a[(k + 1) % 120], b[(k + 1) % 120], b[k]))
        return thick(put(mesh, material if name == "cloth" else trim, smooth=True, parent=parent), .008)
    make(0, 1, 1, "cloth")
    if trim:
        make(.9, .97, 1.012, "trim")


def lorica(parent, chest, waist_z, size):
    """Banded steel: hoops round the body, plates on the chest and four bands on each shoulder."""
    steel, brass, hide = STEEL(), BRASS(), leather("strap", rgb(0x5a3218))
    wide, deep = size
    for k in range(6):
        z = waist_z + .052 * k
        grow = 1 + .035 * k
        band = sweep(steel, [((0, 0, z - .008), wide * grow * 1.045, deep * grow * 1.045), ((0, 0, z + .024), wide * grow * 1.035, deep * grow * 1.035),
                             ((0, 0, z + .056), wide * grow * .985, deep * grow * .985)], sides=56, steps=3, close=False, parent=parent)
        thick(band, .006, .002)
        for side in (-1, 1):
            x = deep * grow * 1.05
            box(brass, (x, side * .032, z + .022), (.012, .026, .018), bevel=.004, parent=parent)
        tube(hide, (deep * grow * 1.06, -.03, z + .022), (deep * grow * 1.06, .03, z + .022), .0035, sides=8, parent=parent)
    top = waist_z + .312
    plate = sweep(steel, [((0, 0, top - .01), wide * 1.2, deep * 1.2), ((0, 0, top + .06), wide * 1.16, deep * 1.16), ((-.005, 0, top + .13), wide * .86, deep * .92),
                          ((-.008, 0, top + .165), wide * .5, deep * .68)], sides=56, close=False, parent=parent)
    thick(plate, .006, .002)
    for side in (-1, 1):
        for y, z in ((.05, top + .1), (.05, top + .02), (.13, top + .05)):
            ball(brass, (deep * (1.21 - .9 * (y / wide) ** 2 * .42) - (.03 if z > top + .08 else 0), side * y, z), (.008, .012, .012), parent, detail=2)
    for side in (-1, 1):
        middle = V((-.004, side * (wide + .012), top + .1))
        for k in range(5):
            lean = math.radians(8 + 17 * k)
            radius = .105 + .008 * k
            out = V((0, side * math.sin(lean), math.cos(lean)))
            across = V((0, side * math.cos(lean), -math.sin(lean)))
            mesh = bmesh.new()
            rows = []
            for j in range(17):
                a = math.radians(-104 + 208 * j / 16)
                up = out * math.cos(a) + V((1, 0, 0)) * math.sin(a) * 1.12
                spot = middle + across * (.026 + .018 * k) - V((0, 0, .055))
                rows.append([mesh.verts.new(spot + up * radius + across * s) for s in (-.026, .0, .026)])
            for a, b in zip(rows, rows[1:]):
                for j in range(2):
                    mesh.faces.new((a[j], a[j + 1], b[j + 1], b[j]))
            thick(put(mesh, steel, smooth=True, parent=parent), .006, .002)
            for a in (-52, 0, 52):
                up = out * math.cos(math.radians(a)) + V((1, 0, 0)) * math.sin(math.radians(a)) * 1.12
                ball(brass, middle + across * (.03 + .018 * k) - V((0, 0, .055)) + up * (radius + .003), (.006, .006, .006), parent, detail=2)


def helmet(at, parent):
    steel, brass = STEEL(), BRASS()
    at = V(at)
    # The bowl, with a brow and a flared guard for the neck.
    mesh = bmesh.new()
    rows = []
    for r in range(20):
        u = r / 19
        ring_ = []
        for k in range(64):
            turn = math.tau * k / 64
            back = max(0, -math.cos(turn))
            low = -.004 - .058 * back ** 1.5
            tilt = u * math.pi / 2
            z = low * (1 - u) + math.sin(tilt) * .15
            spread = math.cos(tilt) ** .8 * (1 + .34 * back ** 3 * max(0, 1 - u * 6))
            ring_.append(mesh.verts.new(at + V((math.cos(turn) * .118 * spread - .004, math.sin(turn) * .1 * spread, .028 + z))))
        rows.append(ring_)
    for a, b in zip(rows, rows[1:]):
        for k in range(64):
            mesh.faces.new((a[k], a[(k + 1) % 64], b[(k + 1) % 64], b[k]))
    thick(put(mesh, steel, smooth=True, parent=parent), .006, .002)
    ring(brass, at + V((-.004, 0, .034)), (0, .104, 0), (.123, 0, 0), .0075, parent, .56, -.28)
    sweep(steel, [(at + V((.114, -.07, .04)), .004, .006), (at + V((.144, -.035, .05)), .005, .02), (at + V((.15, 0, .052)), .005, .024),
                  (at + V((.144, .035, .05)), .005, .02), (at + V((.114, .07, .04)), .004, .006)], (1, 0, .25), 14, parent)
    # Cheek guards, hinged in brass.
    for side in (-1, 1):
        mesh = bmesh.new()
        rows = []
        for z, front, back in ((.028, .052, -.028), (.0, .044, -.034), (-.03, .062, -.026), (-.058, .07, -.004), (-.084, .078, .03), (-.1, .07, .052)):
            row = []
            for j in range(7):
                x = back + (front - back) * j / 6
                y = .094 - .034 * max(0, -z / .1) ** 1.3 - .2 * max(0, x) ** 1.4
                row.append(mesh.verts.new(at + V((x, side * y, z))))
            rows.append(row)
        for a, b in zip(rows, rows[1:]):
            for j in range(6):
                mesh.faces.new((a[j], a[j + 1], b[j + 1], b[j]))
        thick(put(mesh, steel, smooth=True, parent=parent), .005, .002)
        for x, z in ((.012, .02), (.03, -.05), (.052, -.082)):
            ball(brass, at + V((x, side * (.098 - .034 * max(0, -z / .1) ** 1.3 - .2 * x ** 1.4), z)), (.007, .004, .007), parent, detail=2)
    # The crest: a box of brass and a brush of scarlet horsehair.
    roots, holder = [], []
    chance = random.Random(5)
    for k in range(2600):
        a = math.radians(chance.uniform(-52, 62))
        out = V((-math.sin(a), 0, math.cos(a)))
        root = at + V((-.004, 0, .03)) + V((out.x * .124, 0, out.z * .156))
        roots.append((root + V((0, chance.uniform(-.014, .014), 0)), out + V((0, chance.gauss(0, .1), 0))))
    strands(hair("horsehair", rgb(0x7a0c10), rgb(0xe8302a)), roots, .098, .0028, curl=.03, seed=2, parent=parent)
    for k in range(13):
        a = math.radians(-54 + 118 * k / 12)
        out = V((-math.sin(a), 0, math.cos(a)))
        holder.append((at + V((-.004, 0, .03)) + V((out.x * .124, 0, out.z * .158)), .018, .009))
    sweep(brass, holder, (0, 0, 1), 12, parent)


def scutum(at, turn, parent, tilt=0):
    """The curved shield, with wings and lightning in gold."""
    import bpy as _bpy
    hub = _bpy.data.objects.new("shield", None)
    _bpy.context.scene.collection.objects.link(hub)
    hub.parent = parent
    hub.location = at
    hub.rotation_euler = (0, math.radians(tilt), math.radians(turn))
    red, gold, brass = plain("shieldred", rgb(0xb01a18), .34, grain=.3, coat=.5), plain("gilt", rgb(0xf0b030), .32, .75, .2), BRASS()
    bulge, half, tall = .42, .33, .5

    def on(u, v, lift=0.0):
        a = u * half / bulge
        return V(((bulge + lift) * math.cos(a) - bulge, (bulge + lift) * math.sin(a), v * tall))

    def patch(material, outline, lift, deep=.004):
        """A flat shape laid on the curve."""
        mesh = bmesh.new()
        mesh.faces.new([mesh.verts.new((0, u, v)) for u, v in outline])
        bmesh.ops.triangulate(mesh, faces=mesh.faces)
        bmesh.ops.subdivide_edges(mesh, edges=mesh.edges, cuts=5, use_grid_fill=True)
        for vert in mesh.verts:
            vert.co = on(vert.co.y, vert.co.z, lift)
        return thick(put(mesh, material, smooth=True, parent=hub), deep)

    grid = bmesh.new()
    rows = [[grid.verts.new(on(-1 + 2 * k / 24, -1 + 2 * j / 24)) for k in range(25)] for j in range(25)]
    for a, b in zip(rows, rows[1:]):
        for k in range(24):
            grid.faces.new((a[k], a[k + 1], b[k + 1], b[k]))
    thick(put(grid, red, smooth=True, parent=hub), .016)
    edge = [on(-1 + 2 * k / 16, 1) for k in range(17)] + [on(1, 1 - 2 * k / 16) for k in range(1, 17)]
    edge += [on(1 - 2 * k / 16, -1) for k in range(1, 17)] + [on(-1, -1 + 2 * k / 16) for k in range(1, 16)]
    for a, b in zip(edge, edge[1:] + edge[:1]):
        tube(brass, a, b, .0125, sides=10, parent=hub)
    for side in (-1, 1):
        for up in (-1, 1):
            # A wing of four feathers in each quarter, and a bolt between them.
            for f in range(4):
                a, b = .22 + .02 * f, .84 - .1 * f
                v0, v1 = .1 + .13 * f, .3 + .17 * f
                patch(gold, [(side * a, up * v0), (side * b, up * v1), (side * (b + .02), up * (v1 + .07)), (side * (a - .02), up * (v0 + .09))], .011)
        patch(gold, [(side * .3, -.03), (side * .55, .045), (side * .55, .005), (side * .92, .03), (side * .62, -.05), (side * .62, -.012)], .011)
    for up in (-1, 1):
        patch(gold, [(-.045, up * .3), (.06, up * .55), (.005, up * .55), (.06, up * .92), (-.07, up * .6), (-.01, up * .6)], .011)
    ring(gold, on(0, 0, .012), (0, .105, 0), (0, 0, .105), .006, hub)
    ball(brass, on(0, 0, .004), (.055, .078, .078), hub)
    ring(brass, on(0, 0, .012), (0, .082, 0), (0, 0, .082), .008, hub)
    return hub


def roman(parent, pose):
    """One soldier of the legion. See POSES for what a pose holds."""
    flesh = skin(rgb(0xd9a07a))
    bob, lean = pose.get("bob", 0), pose.get("lean", 2)
    body = bpy.data.objects.new("body", None)
    bpy.context.scene.collection.objects.link(body)
    body.parent = parent
    body.location = (0, 0, bob)
    hip_z = .93
    lifts = []
    for side, key in ((-1, "right"), (1, "left")):
        thigh, knee, tip = pose[key + "_leg"]
        joint, ankle, _ = leg(flesh, (0, side * .1, hip_z), thigh, knee, body)
        foot(flesh, ankle, tip, body)
        lifts.append((joint.x * .8, side))
    top = bpy.data.objects.new("top", None)
    bpy.context.scene.collection.objects.link(top)
    top.parent = body
    top.rotation_euler = (0, math.radians(lean), math.radians(pose.get("twist", 0)))
    skirt(SCARLET(), 1.0, .6, (.15, .185), body, lifts, seed=1, trim=plain("trim", rgb(0xe8b440), .6))
    sweep(SCARLET(), [((0, 0, .96), .18, .14), ((0, 0, 1.2), .19, .145), ((0, 0, 1.42), .19, .13), ((0, 0, 1.5), .08, .075)], parent=top)
    lorica(top, 0, 1.03, (.175, .135))
    # The belt and its studded apron.
    hide, brass = leather("strap", rgb(0x5a3218)), BRASS()
    sweep(hide, [((0, 0, .985), .19, .152), ((0, 0, 1.03), .19, .152)], sides=48, parent=top, steps=2)
    for k in range(16):
        a = math.tau * k / 16
        box(brass, (.155 * math.cos(a), .193 * math.sin(a), 1.008), (.012, .03, .032), turn=(0, 0, math.degrees(math.atan2(math.sin(a) * .155, math.cos(a) * .193))), bevel=.004, parent=top)
    push = max(0, *(s for s, _ in lifts))
    for k in range(5):
        y = (k - 2) * .034
        long = [((.165, y, .98), .014, .004), ((.19 + push * .3, y, .85), .014, .004), ((.2 + push * .55, y, .72), .013, .004)]
        sweep(hide, long, (1, 0, .1), 8, body)
        for j in range(5):
            t = j / 4
            ball(brass, (.176 + t * (.03 + push * .5), y, .95 - .22 * t), (.006, .009, .009), body, detail=2)
    # A sword at his side.
    tube(leather("scabbard", rgb(0x7a1c18)), (.0, -.215, .98), (-.1, -.235, .55), .026, .02, 14, top)
    for t in (.0, .3, .92):
        ring(brass, V((.0, -.215, .98)).lerp(V((-.1, -.235, .55)), t), (0, .024, 0), (.026, 0, .005), .006, top)
    tube(WOOD(), (.012, -.213, 1.0), (.04, -.208, 1.11), .014, .014, 14, top)
    ball(WOOD(), (.044, -.207, 1.13), (.026, .026, .026), top)
    # A scarf, the neck and the head.
    sweep(flesh, [((-.005, 0, 1.42), .064, .064), ((0, 0, 1.5), .054, .058), ((.01, 0, 1.58), .052, .056)], parent=top)
    scarf = cloth("scarf", rgb(0xc98a3a))
    for k in range(3):
        ring(scarf, (.008, 0, 1.475 + .018 * k), (0, .082 - .009 * k, 0), (.088 - .008 * k, 0, -.012), .02, top)
    face = V((.025, 0, 1.7))
    crown = bpy.data.objects.new("crown", None)
    bpy.context.scene.collection.objects.link(crown)
    crown.parent = top
    crown.location = face
    crown.scale = (HEAD,) * 3
    crown.rotation_euler = (0, math.radians(pose.get("nod", 0) - lean), math.radians(pose.get("look", -16)))
    head(flesh, (0, 0, 0), crown, pose.get("brow", .25), shout=pose.get("shout", 0))
    brows(hair("brown", rgb(0x2c1a0e), rgb(0x54341c)), (0, 0, 0), crown, pose.get("brow", .25))
    if not pose.get("shout"):
        # A small, brave smile.
        smile = [((.0985 - 9 * y * y, y, -.052 + 7 * y * y), .0022, .003) for y in (-.026, -.014, 0, .014, .026)]
        sweep(plain("lips", rgb(0x7a3024), .5), smile, (1, 0, 0), 10, crown)
    helmet((0, 0, .012), crown)
    # The right arm has a javelin, and the left the shield.
    swing, elbow = pose["right_arm"]
    _, wrist = arm(flesh, (0, -.235, 1.42), swing, elbow, top, -7, cover=SCARLET())
    shaft = V(pose.get("shaft", (-.06, -.26, 1))).normalized()
    fist(flesh, wrist, shaft, top)
    grip = wrist + V((.035, 0, 0))
    wood, iron = WOOD(), IRON()
    tube(wood, grip - shaft * pose.get("below", .75), grip + shaft * .55, .0145, .0145, 14, top)
    tube(iron, grip + shaft * .5, grip + shaft * .62, .022, .012, 14, top)
    tube(iron, grip + shaft * .6, grip + shaft * 1.0, .0065, .0055, 10, top)
    tube(STEEL(), grip + shaft * 1.0, grip + shaft * 1.1, .016, .001, 4, top)
    swing, elbow = pose["left_arm"]
    arm(flesh, (0, .235, 1.42), swing, elbow, top, 9, cover=SCARLET())
    scutum(V(pose.get("shield", (.33, .2, 1.0))) + V((.07, 0, 0)), pose.get("shield_turn", -6), top, pose.get("shield_tilt", 3))


# --- the barbarians ----------------------------------------------------------

KINDS = [
    dict(size=(1.0, 1.0), tone=0xdba080, dark=0x7a2c0c, light=0xf08a34, trousers=(0x35606a, 0x1c3440, 0xe0b048), shirt=0x7a6a3a, beard=.3, nose=1.25, horn=True),
    dict(size=(1.12, 1.18), tone=0xe0ac8c, dark=0x9a6a24, light=0xf6d67a, trousers=(0x7a2f2a, 0x3a1614, 0xe8d8a0), shirt=0x4a5a34, beard=.22, nose=1.0, horn=True),
    dict(size=(.93, 1.05), tone=0xcc9070, dark=0x22120a, light=0x6a4024, trousers=(0x4c6a34, 0x24361c, 0xe09040), shirt=0x5a3f5a, beard=.36, nose=1.45, horn=False),
]


def fur(material, parent, belly, seed=0):
    """A pelt over the shoulders and down the back."""
    chance = random.Random(seed)
    roots = []
    while len(roots) < 6200:
        turn, u = chance.uniform(-math.pi, math.pi), chance.random()
        ahead = math.cos(turn)
        # Open at the front below the collar.
        if ahead > .45 and u > .26 + .1 * chance.random():
            continue
        z = 1.57 - .62 * u
        wide = .1 + (.31 * belly - .02) * min(1, (u * 3.6) ** .7)
        deep = .09 + (.21 * belly - .02) * min(1, (u * 3.2) ** .7)
        at = V((ahead * deep, math.sin(turn) * wide, z))
        roots.append((at, V((ahead * .7, math.sin(turn) * .7, -.9 + .5 * (u < .15)))))
    strands(material, roots, .1, .005, droop=.3, curl=.16, seed=seed, parent=parent)


def beard(material, at, parent, long, seed=0):
    chance = random.Random(seed)
    roots = []
    for _ in range(3000):
        turn = chance.uniform(-1.45, 1.45)
        u = chance.random()
        z = -.034 - .07 * u
        if abs(turn) < .34 and u < .3:
            continue
        x = math.cos(turn) * (.094 - .02 * u) + .006
        y = math.sin(turn) * (.076 - .022 * u)
        roots.append((V(at) + V((x, y, z)), V((math.cos(turn) * .8, math.sin(turn) * .55, -1.0))))
    strands(material, roots, long, .0032, droop=.38, curl=.1, seed=seed, parent=parent, cuts=5)
    lip = []
    for _ in range(620):
        side, t = chance.choice((-1, 1)), chance.random()
        lip.append((V(at) + V((.108 - .02 * t, side * .045 * t, -.036 - .012 * t)), V((.45, side * 1.0, -.45))))
    strands(material, lip, .085, .003, droop=.3, curl=.07, seed=seed + 1, parent=parent, cuts=4)


def cap(at, parent, horned, seed=0):
    """An iron helmet with bronze bands, and horns on most."""
    iron, brass, at = IRON(), BRASS(), V(at)
    mesh = bmesh.new()
    rows = []
    for r in range(18):
        a = r / 17 * math.pi / 2
        rows.append([mesh.verts.new(at + V((math.cos(math.tau * k / 56) * .121 * math.cos(a) ** .75 - .004,
                                            math.sin(math.tau * k / 56) * .1 * math.cos(a) ** .75, .03 + .148 * math.sin(a)))) for k in range(56)])
    for a, b in zip(rows, rows[1:]):
        for k in range(56):
            mesh.faces.new((a[k], a[(k + 1) % 56], b[(k + 1) % 56], b[k]))
    thick(put(mesh, iron, smooth=True, parent=parent), .007)
    ring(brass, at + V((-.004, 0, .034)), (0, .105, 0), (.126, 0, 0), .0125, parent)
    for across in (0, 1):
        band = []
        for k in range(15):
            a = math.pi * k / 14
            out = V((math.cos(a) * .126, 0, 0)) if not across else V((0, math.cos(a) * .105, 0))
            band.append((at + V((-.004, 0, .032)) + out + V((0, 0, math.sin(a) * .154)), .014, .005))
        sweep(brass, band, (0, 1, 0) if not across else (1, 0, 0), 12, parent, steps=3)
    for k in range(18):
        a = math.tau * k / 18
        ball(iron, at + V((math.cos(a) * .137 - .004, math.sin(a) * .116, .034)), (.006, .006, .006), parent, detail=2)
    sweep(brass, [(at + V((.128, 0, .045)), .012, .006), (at + V((.136, 0, .01)), .011, .006), (at + V((.139, 0, -.006)), .015, .006)], (1, 0, 0), 12, parent)
    ball(brass, at + V((-.004, 0, .19)), (.018, .018, .022), parent)
    if horned:
        def make(p):
            split = p.node("SeparateXYZ")
            p.links.new(p.where, split.inputs[0])
            p.colour(p.ramp(split.outputs["Z"], (.08, rgb(0xf0e2c0)), (.3, rgb(0x4a3420)))).set(Roughness=.35)
            p.bumps((p.noise(30, 5, stretch=(1, 1, 5)), .4, .004))
        bone = paint("horn", make)
        for side in (-1, 1):
            sweep(bone, [(at + V((0, side * .092, .085)), .034, .034), (at + V((.004, side * .155, .1)), .031, .031), (at + V((.012, side * .205, .15)), .024, .024),
                         (at + V((.022, side * .222, .22)), .014, .014), (at + V((.034, side * .208, .285)), .003, .003)], (1, 0, 0), 20, parent,
                  shape=lambda turn, u: 1 + .03 * math.sin(u * 46))
            ring(brass, at + V((.001, side * .108, .088)), (.036, 0, 0), (0, side * .01, .036), .008, parent)


def fork(at, shaft, parent, long=.9):
    """A dinner fork as long as a spear."""
    wood, iron = WOOD(), STEEL()
    shaft = V(shaft).normalized()
    at = V(at)
    tube(wood, at - shaft * .62, at + shaft * (long - .42), .017, .015, 14, parent)
    neck = at + shaft * (long - .42)
    tube(BRASS(), neck - shaft * .03, neck + shaft * .05, .021, .017, 14, parent)
    side = shaft.cross(V((1, 0, 0))).normalized()
    ahead = side.cross(shaft)
    sweep(iron, [(neck, .009, .009), (neck + shaft * .1, .012, .008), (neck + shaft * .16, .05, .008), (neck + shaft * .2, .062, .008), (neck + shaft * .225, .062, .008)], ahead, 16, parent)
    for k in range(4):
        y = (k - 1.5) * .037
        root = neck + shaft * .215 + side * y
        sweep(iron, [(root, .0105, .008), (root + shaft * .1 + ahead * .008, .009, .007), (root + shaft * .2, .0022, .0022)], ahead, 10, parent)


def barbarian(parent, pose, kind):
    look = KINDS[kind]
    tall, bulk = look["size"]
    flesh = skin(rgb(look["tone"]))
    shag = hair(f"shag{kind}", rgb(look["dark"]), rgb(look["light"]))
    whole = bpy.data.objects.new("whole", None)
    bpy.context.scene.collection.objects.link(whole)
    whole.parent = parent
    whole.scale = (tall, tall, tall)
    body = bpy.data.objects.new("body", None)
    bpy.context.scene.collection.objects.link(body)
    body.parent = whole
    body.location = (0, 0, pose.get("bob", 0))
    trousers = plaid(f"plaid{kind}", *(rgb(c) for c in look["trousers"]))
    boot, wrap = leather("boot", rgb(0x6a4424)), cloth("wrap", rgb(0xb8a070))
    lifts = []
    for side, key in ((-1, "right"), (1, "left")):
        thigh, knee, tip = pose[key + "_leg"]
        joint, ankle, _ = leg(flesh, (0, side * .115 * bulk, .93), thigh, knee, body, 1.22 * bulk ** .5, trousers)
        foot(flesh, ankle, tip, body, boot, 1.35)
        for k in range(6):
            t = .5 + .1 * k
            at = joint.lerp(ankle, t)
            r = .066 - .02 * (t - .5) * 2
            ring(wrap if k % 2 else boot, at, (0, r, 0), (r, 0, .02 * (-1) ** k), .013, body)
        lifts.append((joint.x * .7, side))
    top = bpy.data.objects.new("top", None)
    bpy.context.scene.collection.objects.link(top)
    top.parent = body
    top.rotation_euler = (0, math.radians(pose.get("lean", 6)), math.radians(pose.get("twist", 0)))
    shirt = cloth(f"shirt{kind}", rgb(look["shirt"]))
    skirt(shirt, .98, .68, (.2 * bulk, .245 * bulk), body, lifts, 9, kind, plain("edging", rgb(0xd8a848), .7), 1.22)
    sweep(shirt, [((0, 0, .94), .235 * bulk, .19 * bulk), ((.025 * bulk, 0, 1.08), .215 * bulk, .2 * bulk), ((.01, 0, 1.28), .22 * bulk ** .6, .165 * bulk),
                  ((0, 0, 1.43), .19 * bulk ** .5, .125), ((0, 0, 1.5), .08, .08)], parent=top)
    fur(hair("pelt", rgb(0x2a1a10), rgb(0x9a7048)), top, bulk ** .5, kind)
    hide, brass = leather("belt", rgb(0x4a2a16)), BRASS()
    sweep(hide, [((.008, 0, .96), .238 * bulk, .2 * bulk), ((.012, 0, 1.03), .232 * bulk, .205 * bulk)], sides=48, parent=top, steps=2)
    buckle = .035 + .195 * bulk
    turned_ = ball(brass, (buckle, 0, .995), (.014, .052, .052), top)
    ring(brass, (buckle + .006, 0, .995), (0, .036, 0), (0, 0, .036), .007, top)
    ball(plain("garnet", rgb(0xa01020), .08, coat=1.0), (buckle + .013, 0, .995), (.009, .016, .016), top)
    # A strap across the chest, and a bone or two on a string.
    ring(hide, (.012, 0, 1.23), (0, .2 * bulk ** .6, .15), (.18 * bulk, 0, .0), .014, top)
    for k in range(7):
        a = math.radians(-54 + 18 * k)
        at = V((.03 + .16 * bulk * math.cos(a) * .98, .13 * math.sin(a), 1.4 - .1 * math.cos(a)))
        sweep(plain("tooth", rgb(0xf2e6c8), .4), [(at, .009, .009), (at + V((.012, 0, -.022)), .007, .007), (at + V((.01, 0, -.045)), .001, .001)], (0, 1, 0), 10, top)
    sweep(flesh, [((-.005, 0, 1.42), .078, .076), ((.01, 0, 1.52), .066, .068), ((.03, 0, 1.6), .06, .062)], parent=top)
    crown = bpy.data.objects.new("crown", None)
    bpy.context.scene.collection.objects.link(crown)
    crown.parent = top
    crown.location = (.06, 0, 1.72)
    crown.scale = (HEAD * 1.1,) * 3
    crown.rotation_euler = (0, math.radians(pose.get("nod", 2) - pose.get("lean", 6)), math.radians(pose.get("look", -16)))
    brow = pose.get("brow", 1.0)
    head(flesh, (0, 0, 0), crown, brow, look["nose"] * 1.25, 1.12, pose.get("shout", 0), 0x3a6a8a)
    brows(shag, (0, 0, 0), crown, brow, kind, 2.0)
    beard(shag, (0, 0, 0), crown, look["beard"], kind)
    chance = random.Random(kind)
    mane = []
    for _ in range(2200):
        turn = chance.uniform(1.75, math.tau - 1.75)
        mane.append((V((math.cos(turn) * .1, math.sin(turn) * .084, chance.uniform(-.05, .045))), V((math.cos(turn) * .6, math.sin(turn) * .6, -1))))
    strands(shag, mane, .24, .0035, droop=.35, curl=.1, seed=kind, parent=crown, cuts=4)
    cap((0, 0, .026), crown, look["horn"], kind)
    # Big bare arms with a cuff at each wrist: one shakes a fork.
    for side, key in ((-1, "right_arm"), (1, "left_arm")):
        swing, elbow = pose[key]
        joint, wrist = arm(flesh, (0, side * .25 * bulk ** .6, 1.4), swing, elbow, top, side * 12, 1.28)
        way = (wrist - joint).normalized()
        cross = way.cross(V((0, 1, 0))).normalized()
        for k in range(3):
            ring(hide if k != 1 else brass, wrist - way * (.03 + .024 * k), (0, .044, 0), cross * .046, .012, top)
        shaft = V(pose.get("shaft", (.12, 0, 1))) if side < 0 else V((0, .3, 1))
        fist(flesh, wrist, shaft, top, 1.6)
        if side < 0:
            fork(wrist + V((.045, 0, 0)), shaft, top)


# --- poses -------------------------------------------------------------------

def stride(t, reach, lift):
    """A leg at a moment of a walk: the thigh, the knee and the tip of the foot."""
    a = math.tau * t
    thigh = reach * math.sin(a) + 4
    swing = max(0, math.cos(a))
    knee = 6 + lift * swing ** 1.4 + 6 * max(0, -math.sin(a))
    tip = thigh - knee + 26 * max(0, -math.sin(a)) * (1 - swing) - 8 * max(0, math.sin(a)) * (1 - swing)
    # A sole on the ground lies flat; one in the air follows its shin.
    return thigh, knee, (max(0, -math.sin(a)) * 24) if swing < .3 else -(thigh - knee) * .7


def drop(*legs):
    """How far the hips sink so that the lower foot meets the ground."""
    low = min(-(.43 * math.cos(math.radians(t)) + .42 * math.cos(math.radians(t - k))) for t, k, _ in legs)
    return -low - .85


WALK = 8


def roman_pose(what, k=0):
    if what == "walk":
        t = k / WALK
        left, right = stride(t, 25, 46), stride(t + .5, 25, 46)
        a = math.tau * t
        return dict(left_leg=left, right_leg=right, bob=drop(left, right), lean=4, twist=5 * math.sin(a),
                    right_arm=(18 + 8 * math.sin(a), 62), left_arm=(22, 68), shield=(.34, .22, 1.02 + .015 * math.cos(2 * a)))
    if what == "cheer":
        up = (150, 158, 150)[k]
        legs = dict(left_leg=(8, 12, 0), right_leg=(-6, 8, 6))
        return dict(**legs, bob=drop(*legs.values()) + (.0, .07, .02)[k], right_arm=(up, 22), left_arm=(38, 60), shaft=(.15, -.1, 1), below=.5,
                    shield=(.36, .28, 1.08), shield_turn=8, shout=.8, brow=-.6, nod=-8)
    legs = dict(left_leg=(7, 6, 0), right_leg=(-5, 3, 2))
    return dict(**legs, bob=drop(*legs.values()), lean=0, right_arm=(14, 66), left_arm=(20, 70), shield=(.33, .2, .97))


def barbarian_pose(what, k=0):
    if what == "walk":
        t = k / WALK
        left, right = stride(t, 29, 52), stride(t + .5, 29, 52)
        a = math.tau * t
        return dict(left_leg=left, right_leg=right, bob=drop(left, right), lean=13, twist=9 * math.sin(a), nod=0,
                    right_arm=(26 + 10 * math.sin(a), 74), left_arm=(-20 * math.sin(a), 42), shaft=(.12, -.42, 1), brow=1.1)
    if what == "rage":
        legs = dict(left_leg=(16, 22, 0), right_leg=(-12, 12, 8))
        return dict(**legs, bob=drop(*legs.values()), lean=(2, 8, 5)[k], right_arm=((132, 150, 140)[k], (38, 20, 28)[k]), left_arm=((74, 96, 86)[k], 62),
                    shaft=((.1, 0, 1), (.42, 0, 1), (.26, 0, 1))[k], shout=1.0, brow=1.5, nod=-6)
    legs = dict(left_leg=(12, 14, 0), right_leg=(-9, 10, 6))
    return dict(**legs, bob=drop(*legs.values()), lean=7, right_arm=(20, 80), left_arm=(12, 58), shaft=(-.08, -.42, 1), brow=1.0)
