"""Render Storm Petrel's desktop icon: the Petrel against a storm.

    blender -b -P tools/gen_icon.py -- packaging/storm-petrel/storm-petrel.png [size]

Everything is modelled here; nothing is downloaded. The game itself is drawn flat, but
an icon is small, so this one is lit and rendered as if it were a photograph.
"""

import math
import random
import sys
from pathlib import Path

import bmesh
import bpy
from mathutils import Euler, Matrix, Vector

UNIT = 0.1  # metres for each unit the aircraft is drawn in

args = sys.argv[sys.argv.index("--") + 1:]
OUT = Path(args[0]).resolve()
SIZE = int(args[1]) if len(args) > 1 else 256
materials = {}


# --- materials and shapes ----------------------------------------------------

def paint(name, colour, rough=0.5, metal=0.0, glow=0.0, panels=0.0, grime=0.35):
    """Paint with uneven grime and, when `panels` is set, panel lines that far apart."""
    if name in materials:
        return materials[name]

    material = bpy.data.materials.new(name)
    nodes, links = material.node_tree.nodes, material.node_tree.links
    shader = next(n for n in nodes if n.type == "BSDF_PRINCIPLED")
    shader.inputs["Roughness"].default_value = rough
    shader.inputs["Metallic"].default_value = metal

    if glow:
        shader.inputs["Base Color"].default_value = (0, 0, 0, 1)
        shader.inputs["Emission Color"].default_value = (*colour, 1)
        shader.inputs["Emission Strength"].default_value = glow
        materials[name] = material
        return material

    where = nodes.new("ShaderNodeTexCoord")
    noise = nodes.new("ShaderNodeTexNoise")
    noise.inputs["Scale"].default_value = 0.9
    noise.inputs["Detail"].default_value = 6
    links.new(where.outputs["Object"], noise.inputs["Vector"])

    ramp = nodes.new("ShaderNodeValToRGB")
    ramp.color_ramp.elements[0].position = 0.35
    ramp.color_ramp.elements[1].position = 0.65
    dirty = tuple(c * (1 - grime) for c in colour)
    ramp.color_ramp.elements[0].color = (*dirty, 1)
    ramp.color_ramp.elements[1].color = (*colour, 1)
    links.new(noise.outputs["Fac"], ramp.inputs["Fac"])
    result = ramp.outputs["Color"]

    if panels:
        turn = nodes.new("ShaderNodeMapping")
        turn.inputs["Rotation"].default_value = (math.radians(90), 0, 0)
        links.new(where.outputs["Object"], turn.inputs["Vector"])
        brick = nodes.new("ShaderNodeTexBrick")
        brick.inputs["Scale"].default_value = 1
        brick.inputs["Brick Width"].default_value = panels * UNIT * 2.6
        brick.inputs["Row Height"].default_value = panels * UNIT
        brick.inputs["Mortar Size"].default_value = 0.02
        brick.inputs["Color1"].default_value = (1, 1, 1, 1)
        brick.inputs["Color2"].default_value = (0.93, 0.94, 0.96, 1)
        brick.inputs["Mortar"].default_value = (0.62, 0.62, 0.66, 1)
        links.new(turn.outputs["Vector"], brick.inputs["Vector"])

        mix = nodes.new("ShaderNodeMix")
        mix.data_type = "RGBA"
        mix.blend_type = "MULTIPLY"
        mix.inputs["Factor"].default_value = 1
        colours = [s for s in mix.inputs if s.type == "RGBA"]
        links.new(result, colours[0])
        links.new(brick.outputs["Color"], colours[1])
        result = next(s for s in mix.outputs if s.type == "RGBA")

    links.new(result, shader.inputs["Base Color"])
    materials[name] = material
    return material


def finish(mesh, material, smooth=False, bevel=0.0, parent=None):
    data = bpy.data.meshes.new("part")
    bmesh.ops.recalc_face_normals(mesh, faces=mesh.faces)
    mesh.to_mesh(data)
    mesh.free()
    data.materials.append(P[material])
    for face in data.polygons:
        face.use_smooth = smooth
    part = bpy.data.objects.new("part", data)
    bpy.context.scene.collection.objects.link(part)
    part.parent = parent

    if bevel:
        edge = part.modifiers.new("edge", "BEVEL")
        edge.width = bevel * UNIT
        edge.segments = 2
    return part


def group(at=(0, 0, 0), turn=(0, 0, 0), parent=None):
    empty = bpy.data.objects.new("group", None)
    empty.location = Vector(at) * UNIT
    empty.rotation_euler = Euler([math.radians(a) for a in turn])
    empty.parent = parent
    bpy.context.scene.collection.objects.link(empty)
    return empty


def box(material, at, size, turn=(0, 0, 0), bevel=0.8, parent=None):
    """A box whose centre is `at`."""
    mesh = bmesh.new()
    bmesh.ops.create_cube(mesh, size=1)
    place = (Matrix.Translation(Vector(at) * UNIT)
             @ Euler([math.radians(a) for a in turn]).to_matrix().to_4x4()
             @ Matrix.Diagonal((*(Vector(size) * UNIT), 1)))
    mesh.transform(place)
    return finish(mesh, material, bevel=bevel, parent=parent)


def tube(material, start, end, r1, r2=None, sides=20, parent=None):
    """A cylinder or cone between two points."""
    start, end = Vector(start) * UNIT, Vector(end) * UNIT
    axis = end - start
    mesh = bmesh.new()
    bmesh.ops.create_cone(mesh, cap_ends=True, segments=sides, radius1=r1 * UNIT,
                          radius2=(r1 if r2 is None else r2) * UNIT, depth=axis.length)
    mesh.transform(Matrix.Translation((start + end) / 2)
                   @ axis.to_track_quat("Z", "Y").to_matrix().to_4x4())
    part = finish(mesh, material, smooth=sides > 8, parent=parent)
    if sides > 8:
        part.modifiers.new("split", "EDGE_SPLIT").split_angle = math.radians(40)
    return part


def slab(material, outline, thick, parent=None, bevel=0.5):
    """A thin plate. `outline` holds (x, y, z) corners; it thickens downwards evenly."""
    mesh = bmesh.new()
    points = [Vector(p) * UNIT for p in outline]
    normal = (points[1] - points[0]).cross(points[2] - points[0]).normalized()
    half = normal * thick * UNIT / 2
    top = [mesh.verts.new(p + half) for p in points]
    low = [mesh.verts.new(p - half) for p in points]
    mesh.faces.new(top)
    mesh.faces.new(reversed(low))
    for i in range(len(points)):
        j = (i + 1) % len(points)
        mesh.faces.new((top[i], low[i], low[j], top[j]))
    return finish(mesh, material, bevel=bevel, parent=parent)


def loft(material, sections, sides=24, power=2.0, parent=None, smooth=True):
    """A body along x. Each section is (x, z centre, half width, half height)."""
    mesh = bmesh.new()
    rings = []
    for x, z, wide, high in sections:
        ring = []
        for i in range(sides):
            angle = 2 * math.pi * i / sides
            c, s = math.cos(angle), math.sin(angle)
            y = math.copysign(abs(c) ** (2 / power), c) * wide
            h = math.copysign(abs(s) ** (2 / power), s) * high
            ring.append(mesh.verts.new(Vector((x, y, z + h)) * UNIT))
        rings.append(ring)
    for a, b in zip(rings, rings[1:]):
        for i in range(sides):
            j = (i + 1) % sides
            mesh.faces.new((a[i], a[j], b[j], b[i]))
    mesh.faces.new(rings[0])
    mesh.faces.new(reversed(rings[-1]))
    part = finish(mesh, material, smooth=smooth, parent=parent)
    if smooth:
        part.modifiers.new("split", "EDGE_SPLIT").split_angle = math.radians(38)
    return part


def petrel(turn, nozzle=0):
    """A stubby jump jet, nose along x: deep nose, cranked wing, twin tails, four swivelling nozzles.
    `nozzle` is 0 for forward flight and 90 for the hover."""
    whole = group(turn=turn)

    loft("hull", [(63, -2, .6, .6), (60, -1.6, 2.6, 2.4), (50, -.5, 6, 5.6), (36, 1, 10, 10),
                  (18, 2, 12, 12), (-6, 2, 12.6, 11.6), (-30, 2, 11, 9.4),
                  (-48, 2.6, 7, 5.6), (-54, 2.8, 5, 4)], power=2.4, parent=whole)
    loft("belly", [(48, -4.4, 4, 2.2), (30, -5.4, 8, 4), (4, -6.6, 9.6, 4.6),
                   (-26, -5, 8, 3.6), (-44, -1.4, 4, 1.6)], parent=whole)
    tube("black", (-52, 0, 2.8), (-57, 0, 2.8), 4.2, 3.4, parent=whole)
    tube("steel", (63, 0, -2), (71, 0, -2.4), .7, .3, 8, parent=whole)

    # Canopy, its frame and a spine fairing.
    loft("glass", [(45, 5, 1, .6), (40, 7.2, 4, 3.4), (31, 10, 5.4, 5.4), (20, 10.6, 5.2, 5.2),
                   (10, 9, 3.6, 3.6)], parent=whole)
    box("hull", (28.5, 0, 11), (1.2, 11, 10.8), bevel=.2, parent=whole)
    loft("hull", [(14, 9, 4.4, 4.6), (-4, 10, 4.2, 4.2), (-30, 8, 3, 3), (-46, 5, 1, 1)],
         parent=whole)

    for side in (-1, 1):
        # Air intake: a dark mouth inside a pale cowl.
        loft("hull", [(24, 1, 4.6, 7.2), (10, .6, 5, 7.4), (-10, 0, 3.6, 6)], power=3.4,
             parent=group((0, side * 10.6, 0), parent=whole))
        box("black", (24.2, side * 10.6, 1), (1, 6.6, 11.6), bevel=1.4, parent=whole)

        # Cranked wing: the inner panel droops, the outer panel rises.
        inner = [(16, 11, 5), (-30, 11, 5), (-32, 32, 1.5), (-6, 32, 1.5)]
        outer = [(-6, 32, 1.5), (-32, 32, 1.5), (-37, 60, 8), (-25, 60, 8)]
        slab("hull", [(x, y * side, z) for x, y, z in inner], 2.4, parent=whole)
        slab("hull", [(x, y * side, z) for x, y, z in outer], 1.6, parent=whole)
        slab("rust", [(-25, 60 * side, 8), (-37, 60 * side, 8), (-37.6, 64 * side, 9),
                      (-28, 64 * side, 9)], 1.8, parent=whole)
        tube("belly", (6, side * 32, -1.6), (-24, side * 32, -1.6), 1.9, 1.5, 12, parent=whole)

        # Tailplane, fin and the rust band that marks the Petrel.
        slab("hull", [(-38, side * 7, 3), (-53, side * 7, 3), (-58, side * 26, 1),
                      (-50, side * 26, 1)], 1.3, parent=whole)
        root, tip = side * 7.5, side * 14
        low = [(-26, root, 6), (-51, root, 6), (-55, (root * 2 + tip) / 3, 14.5),
               (-36, (root * 2 + tip) / 3, 14.5)]
        band = [(-36, (root * 2 + tip) / 3, 14.5), (-55, (root * 2 + tip) / 3, 14.5),
                (-58.5, (root + tip * 2) / 3, 22.5), (-44.5, (root + tip * 2) / 3, 22.5)]
        cap = [(-44.5, (root + tip * 2) / 3, 22.5), (-58.5, (root + tip * 2) / 3, 22.5),
               (-62, tip, 31), (-53, tip, 31)]
        for colour, corners in (("hull", low), ("rust", band), ("hull", cap)):
            slab(colour, corners, 1.7, parent=whole, bevel=.3)

        # Swivelling nozzles.
        for x, z in ((11, -2.5), (-19, -1.5)):
            joint = group((x, side * 14.2, z), (0, -nozzle, 0), parent=whole)
            tube("belly", (0, -side * 3, 0), (0, side * 2.4, 0), 6.6, 6, parent=joint)
            tube("steel", (1, side * 1.4, 0), (-12, side * 1.4, 0), 4.9, 4, parent=joint)
            tube("black", (-11.4, side * 1.4, 0), (-12.4, side * 1.4, 0), 3.3, 3.3, parent=joint)

    box("rust", (44, 0, 1), (3, 13.2, 9.4), bevel=2, parent=whole)

    return whole


# --- the picture -------------------------------------------------------------

def node(tree, kind):
    return next(n for n in tree.nodes if n.type == kind)


def sky(scene):
    """The dull blue-grey light under a storm."""
    world = bpy.data.worlds.new("sky")
    scene.world = world
    background = node(world.node_tree, "BACKGROUND")
    background.inputs["Color"].default_value = (0.10, 0.15, 0.23, 1)
    background.inputs["Strength"].default_value = 0.9


def near_light(scene):
    """Low sun through a break in the cloud, so the aircraft stands out from the dark."""
    data = bpy.data.lights.new("near light", "SUN")
    data.color = (1.0, 0.84, 0.68)
    data.energy = 6.5
    data.angle = 0.05
    lamp = bpy.data.objects.new("near light", data)
    lamp.rotation_euler = Vector((-0.75, 0.55, -0.34)).to_track_quat("-Z", "Y").to_euler()
    scene.collection.objects.link(lamp)


def sea():
    bpy.ops.mesh.primitive_plane_add(location=(0, 0, -60), size=9000)
    material = bpy.data.materials.new("water")
    tree = material.node_tree
    shader = node(tree, "BSDF_PRINCIPLED")
    shader.inputs["Base Color"].default_value = (0.008, 0.035, 0.06, 1)
    shader.inputs["Roughness"].default_value = 0.18
    shader.inputs["IOR"].default_value = 1.33
    place = tree.nodes.new("ShaderNodeNewGeometry")
    waves = tree.nodes.new("ShaderNodeTexNoise")
    waves.inputs["Scale"].default_value = 0.09
    waves.inputs["Detail"].default_value = 8
    bump = tree.nodes.new("ShaderNodeBump")
    bump.inputs["Distance"].default_value = 5
    tree.links.new(place.outputs["Position"], waves.inputs["Vector"])
    tree.links.new(waves.outputs["Fac"], bump.inputs["Height"])
    tree.links.new(bump.outputs["Normal"], shader.inputs["Normal"])
    bpy.context.object.data.materials.append(material)


def clouds():
    """Heavy storm cloud, far behind the aircraft."""
    bpy.ops.mesh.primitive_cube_add(location=(-900, 1000, 170), scale=(1100, 500, 229))
    material = bpy.data.materials.new("cloud")
    tree = material.node_tree
    tree.nodes.remove(node(tree, "BSDF_PRINCIPLED"))
    # World coordinates, because the box is stretched.
    place = tree.nodes.new("ShaderNodeNewGeometry")
    flat = tree.nodes.new("ShaderNodeVectorMath")
    flat.operation = "MULTIPLY"
    flat.inputs[1].default_value = (1, 1, 2.2)
    puffs = tree.nodes.new("ShaderNodeTexNoise")
    puffs.inputs["Scale"].default_value = 0.0045
    puffs.inputs["Detail"].default_value = 10
    puffs.inputs["Roughness"].default_value = 0.6
    shape = tree.nodes.new("ShaderNodeMapRange")
    shape.inputs["From Min"].default_value = 0.47
    shape.inputs["From Max"].default_value = 0.56
    shape.inputs["To Max"].default_value = 0.03
    volume = tree.nodes.new("ShaderNodeVolumePrincipled")
    volume.inputs["Anisotropy"].default_value = 0.4
    volume.inputs["Color"].default_value = (0.5, 0.56, 0.68, 1)
    tree.links.new(place.outputs["Position"], flat.inputs[0])
    tree.links.new(flat.outputs["Vector"], puffs.inputs["Vector"])
    tree.links.new(puffs.outputs["Fac"], shape.inputs["Value"])
    tree.links.new(shape.outputs["Result"], volume.inputs["Density"])
    tree.links.new(volume.outputs["Volume"], node(tree, "OUTPUT_MATERIAL").inputs["Volume"])
    bpy.context.object.data.materials.append(material)


def lightning(scene, seed):
    """A forked bolt from the cloud to the sea, beyond the nose, and its flash."""
    pick = random.Random(seed)
    across = Vector((0.745, 0.667, 0))
    top = Vector((17, -19, 0)) + Vector((-0.667, 0.745, 0)) * 640 + across * 82

    def fork(at, lean, lowest, thick):
        while at.z > lowest and thick > 0.35:
            step = pick.uniform(9, 20)
            end = at + across * (lean * step + pick.uniform(-12, 12)) - Vector((0, 0, step))
            tube("bolt", at / UNIT, end / UNIT, thick / UNIT, thick * 0.97 / UNIT, 8)
            if thick > 1.2 and pick.random() < 0.3:
                fork(end, pick.choice((-1, 1)) * pick.uniform(0.6, 1.1), end.z - pick.uniform(35, 75), thick * 0.5)
            at, thick = end, thick * 0.97

    fork(top + Vector((0, 0, 170)), -0.1, -58, 2.4)

    flash = bpy.data.lights.new("flash", "POINT")
    flash.color = (0.62, 0.74, 1.0)
    flash.energy = 9e5
    flash.shadow_soft_size = 20
    lamp = bpy.data.objects.new("flash", flash)
    lamp.location = top + Vector((-0.667, 0.745, 0)) * 60 + Vector((0, 0, 120))
    scene.collection.objects.link(lamp)


def camera(scene, at, target, lens):
    data = bpy.data.cameras.new("camera")
    data.lens = lens
    data.clip_end = 5000
    eye = bpy.data.objects.new("camera", data)
    eye.location = at
    eye.rotation_euler = (Vector(target) - Vector(at)).to_track_quat("-Z", "Y").to_euler()
    scene.collection.objects.link(eye)
    scene.camera = eye


def use_gpu(scene):
    """Cycles on the graphics card where there is one, otherwise on the processor."""
    preferences = bpy.context.preferences.addons["cycles"].preferences
    try:
        preferences.compute_device_type = "METAL"
    except TypeError:
        return
    preferences.get_devices()
    for device in preferences.devices:
        device.use = True
    scene.cycles.device = "GPU"


bpy.ops.wm.read_factory_settings(use_empty=True)
scene = bpy.context.scene
scene.render.engine = "CYCLES"
use_gpu(scene)
scene.cycles.samples = 200
scene.cycles.use_denoising = True
scene.cycles.volume_bounces = 6
scene.render.resolution_x = scene.render.resolution_y = SIZE
scene.render.image_settings.file_format = "PNG"
scene.view_settings.view_transform = "AgX"
scene.view_settings.look = "AgX - High Contrast"

BOLT = 2  # which of the random bolts to draw
P = {
    "hull": paint("hull", (0.84, 0.81, 0.74), 0.36, 0.1, panels=9, grime=0.18),
    "belly": paint("belly", (0.26, 0.30, 0.36), 0.42, 0.1, panels=9),
    "rust": paint("rust", (0.80, 0.13, 0.02), 0.34, grime=0.2),
    "glass": paint("glass", (0.02, 0.04, 0.06), 0.03, 0.5, grime=0),
    "steel": paint("steel", (0.24, 0.24, 0.26), 0.3, 0.9),
    "bolt": paint("bolt", (0.72, 0.82, 1.0), glow=9),
    "black": paint("black", (0.02, 0.02, 0.025), 0.7),
}
sky(scene)
near_light(scene)
sea()
clouds()
lightning(scene, BOLT)
petrel(turn=(16, -12, 0))
camera(scene, at=(17, -19, 1.5), target=(-0.1, 0, 0.9), lens=70)
scene.render.filepath = str(OUT)
bpy.ops.render.render(write_still=True)
