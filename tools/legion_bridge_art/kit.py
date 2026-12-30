"""Shapes, materials and light for Legion Bridge's pictures. Everything is modelled here.

One metre is a hundred of the game's units. x runs along the picture from its middle, z up
from the level of the banks, and y away from the viewer. The front of the bridge is at y = 0,
where the picture and the game's units match exactly.
"""

import math
import os
import random
import sys

import bmesh
import bpy
from mathutils import Euler, Matrix, Vector, noise

BANK = 296            # the game's units down to the level of the banks
EYE, AWAY = 0.9, 22   # the camera's height, and its distance from the bridge
SCALE = 1.5           # pixels for each of the game's units

os.nice(10)


def place(x, y):
    """A place in the picture, in the game's units, as x and z."""
    return (x - 640) / 100, (BANK - y) / 100


def log(*words):
    print(*words, file=sys.stderr, flush=True)


# --- the scene ---------------------------------------------------------------

def fresh(samples):
    bpy.ops.wm.read_factory_settings(use_empty=True)
    scene = bpy.context.scene
    scene.render.engine = "CYCLES"
    cycles = scene.cycles
    cycles.samples = samples
    cycles.use_denoising = True
    cycles.max_bounces = 6
    cycles.sample_clamp_indirect = 4
    scene.render.threads_mode = "FIXED"
    scene.render.threads = 8
    prefs = bpy.context.preferences.addons["cycles"].preferences
    if "--cpu" not in sys.argv:
        prefs.compute_device_type = "METAL"
        prefs.get_devices()
        for device in prefs.devices:
            device.use = device.type == "METAL"
        cycles.device = "GPU"
    scene.view_settings.view_transform = "AgX"
    scene.view_settings.look = "AgX - Medium High Contrast"
    scene.render.image_settings.file_format = "PNG"
    MATERIALS.clear()
    return scene


def camera(scene, left, top, width, height, clear=False, scale=SCALE):
    """Shows a rectangle of the picture, given in the game's units."""
    data = bpy.data.cameras.new("eye")
    eye = bpy.data.objects.new("eye", data)
    scene.collection.objects.link(eye)
    eye.location = (0, -AWAY, EYE)
    eye.rotation_euler = (math.pi / 2, 0, 0)
    data.sensor_fit = "HORIZONTAL"
    data.sensor_width = 36
    data.lens = 36 * AWAY / (width / 100)
    x, z = place(left + width / 2, top + height / 2)
    data.shift_x = x * 100 / width
    data.shift_y = (z - EYE) * 100 / width
    data.clip_end = 2000
    scene.camera = eye
    render = scene.render
    render.resolution_x, render.resolution_y = round(width * scale), round(height * scale)
    render.film_transparent = clear
    render.image_settings.color_mode = "RGBA" if clear else "RGB"
    return eye


def sun(scene, strength=4.0, colour=(1, .93, .8), turn=(50, 0, -38), soft=1.2):
    light = bpy.data.lights.new("sun", "SUN")
    light.energy, light.color, light.angle = strength, colour, math.radians(soft)
    lamp = bpy.data.objects.new("sun", light)
    lamp.rotation_euler = [math.radians(a) for a in turn]
    scene.collection.objects.link(lamp)
    return lamp


def shoot(scene, path):
    scene.render.filepath = str(path)
    bpy.ops.render.render(write_still=True)
    log("rendered", path)


# --- materials ---------------------------------------------------------------

MATERIALS = {}


def rgb(value):
    """An sRGB hex colour, as Blender's linear light."""
    parts = [((value >> shift) & 255) / 255 for shift in (16, 8, 0)]
    return tuple(p / 12.92 if p <= .04045 else ((p + .055) / 1.055) ** 2.4 for p in parts)


class Paint:
    """A principled material, and short ways to wire textures into it."""

    def __init__(self, name):
        self.material = bpy.data.materials.new(name)
        tree = self.material.node_tree
        self.nodes, self.links = tree.nodes, tree.links
        self.shader = next(n for n in self.nodes if n.type == "BSDF_PRINCIPLED")
        self.where = self.nodes.new("ShaderNodeTexCoord").outputs["Object"]

    def node(self, kind, **settings):
        node = self.nodes.new("ShaderNode" + kind)
        for key, value in settings.items():
            setattr(node, key, value)
        return node

    def set(self, **values):
        for key, value in values.items():
            socket = self.shader.inputs[key.replace("_", " ")]
            socket.default_value = (*value, 1) if isinstance(value, tuple) and len(value) == 3 \
                and socket.type == "RGBA" else value
        return self

    def noise(self, scale, detail=6, rough=.6, stretch=None, warp=0.0):
        node = self.node("TexNoise")
        node.inputs["Scale"].default_value = scale
        node.inputs["Detail"].default_value = detail
        node.inputs["Roughness"].default_value = rough
        node.inputs["Distortion"].default_value = warp
        self.links.new(self.stretched(stretch), node.inputs["Vector"])
        return node.outputs["Fac"]

    def stretched(self, by):
        if by is None:
            return self.where
        mapping = self.node("Mapping")
        mapping.inputs["Scale"].default_value = by
        self.links.new(self.where, mapping.inputs["Vector"])
        return mapping.outputs["Vector"]

    def cells(self, scale, feature="DISTANCE_TO_EDGE", stretch=None):
        node = self.node("TexVoronoi", feature=feature)
        node.inputs["Scale"].default_value = scale
        self.links.new(self.stretched(stretch), node.inputs["Vector"])
        return node.outputs["Distance"]

    def ramp(self, value, *stops):
        node = self.node("ValToRGB")
        ramp = node.color_ramp
        while len(ramp.elements) < len(stops):
            ramp.elements.new(.5)
        for element, (at, colour) in zip(ramp.elements, stops):
            element.position = at
            element.color = (*colour, 1)
        self.links.new(value, node.inputs["Fac"])
        return node.outputs["Color"]

    def blend(self, a, b, share, kind="MIX"):
        node = self.node("Mix", data_type="RGBA", blend_type=kind)
        colours = [s for s in node.inputs if s.type == "RGBA"]
        for socket, value in zip((node.inputs[0], *colours), (share, a, b)):
            if isinstance(value, bpy.types.NodeSocket):
                self.links.new(value, socket)
            else:
                socket.default_value = (*value, 1) if isinstance(value, tuple) else value
        return next(s for s in node.outputs if s.type == "RGBA")

    def each(self):
        """A random number for each object."""
        return self.node("ObjectInfo").outputs["Random"]

    def colour(self, socket):
        self.links.new(socket, self.shader.inputs["Base Color"])
        return self

    def bumps(self, *heights):
        """Each is a texture, a strength and a depth in metres."""
        before = None
        for height, strength, depth in heights:
            node = self.node("Bump")
            node.inputs["Strength"].default_value = strength
            node.inputs["Distance"].default_value = depth
            self.links.new(height, node.inputs["Height"])
            if before:
                self.links.new(before, node.inputs["Normal"])
            before = node.outputs["Normal"]
        self.links.new(before, self.shader.inputs["Normal"])
        return self


def paint(name, make):
    """The material of a name, made the first time it is asked for."""
    if name not in MATERIALS:
        brush = Paint(name)
        make(brush)
        MATERIALS[name] = brush.material
    return MATERIALS[name]


def stone(name, light, dark, scale=1.0, rough=.85):
    """Weathered stone, a little different on every block."""
    def make(p):
        broad = p.noise(1.6 * scale, 8)
        grain = p.noise(22 * scale, 8, .7)
        base = p.ramp(broad, (.3, dark), (.7, light))
        tint = p.ramp(p.each(), (0, (.72, .7, .68)), (1, (1.12, 1.06, 1)))
        base = p.blend(base, tint, 1.0, "MULTIPLY")
        speck = p.ramp(grain, (.36, (.55, .52, .5)), (.52, (1, 1, 1)))
        p.colour(p.blend(base, speck, .7, "MULTIPLY")).set(Roughness=rough)
        p.bumps((broad, .5, .05), (grain, .55, .012), (p.cells(9 * scale), .25, .01))
    return paint(name, make)


def plain(name, colour, rough=.5, metal=0.0, grain=0.0, sheen=0.0, coat=0.0, soft=0.0):
    def make(p):
        p.set(Base_Color=colour, Roughness=rough, Metallic=metal)
        if sheen:
            p.shader.inputs["Sheen Weight"].default_value = sheen
        if coat:
            p.shader.inputs["Coat Weight"].default_value = coat
        if soft:
            p.shader.inputs["Subsurface Weight"].default_value = soft
            p.shader.inputs["Subsurface Radius"].default_value = (.06, .025, .012)
        if grain:
            wear = p.noise(14, 7)
            dull = tuple(c * (1 - grain) for c in colour)
            p.colour(p.ramp(wear, (.38, dull), (.62, colour)))
            p.bumps((p.noise(60, 5), .2, .004))
    return paint(name, make)


# --- shapes ------------------------------------------------------------------

def put(mesh, material, name="part", smooth=False, bevel=0.0, parent=None, collection=None):
    """Turns a bmesh into an object."""
    data = bpy.data.meshes.new(name)
    bmesh.ops.recalc_face_normals(mesh, faces=mesh.faces)
    mesh.to_mesh(data)
    mesh.free()
    if material:
        data.materials.append(material)
    if smooth:
        for face in data.polygons:
            face.use_smooth = True
    thing = bpy.data.objects.new(name, data)
    (collection or bpy.context.scene.collection).objects.link(thing)
    thing.parent = parent
    if bevel:
        edge = thing.modifiers.new("edge", "BEVEL")
        edge.width, edge.segments, edge.limit_method = bevel, 3, "ANGLE"
    return thing


def box(material, at, size, turn=(0, 0, 0), bevel=.02, parent=None, rough=0.0, seed=0, cuts=4):
    """A box round a middle. `rough` pushes its faces about, as if it were hewn."""
    mesh = bmesh.new()
    bmesh.ops.create_cube(mesh, size=1)
    if rough:
        bmesh.ops.subdivide_edges(mesh, edges=mesh.edges, cuts=cuts, use_grid_fill=True)
    mesh.transform(Matrix.Diagonal((*size, 1)))
    if rough:
        for vert in mesh.verts:
            spot = vert.co * 2.2 + Vector((seed * 7.3, seed * 3.1, 0))
            vert.co += noise.noise_vector(spot) * rough
    thing = put(mesh, material, bevel=bevel, parent=parent, smooth=bool(rough))
    thing.location = at
    thing.rotation_euler = [math.radians(a) for a in turn]
    if rough:
        thing.modifiers.new("split", "EDGE_SPLIT").split_angle = math.radians(50)
    return thing


def ball(material, at, radii, parent=None, turn=(0, 0, 0), detail=4):
    mesh = bmesh.new()
    bmesh.ops.create_icosphere(mesh, subdivisions=detail, radius=1)
    mesh.transform(Matrix.Diagonal((*radii, 1)))
    thing = put(mesh, material, smooth=True, parent=parent)
    thing.location = at
    thing.rotation_euler = [math.radians(a) for a in turn]
    return thing


def tube(material, start, end, r1, r2=None, sides=24, parent=None, bevel=0.0):
    """A cylinder or a cone between two points."""
    start, end = Vector(start), Vector(end)
    axis = end - start
    mesh = bmesh.new()
    bmesh.ops.create_cone(mesh, cap_ends=True, segments=sides, radius1=r1,
                          radius2=r1 if r2 is None else r2, depth=axis.length)
    mesh.transform(Matrix.Translation((start + end) / 2)
                   @ axis.to_track_quat("Z", "Y").to_matrix().to_4x4())
    thing = put(mesh, material, smooth=True, parent=parent, bevel=bevel)
    thing.modifiers.new("split", "EDGE_SPLIT").split_angle = math.radians(40)
    return thing


def prism(material, outline, front, back, bevel=.02, parent=None):
    """An outline of (x, z) corners, solid from y = front to y = back."""
    mesh = bmesh.new()
    near = [mesh.verts.new((x, front, z)) for x, z in outline]
    far = [mesh.verts.new((x, back, z)) for x, z in outline]
    mesh.faces.new(near)
    mesh.faces.new(reversed(far))
    for i in range(len(outline)):
        j = (i + 1) % len(outline)
        mesh.faces.new((near[i], far[i], far[j], near[j]))
    return put(mesh, material, bevel=bevel, parent=parent)


def turned(material, profile, at=(0, 0, 0), sides=40, parent=None):
    """A shape spun round z from (radius, height) points."""
    mesh = bmesh.new()
    rings = []
    for radius, high in profile:
        rings.append([mesh.verts.new((radius * math.cos(2 * math.pi * k / sides),
                                      radius * math.sin(2 * math.pi * k / sides), high))
                      for k in range(sides)])
    for a, b in zip(rings, rings[1:]):
        for k in range(sides):
            mesh.faces.new((a[k], a[(k + 1) % sides], b[(k + 1) % sides], b[k]))
    thing = put(mesh, material, smooth=True, parent=parent)
    thing.location = at
    thing.modifiers.new("split", "EDGE_SPLIT").split_angle = math.radians(45)
    return thing


def copy(thing, at, size=1.0, turn=0.0, tilt=0.0):
    """Another of the same mesh, which costs almost nothing to render."""
    twin = bpy.data.objects.new("copy", thing.data)
    bpy.context.scene.collection.objects.link(twin)
    twin.location = at
    twin.scale = (size, size, size) if isinstance(size, (int, float)) else size
    twin.rotation_euler = (math.radians(tilt), 0, math.radians(turn))
    return twin


def hidden(thing):
    """Keeps a pattern to copy from out of the picture."""
    thing.hide_render = True
    return thing
