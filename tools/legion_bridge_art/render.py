"""Render Legion Bridge's pictures. Then run pack.py to put them in the game.

    blender -b --python-exit-code 1 -P tools/legion_bridge_art/render.py -- OUT WHAT... [--draft]

WHAT is any of: land1 to land6, roman, barbarian, goods, bridge, wall, icon, and look (close-ups
of the figures). A draft is quick and grainy.

Beside each picture goes a text file: how far its top left corner is from the point the game
draws it at, in the game's units, and how many pixels make one unit.
"""

import math
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

import bpy

import folk
import goods
import kit
import land

args = sys.argv[sys.argv.index("--") + 1:]
draft = "--draft" in args
out = Path(args[0]).resolve()
wanted = [arg for arg in args[1:] if not arg.startswith("--")]
out.mkdir(parents=True, exist_ok=True)

FLOOR = 484
TURN = -48          # degrees from facing right, towards the viewer
SMALL = .92         # figures are this much of life size


def shoot(scene, name, left, top, scale=kit.SCALE):
    (out / f"{name}.txt").write_text(f"{left} {top} {scale}\n")
    kit.shoot(scene, out / f"{name}.png")


def begin(fine):
    """An empty scene, lit for things that are cut out and laid on a backdrop."""
    scene = kit.fresh(48 if draft else fine)
    world = bpy.data.worlds.new("studio")
    scene.world = world
    back = next(n for n in world.node_tree.nodes if n.type == "BACKGROUND")
    back.inputs["Color"].default_value = (.62, .74, .95, 1)
    back.inputs["Strength"].default_value = .75
    kit.sun(scene, 4.6, (1, .9, .74), (50, 0, -42))
    kit.sun(scene, 2.6, (1, .84, .62), (62, 0, 150), 4)
    return scene


def standing(name, cell, build, below=25, big=1.0):
    """Something on the ground, drawn at the place where it stands."""
    scene = begin(220)
    wide, tall = cell
    scale = kit.SCALE * big
    kit.camera(scene, 640 - wide / 2, kit.BANK + below - tall, wide, tall, clear=True, scale=scale)
    build()
    shoot(scene, name, -wide / 2, below - tall, scale)


def figure(name, build, big=1.0):
    def on_hub():
        hub = bpy.data.objects.new("hub", None)
        bpy.context.scene.collection.objects.link(hub)
        hub.scale = (SMALL,) * 3
        hub.rotation_euler = (0, 0, math.radians(TURN))
        build(hub)
    standing(name, (360, 360), on_hub, big=big)


def people(name, acts, poses, build, big=1.0):
    for act, count in acts:
        for k in range(count):
            figure(f"{name}_{act}{k}", lambda hub: build(hub, poses(act, k)), big)


def in_place(name, build, left=460, top=220, wide=520, tall=280):
    """Part of the bridge, which belongs at one place in the picture."""
    scene = begin(160)
    kit.camera(scene, left, top, wide, tall, clear=True)
    build()
    shoot(scene, name, left, top)


def flat(name, wide, tall, build, margin=6, clear=True):
    """Something on the wall, seen square on, drawn from its top left corner."""
    scene = begin(128)
    # Plain colours, as nothing here is bright enough to need its highlights tamed.
    scene.view_settings.view_transform = "Standard"
    scene.view_settings.look = "None"
    scene.view_settings.exposure = -.6
    eye = kit.camera(scene, 0, 0, wide + 2 * margin, tall + 2 * margin, clear=clear)
    eye.data.type = "ORTHO"
    eye.data.ortho_scale = (wide + 2 * margin) / 100
    eye.data.shift_x = eye.data.shift_y = 0
    eye.location = (wide / 200, -10, -tall / 200)
    build()
    shoot(scene, name, -margin, -margin)


ROMAN = [("stand", 1), ("walk", folk.WALK), ("cheer", 3)]
RAIDER = [("stand", 1), ("walk", folk.WALK), ("rage", 3)]


def draw(what):
    if what.startswith("land"):
        scene = kit.fresh(24 if draft else 96)
        scale = .75 if draft else kit.SCALE
        kit.camera(scene, 0, 0, 1280, FLOOR, scale=scale)
        land.COUNTRIES[int(what[4:])](scene)
        shoot(scene, what, 0, 0, scale)
    elif what == "roman":
        people("roman", ROMAN, folk.roman_pose, folk.roman)
    elif what == "barbarian":
        for kind in range(3):
            people(f"barbarian{kind}", RAIDER, folk.barbarian_pose,
                   lambda hub, pose: folk.barbarian(hub, pose, kind))
    elif what == "look":
        people("look_roman", ROMAN[:1], folk.roman_pose, folk.roman, 3)
        for kind in range(3):
            people(f"look_barbarian{kind}", RAIDER[:1], folk.barbarian_pose,
                   lambda hub, pose: folk.barbarian(hub, pose, kind), 3)
    elif what == "icon":
        figure("icon_roman", lambda hub: folk.roman(hub, folk.roman_pose("stand")), 4)
    elif what == "goods":
        standing("lunch", (100, 90), goods.lunch)
        standing("standard", (90, 260), goods.standard, 10)
        for name, colour in (("red", 0xd02420), ("gold", 0xf0ae28), ("green", 0x5a8a3a)):
            standing(f"stake_{name}", (110, 100), lambda: goods.stake(kit.rgb(colour)), 12)
        for name, colour in (("red", 0xc81c1c), ("green", 0x5f9c24)):
            standing(f"apple_{name}", (50, 50), lambda: goods.apple(kit.rgb(colour)))
    elif what == "bridge":
        for k in range(goods.STONES):
            in_place(f"stone{k}", lambda: goods.voussoir(k))
        in_place("road", goods.road)
        in_place("scaffold", goods.scaffold)
    elif what == "wall":
        flat("wall", 1280, 236, goods.wall, 0, clear=False)
        for name, across, down in (("tablet", 46, 17), ("plaque", 36, 21), ("roll", 39, 40)):
            flat(name, across * goods.PITCH * 100, down * goods.PITCH * 100,
                 lambda: goods.slab(across, down))
        for name, colour in (("cream", 0xf6e6c4), ("clay", 0xd8805c), ("gold", 0xf4b430)):
            flat(f"button_{name}", 104, 45, lambda: goods.button(kit.rgb(colour)))
        for name, colour, metal in (("gold", 0xffc038, .7), ("pale", 0xf6ecd8, 0),
                                    ("dark", 0x5a2a20, 0)):
            flat(f"count_{name}", 36, 26, lambda: goods.small_arch(kit.rgb(colour), metal))
    else:
        sys.exit(f"nothing is called {what}")


for one in wanted:
    draw(one)
