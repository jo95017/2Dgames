"""The six countries: sky, landmark, cliffs, plants and water."""

import math
import random

import bmesh
import bpy
from mathutils import Vector, noise

from kit import (BANK, EYE, Paint, box, copy, hidden, log, paint, place, plain, prism, put, rgb,
                 stone, sun, tube, turned)

NEAR, FAR = place(490, 0)[0], place(950, 0)[0]
WATER = place(0, 424)[1]


# --- the sky -----------------------------------------------------------------

def sky(scene, top, low, cloud=.5, light=(1, 1, 1), dark=(.45, .5, .6), strength=1.0, seed=0.0,
        spread=1.0):
    """A painted dome: a blend from the horizon up, with billows of cloud over it."""
    world = bpy.data.worlds.new("sky")
    scene.world = world
    tree = world.node_tree
    nodes, links = tree.nodes, tree.links
    p = Paint.__new__(Paint)
    p.nodes, p.links = nodes, links
    back = next(n for n in nodes if n.type == "BACKGROUND")
    back.inputs["Strength"].default_value = strength

    way = nodes.new("ShaderNodeTexCoord").outputs["Generated"]
    split = nodes.new("ShaderNodeSeparateXYZ")
    links.new(way, split.inputs[0])
    p.where = way
    height = split.outputs["Z"]
    # The picture shows only the lowest few degrees, so the blend is steep there.
    base = p.ramp(height, (0, low), (.045, tuple((a + b) / 2 for a, b in zip(top, low))), (.13, top))

    mapping = nodes.new("ShaderNodeMapping")
    mapping.inputs["Scale"].default_value = (1, 1, 2.6)
    mapping.inputs["Location"].default_value = (seed, seed * .7, 0)
    links.new(way, mapping.inputs["Vector"])
    p.where = mapping.outputs["Vector"]
    billow = p.noise(9 * spread, 12, .58, warp=.35)
    lit = p.noise(9 * spread, 12, .58, stretch=None, warp=.35)
    cover = p.ramp(billow, (.62 - .22 * cloud, (0, 0, 0)), (.78 - .2 * cloud, (1, 1, 1)))
    shade = p.ramp(lit, (.5, light), (.82, dark))
    links.new(p.blend(base, shade, cover), back.inputs["Color"])


def haze(colour, amount, near=6, far=90):
    """Distance pales everything: a sheet of thin air every so often."""
    for k in range(6):
        y = near + (far - near) * (k / 5) ** 1.6
        def make(p):
            clear = p.node("BsdfTransparent")
            glow = p.node("Emission")
            glow.inputs["Color"].default_value = (*colour, 1)
            split = p.node("SeparateXYZ")
            p.links.new(p.where, split.inputs[0])
            level = p.node("MapRange")
            level.inputs["From Min"].default_value = WATER
            level.inputs["From Max"].default_value = 4 + y * .12
            p.links.new(split.outputs["Z"], level.inputs["Value"])
            # It thickens gently from the water up, so that no sheet shows its foot.
            fall = p.ramp(level.outputs[0], (0, (0, 0, 0)), (.3, (amount,) * 3), (1, (0, 0, 0)))
            mix = p.node("MixShader")
            p.links.new(fall, mix.inputs[0])
            p.links.new(clear.outputs[0], mix.inputs[1])
            p.links.new(glow.outputs[0], mix.inputs[2])
            out = next(n for n in p.nodes if n.type == "OUTPUT_MATERIAL")
            p.links.new(mix.outputs[0], out.inputs["Surface"])
        mesh = bmesh.new()
        wide = 30 + y * 2
        mesh.faces.new([mesh.verts.new(c) for c in
                        ((-wide, y, -3), (wide, y, -3), (wide, y, 40), (-wide, y, 40))])
        sheet = put(mesh, paint(f"haze{k}", make))
        for ray in ("diffuse", "glossy", "transmission", "volume_scatter", "shadow"):
            setattr(sheet, "visible_" + ray, False)


# --- plants ------------------------------------------------------------------

def leaves(name, light, dark, rough=.6):
    def make(p):
        p.colour(p.ramp(p.noise(2.5, 4), (.3, dark), (.7, light))).set(Roughness=rough)
        p.shader.inputs["Subsurface Weight"].default_value = .25
        p.shader.inputs["Subsurface Radius"].default_value = (.05, .08, .02)
    return paint(name, make)


def tuft(material, blades=26, tall=.16, seed=0, flower=None):
    """A clump of grass."""
    chance = random.Random(seed)
    mesh = bmesh.new()
    for _ in range(blades):
        x, y = chance.gauss(0, .06), chance.gauss(0, .06)
        turn = chance.uniform(0, math.tau)
        lean = Vector((math.cos(turn), math.sin(turn), 0)) * chance.uniform(.01, .09)
        high = tall * chance.uniform(.5, 1.1)
        side = Vector((-math.sin(turn), math.cos(turn), 0)) * .006
        root, middle = Vector((x, y, -.01)), Vector((x, y, high * .55)) + lean * .35
        tip = Vector((x, y, high)) + lean
        a, b, c, d = (mesh.verts.new(v) for v in (root - side, root + side, middle + side * .8,
                                                  middle - side * .8))
        mesh.faces.new((a, b, c, d))
        mesh.faces.new((d, c, mesh.verts.new(tip)))
    thing = put(mesh, material, smooth=True)
    if flower:
        thing.data.materials.append(flower)
        head = bmesh.new()
        head.from_mesh(thing.data)
        for _ in range(3):
            at = Vector((chance.gauss(0, .07), chance.gauss(0, .07), tall * chance.uniform(.9, 1.3)))
            made = bmesh.ops.create_icosphere(head, subdivisions=1, radius=.017)["verts"]
            for vert in made:
                vert.co += at
                for face in vert.link_faces:
                    face.material_index = 1
        head.to_mesh(thing.data)
        head.free()
    return hidden(thing)


def foliage(material, shape, count, leaf, seed=0, droop=0.0):
    """A cloud of small leaves. `shape` gives a place and an outward way for a random number."""
    chance = random.Random(seed)
    mesh = bmesh.new()
    for _ in range(count):
        at, out = shape(chance)
        out = (out + Vector((chance.gauss(0, .5), chance.gauss(0, .5), chance.gauss(0, .5) - droop)))
        out = out.normalized()
        side = out.cross(Vector((chance.random(), chance.random(), chance.random()))).normalized()
        long, wide = leaf[0] * chance.uniform(.6, 1.3), leaf[1] * chance.uniform(.6, 1.3)
        corners = (at, at + out * long * .5 + side * wide, at + out * long, at + out * long * .5 - side * wide)
        mesh.faces.new([mesh.verts.new(c) for c in corners])
    return put(mesh, material)


def cypress(green, seed=0, tall=3.0):
    def shape(chance):
        t = chance.random() ** .8
        radius = .34 * math.sin(math.pi * min(1, t * .93 + .07)) ** .7 * (1 - .35 * t) * chance.uniform(.72, 1.05)
        turn = chance.uniform(0, math.tau)
        lump = 1 + .22 * noise.noise(Vector((math.cos(turn) * 2, math.sin(turn) * 2, t * 9 + seed)))
        at = Vector((math.cos(turn) * radius * lump, math.sin(turn) * radius * lump, .15 + t * tall))
        return at, Vector((math.cos(turn) * .5, math.sin(turn) * .5, 1.1))
    return hidden(foliage(green, shape, 26000, (.12, .018), seed))


def round_tree(green, bark, seed=0, tall=2.2):
    rng = random.Random(seed)
    lobes = [(Vector((rng.gauss(0, .52), rng.gauss(0, .45), tall * rng.uniform(.52, 1.08))),
              rng.uniform(.18, .46)) for _ in range(24)]
    def shape(chance):
        middle, size = lobes[int(chance.random() * len(lobes))]
        way = Vector((chance.gauss(0, 1), chance.gauss(0, 1), chance.gauss(0, 1))).normalized()
        return middle + way * size * chance.uniform(.7, 1.12), way
    crown = foliage(green, shape, 24000, (.075, .03), seed, .2)
    trunk = tube(bark, (0, 0, -.1), (0, 0, tall * .7), .09, .05)
    return join(crown, trunk)


def fir(green, bark, seed=0, tall=3.2):
    def shape(chance):
        t = chance.random() ** .75
        tier = (t * 9) % 1
        radius = (1 - t) * .82 * (1.05 - .5 * tier) * math.sqrt(chance.random()) ** .5
        turn = chance.uniform(0, math.tau)
        way = Vector((math.cos(turn), math.sin(turn), -.35))
        at = Vector((way.x * radius, way.y * radius, .3 + t * (tall - .3) - .14 * radius))
        return at, way
    crown = foliage(green, shape, 30000, (.11, .013), seed, .15)
    trunk = tube(bark, (0, 0, -.1), (0, 0, tall * .8), .07, .02)
    return join(crown, trunk)


def join(*things):
    for other in bpy.context.selected_objects:
        other.select_set(False)
    for thing in things:
        bpy.context.view_layer.objects.active = thing
        thing.select_set(True)
        for modifier in list(thing.modifiers):
            with bpy.context.temp_override(object=thing):
                bpy.ops.object.modifier_apply(modifier=modifier.name)
    bpy.context.view_layer.objects.active = things[0]
    bpy.ops.object.join()
    return hidden(things[0])


# --- the ground --------------------------------------------------------------

def rise(x, y, seed, rough=1.0):
    """How the land lies: level near the bridge, and rolling further off."""
    away = min(1, max(0, (y - 3) / 14))
    hills = 1.7 * noise.noise(Vector((x * .07 + seed, y * .05, seed))) + .5 * noise.noise(Vector((x * .22, y * .2, seed)))
    return away * hills * rough + .03 * noise.noise(Vector((x * 1.3, y * 1.3, seed)))


def bend(y):
    """The river swings about as it goes back."""
    return .9 * math.sin(y * .16) * min(1, y / 10)


def shore(y):
    """The river's sides at a distance: it narrows the picture's middle."""
    wide = (FAR - NEAR) / 2 + .02 * y
    middle = (FAR + NEAR) / 2 + bend(y)
    return middle - wide, middle + wide


def ground(material, seed, rough=1.0):
    """Both banks, from the cliff's edge to the horizon."""
    for side in (0, 1):
        mesh = bmesh.new()
        rows = []
        ys = [.0, .05] + [.12 * 1.085 ** k for k in range(82)]
        for y in ys:
            edge = shore(y)[side]
            row = []
            for k in range(70):
                off = (k / 69) ** 2.0 * (12 + y * 1.4)
                x = edge - off if side == 0 else edge + off
                drop = -.22 * math.exp(-off * 9) if off < .6 else 0
                row.append(mesh.verts.new((x, y, rise(x, y, seed, rough) + drop)))
            low = mesh.verts.new((edge + (-.3 if side == 0 else .3), y, WATER - .4))
            rows.append([low, *row])
        for a, b in zip(rows, rows[1:]):
            for k in range(len(a) - 1):
                mesh.faces.new((a[k], a[k + 1], b[k + 1], b[k]))
        put(mesh, material, "ground", smooth=True)


def cliffs(rock, seed):
    """Courses of hewn rock along the front of both banks, standing in the river."""
    chance = random.Random(seed)
    for side in (-1, 1):
        edge = NEAR if side < 0 else FAR
        z, row = WATER - .55, 0
        while z < -.03:
            tall = min(chance.uniform(.26, .4), -.03 - z)
            if tall < .12:
                tall = -.03 - z
            x = chance.uniform(-.05, .08) - (.18 if row % 2 else 0)
            while x < 6.4:
                wide = chance.uniform(.45, .95)
                out = chance.uniform(-.06, .07)
                middle = edge + side * (x + wide / 2)
                box(rock, (middle, .42 + out, z + tall / 2), (wide - .02, .95, tall - .018),
                    turn=(chance.uniform(-1, 1), chance.uniform(-1.2, 1.2), chance.uniform(-2, 2)),
                    bevel=.022, rough=.05, seed=chance.random() * 40)
                x += wide
            z += tall
            row += 1
        # Behind the first blocks the bank follows the river back.
        for k in range(18):
            y = 1.3 + k * .75
            at = shore(y)[0 if side < 0 else 1]
            box(rock, (at - side * -.12, y, WATER * .5 - .1), (.6, .85, -WATER + .1), bevel=.04,
                rough=.16, seed=k * 3.7 + side, cuts=5, turn=(0, 0, chance.uniform(-8, 8)))


def boulders(rock, seed, count=26):
    chance = random.Random(seed)
    for k in range(count):
        side = chance.choice((-1, 1))
        edge = NEAR if side < 0 else FAR
        size = chance.uniform(.07, .26)
        at = (edge + side * chance.uniform(-.35, 6.2), chance.uniform(-.5, -.1), WATER + size * .1)
        box(rock, at, (size * 1.5, size, size), turn=(chance.uniform(0, 40), chance.uniform(0, 40), chance.uniform(0, 180)),
            bevel=.03, rough=.09, seed=k, cuts=5)


def water(colour, seed, calm=1.0):
    def make(p):
        p.set(Base_Color=colour, Roughness=.035, IOR=1.33)
        p.shader.inputs["Specular IOR Level"].default_value = .9
        ripple = p.noise(3.2, 5, .5, stretch=(1, .32, 1), warp=.6)
        fine = p.noise(13, 4, .5, stretch=(1, .4, 1), warp=.4)
        p.bumps((ripple, .32 * calm, .09), (fine, .2 * calm, .02))
    mesh = bmesh.new()
    mesh.faces.new([mesh.verts.new(c) for c in
                    ((-40, -14, WATER), (40, -14, WATER), (40, 140, WATER), (-40, 140, WATER))])
    put(mesh, paint(f"water{seed}", make), "water")


def meadow(tufts, seed, count, clear=()):
    """Scatters clumps over the near ground, thickest at the front."""
    chance = random.Random(seed)
    for _ in range(count):
        y = .02 + 13 * chance.random() ** 2.2
        left, right = shore(y)
        side = chance.random() < .52
        off = .01 + (6.5 + y * .6) * chance.random() ** 1.15
        x = left - off if side else right + off
        if any(abs(x - at) < half and y < 1.6 for at, half in clear):
            continue
        z = rise(x, y, seed) - (.2 * math.exp(-off * 9) if off < .6 else 0)
        copy(chance.choice(tufts), (x, y, z), chance.uniform(.6, 1.25), chance.uniform(0, 360))


def fringe(tufts, seed, count=520):
    """Grass that hangs over the front of the cliffs."""
    chance = random.Random(seed + 9)
    for _ in range(count):
        side = chance.choice((-1, 1))
        edge = NEAR if side < 0 else FAR
        x = edge + side * chance.uniform(0, 6.3)
        copy(chance.choice(tufts), (x, chance.uniform(-.08, .1), -.03), chance.uniform(.6, 1.2),
             chance.uniform(0, 360), chance.uniform(-10, 45))


def wood(patterns, seed, spots, rough=1.0):
    chance = random.Random(seed)
    for x, y, size in spots:
        left, right = shore(y)
        if left - .7 < x < right + .7:
            x = left - .7 if x < (left + right) / 2 else right + .7
        copy(chance.choice(patterns), (x, y, rise(x, y, seed, rough) - .08), size * chance.uniform(.9, 1.1),
             chance.uniform(0, 360))


# --- landmarks ---------------------------------------------------------------

def column(material, at, tall, radius, sides=20):
    x, y, z = at
    profile = [(radius * 1.45, 0), (radius * 1.45, .06 * tall), (radius * 1.12, .09 * tall)]
    profile += [(radius * (1.05 - .15 * t), (.09 + .8 * t) * tall) for t in (0, .33, .66, 1)]
    profile += [(radius * 1.35, .93 * tall), (radius * 1.5, .94 * tall), (radius * 1.5, tall)]
    return turned(material, profile, (x, y, z), sides)


def temple(marble, roof, at, size, dark):
    x, y, z = at
    s = size
    for k in range(4):
        box(marble, (x, y, z + (.05 + .1 * k) * s), ((4.6 - .3 * k) * s, (6 - .3 * k) * s, .1 * s), bevel=.01 * s)
    floor = z + .4 * s
    box(dark, (x, y + .5 * s, floor + .95 * s), (2.7 * s, 4 * s, 1.9 * s), bevel=.01)
    box(plain("doorway", rgb(0x2a1a14), .9), (x, y - 1.52 * s, floor + .7 * s), (.7 * s, .05, 1.4 * s))
    for k in range(6):
        column(marble, (x + (k - 2.5) * .68 * s, y - 2.45 * s, floor), 1.9 * s, .15 * s)
    for k in range(1, 8):
        for side in (-1, 1):
            column(marble, (x + side * 1.7 * s, y - 2.45 * s + k * .68 * s, floor), 1.9 * s, .15 * s, 14)
    top = floor + 1.9 * s
    box(marble, (x, y, top + .12 * s), (3.9 * s, 5.4 * s, .24 * s), bevel=.01 * s)
    box(marble, (x, y, top + .3 * s), (4.1 * s, 5.6 * s, .1 * s), bevel=.01 * s)
    peak = top + 1.15 * s
    prism(marble, [(x - 1.9 * s, top + .36 * s), (x + 1.9 * s, top + .36 * s), (x, peak - .1 * s)],
          y - 2.6 * s, y + 2.7 * s, .01)
    for side in (-1, 1):
        a, b = (x + side * 2.15 * s, top + .3 * s), (x, peak)
        prism(roof, [a, b, (b[0], b[1] + .1 * s), (a[0], a[1] + .1 * s)], y - 2.85 * s, y + 2.85 * s, .01)


def arcade(material, y, left, right, foot, tiers, thick=.9, gap=1.5, share=.68):
    """A wall of arches in tiers. Each is a height."""
    z = foot
    for tier, tall in enumerate(tiers):
        x = left
        while x < right:
            half = gap * share / 2
            spring = z + tall * .86 - half
            outline = [(x, z), (x + gap / 2 - half, z), (x + gap / 2 - half, spring)]
            outline += [(x + gap / 2 - half * math.cos(math.pi * k / 12), spring + half * math.sin(math.pi * k / 12))
                        for k in range(1, 12)]
            outline += [(x + gap / 2 + half, spring), (x + gap / 2 + half, z), (x + gap, z),
                        (x + gap, z + tall), (x, z + tall)]
            prism(material, outline, y, y + thick, .015)
            for side in (-1, 1):
                box(material, (x + gap / 2 + side * (half + (gap / 2 - half) * .5), y - .02, spring),
                    ((gap / 2 - half) * 1.05, .12, .09), bevel=.01)
            x += gap
        z += tall
        box(material, ((left + right) / 2, y + thick / 2, z + .05), (right - left + .2, thick + .24, .12), bevel=.015)
        z += .11


def arena(material, at, radius, tall):
    """A round of arches, seen from outside."""
    x0, y0, z0 = at
    count, high = 44, tall / 3
    wide = math.tau * radius / count
    half, spring = wide * .32, high * .55
    outline = [(-wide * .54, 0), (-half, 0), (-half, spring)]
    outline += [(-half * math.cos(math.pi * k / 12), spring + half * math.sin(math.pi * k / 12)) for k in range(1, 12)]
    outline += [(half, spring), (half, 0), (wide * .54, 0), (wide * .54, high), (-wide * .54, high)]
    bay = hidden(prism(material, outline, -.35, .35, .01))
    ledge = hidden(box(material, (0, 0, 0), (wide * 1.1, .95, tall * .035), bevel=.01))
    hollow = hidden(box(plain("hollow", rgb(0x3a261c), .95), (0, 0, 0), (wide * .9, .1, high)))
    for tier in range(3):
        z = z0 + high * tier
        for k in range(count):
            turn = math.tau * k / count
            if math.sin(turn) > .35:
                continue
            x, y = x0 + radius * math.cos(turn), y0 + radius * .6 * math.sin(turn)
            face = math.degrees(math.atan2(.6 * math.cos(turn), -math.sin(turn)))
            for part, up, back in ((bay, 0, 0), (ledge, high, 0), (hollow, high / 2, .45)):
                copy(part, (x - back * math.sin(math.radians(face)), y + back * math.cos(math.radians(face)), z + up), turn=face)


# --- the countries -----------------------------------------------------------

def soil(name, grass, dry, earth):
    def make(p):
        broad, fine = p.noise(.5, 6), p.noise(7, 8, .7)
        mixed = p.ramp(broad, (.35, grass), (.62, dry))
        p.colour(p.blend(mixed, p.ramp(fine, (.4, earth), (.6, (1, 1, 1))), .55, "MULTIPLY")).set(Roughness=.95)
        p.bumps((fine, .6, .05))
    return paint(name, make)


def rock_and_bark(light, dark):
    return stone("rock", light, dark), stone("bark", rgb(0x6a4a34), rgb(0x3a2618), 3)


def rome(scene):
    sky(scene, rgb(0x1a62c8), rgb(0xf6dfb4), cloud=.62, seed=3.1, dark=rgb(0xc2b0a6), strength=1.0)
    sun(scene, 5.6, (1, .85, .64), (54, 0, -42))
    travertine = stone("travertine", rgb(0xecd2a2), rgb(0xb8925f))
    marble = stone("marble", rgb(0xf8efdc), rgb(0xd2c0a0), 1.4, .55)
    rock, bark = rock_and_bark(rgb(0xc8965e), rgb(0x735032))
    ground(soil("soil", rgb(0x8fa03a), rgb(0xc8ab52), rgb(0xa08050)), 1)
    cliffs(rock, 11)
    boulders(rock, 12)
    arcade(travertine, 19, 3.9, 26, -.4, (2.0, 1.6, .8), .9, 1.4)
    temple(marble, stone("tiles", rgb(0xd0693c), rgb(0x8a3a22), 4), (-6.3, 16, .5), .84,
           stone("cella", rgb(0xd8a878), rgb(0xa87048)))
    green = leaves("cypress", rgb(0x5a8a38), rgb(0x1e401c))
    olive = leaves("olive", rgb(0xa8b86a), rgb(0x4e6434))
    pines = [cypress(green, k) for k in range(3)]
    round_ones = [round_tree(olive, bark, k) for k in range(3)]
    wood(pines, 1, [(-3.5, 7, .75), (-2.9, 8.4, .66), (6.2, 5.2, .8), (5.6, 6.6, .66), (-9.4, 11, 1.0),
                    (3.4, 11, .7), (8.6, 10, .9), (-1.9, 24, 1.1), (-1.1, 27, 1.2), (12, 14, 1.1), (-.3, 34, 1.4)])
    wood(round_ones, 1, [(4.2, 4.6, .5), (7.8, 7, .8), (-8.2, 7.4, .7), (-4.6, 9, .7), (-1.6, 14, .8),
                         (4.9, 14, .9), (-2.4, 19, .9), (10, 12, 1)])
    blade = leaves("blade", rgb(0xb2c850), rgb(0x5f7f2a))
    straw = leaves("straw", rgb(0xe0c878), rgb(0xa08a3a))
    tufts = [tuft(blade, seed=k) for k in range(4)] + [tuft(straw, 22, .2, 7), tuft(straw, 22, .17, 8)]
    tufts.append(tuft(blade, seed=9, flower=plain("poppy", rgb(0xd83020), .6)))
    meadow(tufts, 1, 7000)
    fringe(tufts[:6], 1)
    water(rgb(0x145f78), 1)
    haze(rgb(0xf0d8b0), .06)


def peaks(material, seed, y, high, wide=60):
    """A range of mountains, ridged as real ones are."""
    mesh = bmesh.new()
    columns, rows = 420, 110
    grid = []
    for j in range(rows):
        row = []
        for k in range(columns):
            x, back = (k / (columns - 1) - .5) * wide, j / (rows - 1) * 26
            spot = Vector((x * .085 + seed, back * .085, seed))
            ridge = noise.ridged_multi_fractal(spot, 1.0, 2.1, 7, 1.0, 2.0) / 2.6
            lift = math.sin(math.pi * min(1, back / 18)) ** .8
            row.append(mesh.verts.new((x, y + back, high * lift * max(0, ridge) ** 1.25 - .8)))
        grid.append(row)
    for a, b in zip(grid, grid[1:]):
        for k in range(columns - 1):
            mesh.faces.new((a[k], a[k + 1], b[k + 1], b[k]))
    put(mesh, material, "peaks", smooth=True)


def snowy(p):
    split = p.node("SeparateXYZ")
    p.links.new(p.where, split.inputs[0])
    normal = p.node("SeparateXYZ")
    p.links.new(p.node("NewGeometry").outputs["Normal"], normal.inputs[0])
    level = p.node("Math", operation="MULTIPLY_ADD")
    p.links.new(split.outputs["Z"], level.inputs[0])
    level.inputs[1].default_value = .13
    p.links.new(p.noise(.8, 8), level.inputs[2])
    flat = p.node("Math", operation="MULTIPLY_ADD")
    p.links.new(normal.outputs["Z"], flat.inputs[0])
    flat.inputs[1].default_value = .55
    p.links.new(level.outputs[0], flat.inputs[2])
    snow = p.ramp(flat.outputs[0], (.98, (0, 0, 0)), (1.12, (1, 1, 1)))
    crag = p.ramp(p.noise(1.6, 9, .7), (.35, rgb(0x4a5268)), (.65, rgb(0x8d93a4)))
    p.colour(p.blend(crag, rgb(0xf4f8ff), snow)).set(Roughness=.8)
    p.bumps((p.noise(3, 9, .7), .7, .25))


def alps(scene):
    sky(scene, rgb(0x1f6ad2), rgb(0xd6ebf6), cloud=.55, seed=8.3, dark=rgb(0xaebccc))
    sun(scene, 5.2, (1, .94, .84), (48, 0, -58))
    rock, bark = rock_and_bark(rgb(0xa8a49a), rgb(0x5c5a58))
    ground(soil("soil", rgb(0x6fa03a), rgb(0x9ab44c), rgb(0x8a8a5a)), 2)
    cliffs(rock, 21)
    boulders(rock, 22)
    peaks(paint("snowy", snowy), 4.2, 46, 15, 90)
    needles = leaves("needles", rgb(0x4a8048), rgb(0x16352a))
    firs = [fir(needles, bark, k) for k in range(3)]
    chance = random.Random(3)
    spots = [(-5.9, 6, .8), (-4.6, 8, .7), (-3.2, 10, .75), (5.4, 5, .75), (6.4, 6.4, .95), (3.6, 9, .7), (8.2, 8, 1.0)]
    spots += [(chance.choice((-1, 1)) * chance.uniform(2.6, 20) + .8, chance.uniform(14, 34), chance.uniform(.7, 1.3)) for _ in range(120)]
    wood(firs, 2, spots)
    blade = leaves("blade", rgb(0x9fcc48), rgb(0x4a7a26))
    tufts = [tuft(blade, seed=k) for k in range(4)] * 4
    tufts += [tuft(blade, seed=11, flower=plain("daisy", rgb(0xfdf8f0), .6)), tuft(blade, seed=12, flower=plain("gentian", rgb(0x3a4fd8), .6))]
    meadow(tufts, 2, 7000)
    fringe(tufts[:4], 2)
    water(rgb(0x1f7f8a), 2)
    haze(rgb(0xcfe4f4), .07)


def provence(scene):
    sky(scene, rgb(0x5a4cb4), rgb(0xffc08a), cloud=.75, seed=5.2, light=rgb(0xffd9b8), dark=rgb(0x9a6a9a), strength=.95)
    sun(scene, 5.0, (1, .72, .46), (66, 0, -52))
    rock, bark = rock_and_bark(rgb(0xd8b088), rgb(0x7e5a44))
    ground(soil("soil", rgb(0x8a9a44), rgb(0xb89a54), rgb(0xa07a54)), 3, .35)
    cliffs(rock, 31)
    boulders(rock, 32)
    arena(stone("arena", rgb(0xf0d4a8), rgb(0xb88c62)), (9.6, 19, -.2), 5.2, 3.3)
    lilac, stem = plain("lilac", rgb(0x8a52d0), .7), leaves("stem", rgb(0x9aa870), rgb(0x5a6a44))
    bushes = []
    for k in range(3):
        bush = tuft(stem, 26, .2, 40 + k)
        spikes = leaves("spikes", rgb(0xa874ec), rgb(0x5a2ea8))
        blossom = tuft(spikes, 60, .3, 50 + k)
        bushes.append(join(bush, blossom))
    chance = random.Random(4)
    for row in range(-34, 40):
        for k in range(74):
            y = 1.7 + .3 * k + .003 * k * k
            x = row * .62 + .12
            left, right = shore(y)
            if left - .3 < x < right + .3 or abs(x) > 5 + y * .7:
                continue
            copy(chance.choice(bushes), (x + chance.gauss(0, .04), y, rise(x, y, 3, .35) - .02), chance.uniform(.9, 1.3), chance.uniform(0, 360))
    pines = [cypress(leaves("cypress", rgb(0x4f7a40), rgb(0x1c3a26)), k) for k in range(3)]
    wood(pines, 3, [(-6.0, 9, .9), (-3.6, 13, .85), (3.3, 12, .8), (5.0, 8, .75), (-1.4, 22, 1.0), (-9, 16, 1.2), (11, 14, 1.2)], .35)
    blade = leaves("blade", rgb(0xb0b850), rgb(0x66742e))
    tufts = [tuft(blade, seed=k) for k in range(4)]
    chance = random.Random(8)
    for _ in range(2600):
        side = chance.random() < .52
        y = 1.6 * chance.random() ** 1.4
        left, right = shore(y)
        off = .02 + 6.4 * chance.random()
        copy(chance.choice(tufts), (left - off if side else right + off, y, -.03), chance.uniform(.6, 1.1), chance.uniform(0, 360))
    fringe(tufts, 3)
    water(rgb(0x3a5a9a), 3)
    haze(rgb(0xffb890), .06)


def palisade(timber, y, left, right, gate):
    chance = random.Random(6)
    x = left
    while x < right:
        tall = 1.5 + chance.uniform(-.06, .08)
        if gate[0] < x < gate[1]:
            tall = 1.05
        tube(timber, (x, y, -.3), (x, y, tall), .085, .08, 12)
        tube(timber, (x, y, tall), (x, y, tall + .16), .08, .004, 12)
        x += .165
    for z in (.4, 1.1):
        tube(timber, (left, y - .1, z), (gate[0], y - .1, z), .035)
        tube(timber, (gate[1], y - .1, z), (right, y - .1, z), .035)


def tower(timber, tiles, at, size=1.0):
    x, y, z = at
    s = size
    for dx in (-.42, .42):
        for dy in (-.42, .42):
            tube(timber, (x + dx * s, y + dy * s, z - .3), (x + dx * s, y + dy * s, z + 3.1 * s), .07 * s)
    for level in (.9, 1.9):
        for dy in (-.42, .42):
            tube(timber, (x - .42 * s, y + dy * s, z + level * s), (x + .42 * s, y + dy * s, z + (level + .8) * s), .035 * s)
    box(timber, (x, y, z + 2.1 * s), (1.2 * s, 1.2 * s, .1 * s))
    for k in range(9):
        box(timber, (x + (k - 4) * .13 * s, y - .58 * s, z + 2.42 * s), (.11 * s, .05 * s, .6 * s), bevel=.01)
    box(plain("lamp", rgb(0xffc060), .5), (x, y, z + 2.75 * s), (.5 * s, .5 * s, .3 * s))
    turned(tiles, [(1.0 * s, 0), (.02, .85 * s)], (x, y, z + 3.05 * s), 4).rotation_euler = (0, 0, math.pi / 4)


def glow(colour, strength):
    def make(p):
        p.shader.inputs["Emission Color"].default_value = (*colour, 1)
        p.shader.inputs["Emission Strength"].default_value = strength
    return paint(f"glow{strength}", make)


def lamp(at, colour, power, size=.2):
    data = bpy.data.lights.new("lamp", "POINT")
    data.energy, data.color, data.shadow_soft_size = power, colour, size
    thing = bpy.data.objects.new("lamp", data)
    thing.location = at
    bpy.context.scene.collection.objects.link(thing)


def rhine(scene):
    sky(scene, rgb(0x3f7f94), rgb(0xe4ecc8), cloud=.8, seed=12.4, dark=rgb(0x8aa0a0), strength=.95)
    sun(scene, 3.8, (1, .93, .74), (40, 0, -30), 3)
    rock, bark = rock_and_bark(rgb(0x8e8a7c), rgb(0x46463e))
    ground(soil("soil", rgb(0x587f34), rgb(0x7a8a40), rgb(0x6a6a44)), 4)
    cliffs(rock, 41)
    boulders(rock, 42)
    timber = stone("timber", rgb(0xa87a4c), rgb(0x5a3a22), 2.4)
    tiles = stone("tiles", rgb(0xb85a3a), rgb(0x70301e), 4)
    palisade(timber, 7, 4.2, 12, (6.6, 7.7))
    tower(timber, tiles, (6.2, 7.4, 0), .82)
    tower(timber, tiles, (8.2, 7.4, 0), .82)
    needles = leaves("needles", rgb(0x3f7a4c), rgb(0x0e2e26))
    firs = [fir(needles, bark, k) for k in range(4)]
    chance = random.Random(5)
    spots = [(-6.2, 4.6, 1.0), (-5.2, 6.4, .9), (-3.9, 5.4, .8), (-2.9, 8, .95), (3.3, 6, .8)]
    spots += [(chance.choice((-1, 1)) * chance.uniform(2.7, 26) + .8, chance.uniform(10, 48), chance.uniform(.9, 1.9)) for _ in range(420)]
    wood(firs, 4, spots)
    blade = leaves("blade", rgb(0x86ac40), rgb(0x3a6424))
    fern = leaves("fern", rgb(0x6c9c3c), rgb(0x2c5a20))
    tufts = [tuft(blade, seed=k) for k in range(4)] + [tuft(fern, 34, .24, 8)]
    meadow(tufts, 4, 7000)
    fringe(tufts, 4)
    water(rgb(0x1f4a4c), 4)
    haze(rgb(0xdce8d0), .2, 9, 60)


def roundhouse(wattle, thatch, at, size):
    x, y, z = at
    s = size
    turned(wattle, [(1.0 * s, -.3), (1.0 * s, .72 * s)], (x, y, z), 40)
    mesh = bmesh.new()
    chance = random.Random(int(x * 10))
    for _ in range(5200):
        t = chance.random() ** .6
        turn = chance.uniform(0, math.tau)
        way = Vector((math.cos(turn), math.sin(turn), 0))
        reach = 1.45 * t * s
        root = Vector((x, y, z + 2.05 * s)) + way * reach - Vector((0, 0, 1.5 * t * s)) + Vector((0, 0, chance.uniform(0, .05) * s))
        along = (way * 1.45 - Vector((0, 0, 1.5))).normalized() * .3 * s
        side = Vector((-way.y, way.x, 0)) * .02 * s
        mesh.faces.new([mesh.verts.new(v) for v in (root - side, root + side, root + along + side * .3, root + along - side * .3)])
    put(mesh, thatch)
    turned(thatch, [(1.45 * s, .5 * s), (.05 * s, 2.0 * s)], (x, y, z), 40)
    box(plain("doorway", rgb(0x1c120c), .9), (x, y - 1.0 * s, z + .28 * s), (.5 * s, .1, .85 * s))
    for side in (-.28, .28):
        tube(stone("timber", rgb(0xa87a4c), rgb(0x5a3a22), 2.4), (x + side * s, y - 1.06 * s, z), (x + side * s, y - 1.06 * s, z + .75 * s), .05 * s)


def thames(scene):
    sky(scene, rgb(0x6c8398), rgb(0xe6eae6), cloud=1.15, seed=20.7, light=rgb(0xc8d0d6), dark=rgb(0x5a6874), strength=1.0, spread=.7)
    sun(scene, 2.6, (1, .96, .88), (42, 0, -30), 6)
    rock, bark = rock_and_bark(rgb(0xb0a690), rgb(0x5e5648))
    ground(soil("soil", rgb(0x5f9438), rgb(0x86a448), rgb(0x7a7450)), 5)
    cliffs(rock, 51)
    boulders(rock, 52)
    wattle = stone("wattle", rgb(0xd8bf90), rgb(0x967a50), 3)
    thatch = leaves("thatch", rgb(0xc8a45c), rgb(0x7a5c30), .9)
    for x, y, size in ((-6.4, 9, 1.15), (-3.7, 13, 1.0), (4.6, 9, .95), (7.3, 11, 1.25), (-9.5, 17, 1.3), (4.4, 19, 1.2)):
        roundhouse(wattle, thatch, (x, y, rise(x, y, 5)), size)
    oak = leaves("oak", rgb(0x7aa440), rgb(0x2c5020))
    trees = [round_tree(oak, bark, k, 2.6) for k in range(4)]
    chance = random.Random(6)
    spots = [(-5.0, 6, .7), (5.9, 6.4, .8), (3.0, 7.4, .6), (-2.7, 9, .7)]
    spots += [(chance.choice((-1, 1)) * chance.uniform(2.8, 26) + .8, chance.uniform(20, 50), chance.uniform(.9, 1.5)) for _ in range(120)]
    wood(trees, 5, spots)
    blade = leaves("blade", rgb(0x8cc048), rgb(0x3f7426))
    reed = leaves("reed", rgb(0xb0a860), rgb(0x66703a))
    tufts = [tuft(blade, seed=k) for k in range(4)] + [tuft(blade, seed=13, flower=plain("butter", rgb(0xf6d030), .6)), tuft(reed, 24, .3, 6)]
    meadow(tufts, 5, 7000)
    fringe(tufts, 5)
    water(rgb(0x3c5a5c), 5, 1.4)
    haze(rgb(0xdfe6e6), .16, 9, 70)


def tyne(scene):
    sky(scene, rgb(0x1c2c74), rgb(0xf6b07c), cloud=.6, seed=30.2, light=rgb(0xe89a94), dark=rgb(0x3c3a78), strength=.8)
    sun(scene, 3.4, (1, .6, .42), (74, 0, 62), 2)
    sun(scene, 1.5, (.55, .66, 1), (45, 0, -40), 8)
    rock, bark = rock_and_bark(rgb(0x8c8890), rgb(0x46434e))
    ground(soil("soil", rgb(0x62703a), rgb(0x86743f), rgb(0x6a5a4c)), 6, 1.0)
    cliffs(rock, 61)
    boulders(rock, 62)
    ashlar = stone("ashlar", rgb(0xb8b0a4), rgb(0x6c665f), 1.4)
    chance = random.Random(7)
    y = 13
    def level(x):
        return .55 + .5 * noise.noise(Vector((x * .13, 3.1, 0)))
    x = -13.0
    while x < 15:
        base = level(x)
        for row in range(6):
            shift = .17 if row % 2 else 0
            box(ashlar, (x + shift, y, base + .13 + .26 * row), (.335, .7, .25), bevel=.018, turn=(0, 0, chance.uniform(-2, 2)))
        if int(round(x / .35)) % 2:
            box(ashlar, (x, y - .2, base + 1.75), (.3, .25, .3), bevel=.02)
        box(ashlar, (x, y, (base + WATER) / 2 - .1), (.36, .8, base - WATER + .2), bevel=0)
        x += .35
    fire = glow(rgb(0xffa030), 26.0)
    for x in (-5.6, -1.7, 4.4, 8.0):
        base = level(x)
        box(ashlar, (x, y - .3, (base + WATER) / 2 - .2), (1.5, 1.1, base - WATER), bevel=0)
        for row in range(8):
            for k in range(4):
                shift = .18 if row % 2 else 0
                box(ashlar, (x + (k - 1.5) * .37 + shift * .4, y - .35, base - .2 + .27 * row), (.36, 1.2, .26), bevel=.018)
        for k in range(4):
            box(ashlar, (x + (k - 1.5) * .4, y - .85, base + 2.14), (.26, .25, .32), bevel=.02)
        box(plain("slit", rgb(0x120e14), .9), (x, y - .97, base + 1.25), (.2, .06, .5))
        turned(plain("iron", rgb(0x2c2a30), .5, .8), [(.05, 0), (.2, .16), (.24, .3)], (x, y - .4, base + 2.19), 16)
        for k in range(7):
            ball_at = (x + chance.gauss(0, .07), y - .4 + chance.gauss(0, .05), base + 2.53 + .07 * k)
            turned(fire, [(.001, -.1), (.1 - .011 * k, 0), (.001, .24)], ball_at, 10)
        lamp((x, y - 1.3, base + 2.7), (1, .5, .2), 220)
        lamp((x, y - .4, base + 3.2), (1, .5, .2), 90)
    heath = leaves("heath", rgb(0xb060a8), rgb(0x5a2c5e))
    blade = leaves("blade", rgb(0x8e9a48), rgb(0x46582a))
    tufts = [tuft(blade, seed=k) for k in range(3)] + [tuft(heath, 40, .15, 20 + k) for k in range(3)]
    meadow(tufts, 6, 8000)
    fringe(tufts, 6)
    water(rgb(0x2a3a5c), 6)
    haze(rgb(0x9a86a8), .06)


COUNTRIES = {1: rome, 2: alps, 3: provence, 4: rhine, 5: thames, 6: tyne}
