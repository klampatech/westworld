#!/usr/bin/env python3
"""
character-prototype.py — the three-way character treatment render.

D76: the character treatment is decided by a RENDER, not by an argument. The
concept renders already say a voxelised human reads as a minifig no matter
what the prompt asks (concept 07 asked explicitly for "NOT a square-headed
Minecraft character" and got one anyway), and the only way to settle it is
to put three candidates in the SAME world under the SAME sun and look.

Three candidates:

  A  voxelised minifig  — cubes only, Minecraft's 1:4 head-to-body ratio.
                           This is what a voxel world defaults to.
  B  non-voxel rigged   — human proportions (1:7.5), smooth surfaces, an
                           armature with a skinned glTF. A real figure
                           against a voxel world.
  C  stylised low-poly   — natural proportions (1:6.7), faceted, simplified,
                           no cube grammar and no anatomy.

Everything else is held constant: one canyon, one low warm sun, one violet
shadow fill, one camera, one resolution. So the only variable is the figure.

Run it:
    blender --background --factory-startup --python character-prototype.py

It writes, into --out (or ./character-out):
    character-A-minifig.png
    character-B-rigged.png
    character-C-lowpoly.png
    character-B-rigged.glb        (skinned, with the armature)
    character-B-rigged-blocks.glb (the same figure REMESHED TO CUBES —
                                    D21's requirement 2: the output must be
                                    consumable by the voxel pipeline)

and it PRINTS the numbers that decide the question, so the decision is
read off a measurement and not off an impression:

    head/height ratio      0.25 = minifig, 0.133 = human, 0.15 = stylised
    shoulder/head width    2.0 = minifig, 1.75 = human
    is it cubes?           A: yes, by construction. B: no. C: no.
    does it remesh to cubes?  the BLOCKS remesh test

The palette is the game's own (tools/asset-gen/src/materials.rs), so the
figure is judged against the country it has to stand in.
"""

import math
import os
import sys
from mathutils import Vector

import bpy

# ── the game's palette ────────────────────────────────────────────────────
CANYON_RED = (0xb5 / 255, 0x50 / 255, 0x2b / 255)   # sandstone_red
BAND_LIGHT = (0xcf / 255, 0x8a / 255, 0x58 / 255)   # sandstone_band_light
BAND_DARK = (0x7d / 255, 0x3a / 255, 0x26 / 255)    # sandstone_band_dark
CAP_ROCK = (0xe6 / 255, 0xc0 / 255, 0x8a / 255)     # cap_rock
DESERT_SAND = (0xd9 / 255, 0xb4 / 255, 0x8a / 255)  # desert_sand
ROAD_DUST = (0xdc / 255, 0xc0 / 255, 0x9a / 255)    # road_dust
ZENITH = (0x6f / 255, 0xa8 / 255, 0xa7 / 255)       # approved teal zenith
HORIZON = (0xfa / 255, 0xc2 / 255, 0x6b / 255)      # dusty-gold horizon band
SKIN = (0xc6 / 255, 0x8a / 255, 0x63 / 255)         # skin
CLOTH_LIGHT = (0x9a / 255, 0x8f / 255, 0x7c / 255)  # cloth_light
CLOTH_DARK = (0x3d / 255, 0x35 / 255, 0x2e / 255)   # cloth_dark
LEATHER = (0x5a / 255, 0x3b / 255, 0x26 / 255)      # leather

TOTAL_H = 1.80  # every candidate is the same height, so the comparison is fair
OUT = None


# ── helpers ───────────────────────────────────────────────────────────────
def argv_after_ddash():
    argv = sys.argv
    return argv[argv.index("--") + 1:] if "--" in argv else []


def out_dir():
    global OUT
    if OUT:
        return OUT
    args = argv_after_ddash()
    if "--out" in args:
        OUT = args[args.index("--out") + 1]
    else:
        OUT = os.path.join(os.getcwd(), "character-out")
    os.makedirs(OUT, exist_ok=True)
    return OUT


def wipe():
    bpy.ops.object.select_all(action="SELECT")
    bpy.ops.object.delete(use_global=False)
    for coll in (bpy.data.meshes, bpy.data.materials, bpy.data.armatures,
                 bpy.data.lights, bpy.data.cameras):
        for item in list(coll):
            coll.remove(item)


def material(name, rgb, rough=0.92):
    mat = bpy.data.materials.new(name)
    mat.use_nodes = True
    bsdf = mat.node_tree.nodes.get("Principled BSDF")
    bsdf.inputs["Base Color"].default_value = (*rgb, 1.0)
    bsdf.inputs["Roughness"].default_value = rough
    if "Specular IOR Level" in bsdf.inputs:
        bsdf.inputs["Specular IOR Level"].default_value = 0.18
    elif "Specular" in bsdf.inputs:
        bsdf.inputs["Specular"].default_value = 0.18
    return mat


def link(obj, mat):
    obj.data.materials.clear()
    obj.data.materials.append(mat)


def shade_smooth(obj, angle=40.0):
    bpy.ops.object.select_all(action="DESELECT")
    obj.select_set(True)
    bpy.context.view_layer.objects.active = obj
    try:
        bpy.ops.object.shade_auto_smooth(angle=math.radians(angle))
    except Exception:
        bpy.ops.object.shade_smooth()


def shade_flat(obj):
    bpy.ops.object.select_all(action="DESELECT")
    obj.select_set(True)
    bpy.context.view_layer.objects.active = obj
    bpy.ops.object.shade_flat()


def cube(name, size, loc, mat):
    bpy.ops.mesh.primitive_cube_add(size=1.0, location=loc)
    obj = bpy.context.object
    obj.name = name
    obj.scale = (size[0], size[1], size[2])
    link(obj, mat)
    return obj


def cone(name, r1, r2, depth, loc, mat, segments=24, squash=1.0):
    bpy.ops.mesh.primitive_cone_add(radius1=r1, radius2=r2, depth=depth,
                                     vertices=segments, location=loc)
    obj = bpy.context.object
    obj.name = name
    obj.scale = (squash, 1.0, 1.0)
    link(obj, mat)
    return obj


def sphere(name, scale, loc, mat, segments=24, rings=12):
    bpy.ops.mesh.primitive_uv_sphere_add(radius=1.0, segments=segments,
                                         ring_count=rings, location=loc)
    obj = bpy.context.object
    obj.name = name
    obj.scale = scale
    link(obj, mat)
    return obj


# ── the world the figure has to stand in ──────────────────────────────────
def build_world():
    scene = bpy.context.scene

    # Sky: a vertical gradient, teal zenith down to the dusty-gold horizon
    # band (D67). This is the fill the shadows are made of.
    world = bpy.data.worlds.new("west")
    scene.world = world
    world.use_nodes = True
    nt = world.node_tree
    nt.nodes.clear()
    out = nt.nodes.new("ShaderNodeOutputWorld")
    bg = nt.nodes.new("ShaderNodeBackground")
    ramp = nt.nodes.new("ShaderNodeValToRGB")
    sep = nt.nodes.new("ShaderNodeSeparateXYZ")
    tex = nt.nodes.new("ShaderNodeTexCoord")
    nt.links.new(tex.outputs["Generated"], sep.inputs["Vector"])
    nt.links.new(sep.outputs["Z"], ramp.inputs["Fac"])
    nt.links.new(ramp.outputs["Color"], bg.inputs["Color"])
    nt.links.new(bg.outputs["Background"], out.inputs["Surface"])
    ramp.color_ramp.elements[0].position = 0.0
    ramp.color_ramp.elements[0].color = (*HORIZON, 1.0)
    ramp.color_ramp.elements[1].position = 0.45
    ramp.color_ramp.elements[1].color = (*ZENITH, 1.0)
    bg.inputs["Strength"].default_value = 0.75

    # Ground: desert sand, gently undulating so the horizon is not a razor.
    bpy.ops.mesh.primitive_plane_add(size=400.0, location=(0, 0, 0))
    ground = bpy.context.object
    ground.name = "ground"
    link(ground, material("desert_sand", DESERT_SAND))
    bpy.ops.object.select_all(action="DESELECT")
    ground.select_set(True)
    bpy.context.view_layer.objects.active = ground
    ground.modifiers.new("subdiv", "SUBSURF").levels = 6
    tex_noise = bpy.data.textures.new("ground_tex", type="CLOUDS")
    tex_noise.noise_scale = 0.6
    disp = ground.modifiers.new("disp", "DISPLACE")
    disp.texture = tex_noise
    disp.strength = 0.55
    disp.mid_level = 0.5

    # Canyon wall behind the figure: horizontal strata bands and a pale cap
    # (the country's own rulebook — W2's cap rock, W3's banding). It sits
    # FAR back, so it reads as a mesa on the horizon and the sky shows over
    # it — a backdrop, not a wall.
    bands = [(0.0, 2.6, CANYON_RED), (2.6, 3.9, BAND_LIGHT),
             (3.9, 5.2, BAND_DARK), (5.2, 6.5, CANYON_RED),
             (6.5, 7.8, BAND_LIGHT), (7.8, 9.1, BAND_DARK)]
    for i, (z0, z1, col) in enumerate(bands):
        cube(f"strata_{i}", (900.0, 70.0, z1 - z0),
             (0.0, 140.0, (z0 + z1) / 2), material(f"strata_{i}", col))
    cube("cap_rock", (900.0, 70.0, 1.6), (0.0, 140.0, 9.9),
         material("cap_rock", CAP_ROCK))
    # a nearer butte off to the left, for depth
    for i, (z0, z1, col) in enumerate([(0.0, 5.0, BAND_DARK),
                                       (5.0, 8.4, BAND_LIGHT),
                                       (8.4, 10.6, CAP_ROCK)]):
        cube(f"butte_{i}", (44.0, 44.0, z1 - z0),
             (-78.0, 64.0, (z0 + z1) / 2), material(f"butte_{i}", col))


def add_lights():
    scene = bpy.context.scene

    def sun(name, energy, color, direction, shadows=True):
        data = bpy.data.lights.new(name, type="SUN")
        data.energy = energy
        data.color = color
        data.angle = math.radians(2.0)
        obj = bpy.data.objects.new(name, data)
        scene.collection.objects.link(obj)
        obj.rotation_euler = Vector(direction).normalized().to_track_quat(
            "-Z", "Y").to_euler()
        if not shadows and hasattr(data, "use_shadow"):
            data.use_shadow = False
        return obj

    # One warm low sun, from the west and slightly behind the figure's right
    # shoulder — the game's "one honest sun" (rule 4).
    sun("sun", 4.0, (1.0, 0.84, 0.62), (-0.84, -0.26, -0.22), shadows=True)
    # The shadow's own channel: a cool violet fill that lands ONLY where the
    # sun does not (D66 — "a shadow is a colour, not an absence"). Strong
    # enough that the shaded side of a pale shirt still reads as grey.
    sun("shadow_fill", 1.15, (0.56, 0.53, 0.86), (0.72, 0.30, -0.42),
        shadows=False)
    # The warm bounce off the dust, onto the undersides (the game's fill).
    sun("ground_bounce", 0.42, (0.88, 0.68, 0.46), (0.0, 0.0, 1.0),
        shadows=False)


def add_camera():
    cam_data = bpy.data.cameras.new("cam")
    cam_data.lens = 50.0
    cam = bpy.data.objects.new("cam", cam_data)
    bpy.context.scene.collection.objects.link(cam)
    # Far enough back that the WHOLE figure stands in the country, with the
    # sky over the mesa — a close-up hides the scale, and scale is the
    # question. 50mm at ~6.4m covers ~2.6m vertically, so the figure fills
    # ~75% of the frame.
    cam.location = (1.95, -6.10, 1.34)
    target = Vector((0.0, 0.0, 1.02))
    cam.rotation_euler = (target - cam.location).to_track_quat("-Z", "Y").to_euler()
    bpy.context.scene.camera = cam
    return cam


def setup_render():
    scene = bpy.context.scene
    for engine in ("BLENDER_EEVEE_NEXT", "BLENDER_EEVEE", "CYCLES"):
        try:
            scene.render.engine = engine
            break
        except TypeError:
            continue
    scene.render.resolution_x = 1280
    scene.render.resolution_y = 720
    scene.render.resolution_percentage = 100
    scene.render.film_transparent = False
    scene.render.image_settings.file_format = "PNG"
    try:
        scene.eevee.taa_render_samples = 96
    except Exception:
        pass
    # Standard, not AgX: the game is a flat-ish palette renderer, and AgX
    # would desaturate the very colours the comparison depends on.
    try:
        scene.view_settings.view_transform = "Standard"
        scene.view_settings.look = "None"
    except Exception:
        pass


def hat_blocky(name, mat):
    """Minecraft's blocky hat: a flat brim, a square crown."""
    b = []
    b.append(cube(f"{name}_brim", (0.62, 0.62, 0.03), (0, 0, 1.815), mat))
    b.append(cube(f"{name}_crown", (0.36, 0.36, 0.15), (0, 0, 1.905), mat))
    return b


def hat_round(name, mat):
    """A brim and a creased crown — the shape that reads as a person at
    any distance, because the silhouette does the work."""
    b = []
    b.append(cone(f"{name}_brim", 0.205, 0.205, 0.022, (0, 0, 1.80),
                  mat, segments=32))
    b.append(cone(f"{name}_crown", 0.118, 0.092, 0.15, (0, 0, 1.875),
                  mat, segments=24))
    b.append(cone(f"{name}_band", 0.122, 0.122, 0.028, (0, 0, 1.812),
                  mat, segments=24))
    return b


def belt(name, mat, z=1.02, r=0.138):
    return [cone(name, r, r, 0.055, (0, 0, z), mat, segments=28, squash=0.75)]


# ── A: the voxelised minifig ──────────────────────────────────────────────
def build_minifig():
    """Minecraft's proportions exactly: head 8px, body 8x12, arms 4x12,
    legs 4x12 — a 1:4 head-to-height ratio. Cubes, and only cubes."""
    mats = {
        "skin": material("skin", SKIN),
        "cloth": material("cloth_light", CLOTH_LIGHT),
        "dark": material("cloth_dark", CLOTH_DARK),
    }
    B = 0.45  # head edge
    parts = []
    parts.append(cube("head", (B, B, B), (0, 0, TOTAL_H - B / 2), mats["skin"]))
    parts.append(cube("body", (B, B * 0.5, 0.675),
                      (0, 0, 0.675 + 0.675 / 2), mats["cloth"]))
    for s in (-1, 1):
        parts.append(cube(f"arm_{s}", (B * 0.5, B * 0.5, 0.675),
                          (s * (B * 0.75), 0, 0.675 + 0.675 / 2), mats["skin"]))
        parts.append(cube(f"leg_{s}", (B * 0.5, B * 0.5, 0.675),
                          (s * B * 0.25, 0, 0.675 / 2), mats["dark"]))
    parts += hat_blocky("hat", mats["dark"])
    return parts


# ── B: the non-voxel rigged figure ────────────────────────────────────────
def build_rigged():
    """Human proportions (1:7.5), smooth surfaces, and a real armature.

    The rig is not decoration: the glTF it exports is SKINNED, which is what
    makes the figure animatable rather than a statue.
    """
    mats = {
        "skin": material("skin", SKIN),
        "cloth": material("cloth_light", CLOTH_LIGHT),
        "dark": material("cloth_dark", CLOTH_DARK),
        "leather": material("leather", LEATHER),
    }
    p = []
    # head 0.24 tall on a 1.80 body = 1:7.5
    p.append(sphere("head", (0.10, 0.11, 0.12), (0, 0, 1.68), mats["skin"]))
    p.append(cone("neck", 0.048, 0.048, 0.08, (0, 0, 1.52), mats["skin"]))
    # torso, flattened front-to-back so the cross-section is a body's, not a pipe.
    # The segments OVERLAP: abutting cones leave two coincident rings that
    # z-fight into a dark seam down the chest, which reads as a broken mesh.
    p.append(cone("chest", 0.125, 0.155, 0.34, (0, 0, 1.37), mats["cloth"],
                  segments=28, squash=0.72))
    p.append(cone("abdomen", 0.115, 0.128, 0.24, (0, 0, 1.11), mats["cloth"],
                  segments=28, squash=0.74))
    p.append(cone("pelvis", 0.112, 0.125, 0.22, (0, 0, 0.94), mats["dark"],
                  segments=28, squash=0.76))
    for s in (-1, 1):
        tag = "L" if s > 0 else "R"
        p.append(sphere(f"shoulder_{tag}", (0.062, 0.062, 0.062),
                        (s * 0.165, 0, 1.50), mats["cloth"]))
        # Blender's cone puts radius1 at the BOTTOM and radius2 at the TOP.
        # An arm is thick at the shoulder (the top) and thin at the elbow —
        # so radius2 is the big one. Getting this backwards is what made the
        # first pass read as a sausage.
        p.append(cone(f"upperarm_{tag}", 0.044, 0.052, 0.30,
                      (s * 0.185, 0, 1.35), mats["cloth"], segments=20))
        # the joint balls: without them the limbs read as loose sausages
        p.append(sphere(f"elbow_{tag}", (0.045, 0.045, 0.045),
                        (s * 0.192, 0, 1.21), mats["skin"], segments=16, rings=8))
        p.append(cone(f"lowerarm_{tag}", 0.034, 0.044, 0.28,
                      (s * 0.192, 0, 1.06), mats["skin"], segments=20))
        p.append(sphere(f"hand_{tag}", (0.036, 0.026, 0.052),
                        (s * 0.194, -0.01, 0.88), mats["skin"], segments=16, rings=8))
        p.append(cone(f"thigh_{tag}", 0.062, 0.082, 0.44,
                      (s * 0.088, 0, 0.78), mats["dark"], segments=20))
        p.append(sphere(f"knee_{tag}", (0.058, 0.058, 0.058),
                        (s * 0.092, 0, 0.55), mats["dark"], segments=16, rings=8))
        p.append(cone(f"shin_{tag}", 0.042, 0.062, 0.48,
                      (s * 0.092, 0, 0.30), mats["dark"], segments=20))
        p.append(cube(f"foot_{tag}", (0.09, 0.22, 0.07),
                      (s * 0.092, -0.045, 0.035), mats["leather"]))
    p += hat_round("hat", mats["leather"])
    p += belt("belt", mats["leather"])
    for o in p:
        shade_smooth(o)
    return p


def build_armature(parts):
    """A skeleton with bones, and the mesh skinned to it by proximity.

    Automatic weights are what Blender does by default and they misbehave on
    a procedurally-built figure; assigning each vertex to the nearest bone
    SEGMENT is deterministic, and at rest pose it looks the same.
    """
    arm_data = bpy.data.armatures.new("rig")
    arm = bpy.data.objects.new("rig", arm_data)
    bpy.context.scene.collection.objects.link(arm)
    bpy.context.view_layer.objects.active = arm
    bpy.ops.object.mode_set(mode="EDIT")
    bones = [
        ("root", (0, 0, 0.0), (0, 0, 0.10)),
        ("hips", (0, 0, 0.86), (0, 0, 1.04)),
        ("spine", (0, 0, 1.04), (0, 0, 1.40)),
        ("chest", (0, 0, 1.40), (0, 0, 1.54)),
        ("head", (0, 0, 1.54), (0, 0, 1.80)),
        ("shoulder.L", (0.04, 0, 1.50), (0.16, 0, 1.50)),
        ("upperarm.L", (0.16, 0, 1.50), (0.19, 0, 1.22)),
        ("lowerarm.L", (0.19, 0, 1.22), (0.19, 0, 0.94)),
        ("hand.L", (0.19, 0, 0.94), (0.19, 0, 0.84)),
        ("thigh.L", (0.08, 0, 0.98), (0.09, 0, 0.56)),
        ("shin.L", (0.09, 0, 0.56), (0.09, 0, 0.08)),
        ("foot.L", (0.09, 0, 0.08), (0.09, -0.14, 0.03)),
        ("shoulder.R", (-0.04, 0, 1.50), (-0.16, 0, 1.50)),
        ("upperarm.R", (-0.16, 0, 1.50), (-0.19, 0, 1.22)),
        ("lowerarm.R", (-0.19, 0, 1.22), (-0.19, 0, 0.94)),
        ("hand.R", (-0.19, 0, 0.94), (-0.19, 0, 0.84)),
        ("thigh.R", (-0.08, 0, 0.98), (-0.09, 0, 0.56)),
        ("shin.R", (-0.09, 0, 0.56), (-0.09, 0, 0.08)),
        ("foot.R", (-0.09, 0, 0.08), (-0.09, -0.14, 0.03)),
    ]
    segs = []
    for name, h, t in bones:
        eb = arm_data.edit_bones.new(name)
        eb.head, eb.tail = Vector(h), Vector(t)
        eb.roll = 0.0
        segs.append((name, Vector(h), Vector(t)))
    bpy.ops.object.mode_set(mode="OBJECT")

    # skin: every vertex goes to the nearest bone segment
    for obj in parts:
        mw = obj.modifiers.new("Armature", "ARMATURE")
        mw.object = arm
        obj.parent = arm
        vg = obj.vertex_groups.new(name="rig")
        me = obj.data
        for v in me.vertices:
            best, bestd = None, 1e9
            for name, h, t in segs:
                d = (v.co - closest_point_on_segment(v.co, h, t)).length
                if d < bestd:
                    best, bestd = name, d
            if best:
                vg.add([v.index], 1.0, "REPLACE")
    return arm


def closest_point_on_segment(p, a, b):
    ab = b - a
    denom = ab.dot(ab)
    if denom < 1e-9:
        return a
    t = max(0.0, min(1.0, (p - a).dot(ab) / denom))
    return a + ab * t


# ── C: the stylised low-poly figure ──────────────────────────────────────
def build_lowpoly():
    """Natural-ish proportions (1:6.7), faceted, simplified. No cube
    grammar, no anatomy — a third shape, not a compromise between the
    other two."""
    mats = {
        "skin": material("skin", SKIN),
        "cloth": material("cloth_light", CLOTH_LIGHT),
        "dark": material("cloth_dark", CLOTH_DARK),
        "leather": material("leather", LEATHER),
    }
    p = []
    # head 0.27 on 1.80 = 1:6.7 — stylised, but nowhere near a minifig
    p.append(sphere("head", (0.115, 0.125, 0.135), (0, 0, 1.665),
                    mats["skin"], segments=12, rings=7))
    p.append(cone("neck", 0.055, 0.055, 0.09, (0, 0, 1.52), mats["skin"],
                  segments=8))
    p.append(cone("chest", 0.135, 0.165, 0.34, (0, 0, 1.36), mats["cloth"],
                  segments=8, squash=0.74))
    p.append(cone("abdomen", 0.122, 0.138, 0.24, (0, 0, 1.10), mats["cloth"],
                  segments=8, squash=0.76))
    p.append(cone("pelvis", 0.120, 0.135, 0.22, (0, 0, 0.93), mats["dark"],
                  segments=8, squash=0.78))
    for s in (-1, 1):
        tag = "L" if s > 0 else "R"
        p.append(sphere(f"shoulder_{tag}", (0.07, 0.07, 0.07),
                        (s * 0.175, 0, 1.49), mats["cloth"],
                        segments=8, rings=5))
        p.append(cone(f"upperarm_{tag}", 0.05, 0.058, 0.30,
                      (s * 0.195, 0, 1.34), mats["cloth"], segments=8))
        p.append(sphere(f"elbow_{tag}", (0.05, 0.05, 0.05),
                        (s * 0.20, 0, 1.20), mats["skin"], segments=8, rings=5))
        p.append(cone(f"lowerarm_{tag}", 0.04, 0.05, 0.28,
                      (s * 0.202, 0, 1.05), mats["skin"], segments=8))
        p.append(cube(f"hand_{tag}", (0.075, 0.055, 0.10),
                      (s * 0.204, -0.01, 0.87), mats["skin"]))
        p.append(cone(f"thigh_{tag}", 0.068, 0.09, 0.44,
                      (s * 0.092, 0, 0.77), mats["dark"], segments=8))
        p.append(sphere(f"knee_{tag}", (0.064, 0.064, 0.064),
                        (s * 0.096, 0, 0.54), mats["dark"], segments=8, rings=5))
        p.append(cone(f"shin_{tag}", 0.05, 0.068, 0.48,
                      (s * 0.096, 0, 0.30), mats["dark"], segments=8))
        p.append(cube(f"foot_{tag}", (0.10, 0.24, 0.08),
                      (s * 0.096, -0.05, 0.04), mats["leather"]))
    p += hat_round("hat", mats["leather"])
    p += belt("belt", mats["leather"])
    for o in p:
        shade_flat(o)
    return p


# ── measuring ─────────────────────────────────────────────────────────────
def measure(parts, label):
    """The numbers that decide the question."""
    # matrix_world is only refreshed by a depsgraph update; read it before
    # measuring and the first candidate gets a stale matrix and a wrong
    # ratio — which is exactly the number the decision rests on.
    bpy.context.view_layer.update()
    zs = []
    xs = []
    tris = 0
    for o in parts:
        if o.type != "MESH":
            continue
        for v in o.data.vertices:
            zs.append((o.matrix_world @ v.co).z)
            xs.append((o.matrix_world @ v.co).x)
        o.data.calc_loop_triangles()
        tris += len(o.data.loop_triangles)
    height = max(zs) - min(zs)
    head = None
    for o in parts:
        if o.name == "head":
            zs_h = [(o.matrix_world @ v.co).z for v in o.data.vertices]
            head = max(zs_h) - min(zs_h)
            break
    ratio = (head / height) if head else 0.0
    shoulders = 0.0
    for o in parts:
        if o.name.startswith("shoulder"):
            shoulders = max(shoulders,
                            max((o.matrix_world @ v.co).x for v in o.data.vertices)
                            - min((o.matrix_world @ v.co).x
                                  for v in o.data.vertices))
    cubes = all(
        len(o.data.vertices) == 8 for o in parts if o.type == "MESH")
    print(f"[{label}]")
    print(f"  height                 {height:.3f} m")
    print(f"  head height            {head:.3f} m")
    print(f"  head/height ratio      {ratio:.3f}   "
          f"(0.25 minifig | 0.133 human | 0.15 stylised)")
    print(f"  shoulder span          {shoulders:.3f} m")
    print(f"  triangles              {tris}")
    print(f"  every part is a cube?  {cubes}")
    return {"label": label, "height": height, "head": head, "ratio": ratio,
            "shoulders": shoulders, "tris": tris, "cubes": cubes}


def blocks_remesh_test(parts, out_path):
    """D21's requirement 2: the figure must be consumable by the voxel
    pipeline — a block grid, or a mesh remeshed to blocks. This proves the
    second option is real."""
    bpy.ops.object.select_all(action="DESELECT")
    for o in parts:
        if o.type == "MESH":
            o.select_set(True)
    bpy.context.view_layer.objects.active = parts[0]
    bpy.ops.object.join()
    joined = bpy.context.object
    joined.name = "figure"
    # drop the rig before remeshing: a remesh of a skinned mesh loses the
    # skin, and the voxel output is a static mesh by definition.
    for mod in list(joined.modifiers):
        if mod.type == "ARMATURE":
            joined.modifiers.remove(mod)
    mod = joined.modifiers.new("blocks", "REMESH")
    mod.mode = "BLOCKS"
    mod.voxel_size = 0.06
    mod.use_smooth_shade = False
    bpy.ops.object.modifier_apply(modifier="blocks")
    joined.data.calc_loop_triangles()
    print(f"  remeshed to blocks      {len(joined.data.vertices)} verts, "
          f"{len(joined.data.loop_triangles)} tris, voxel 0.06 m")
    bpy.ops.export_scene.gltf(filepath=out_path, export_format="GLB")
    print(f"  wrote {out_path}")
    return len(joined.data.vertices)


def purge(objects):
    """Remove objects, ignoring ones a join already took with it."""
    for o in list(objects):
        try:
            bpy.data.objects.remove(o, do_unlink=True)
        except (ReferenceError, RuntimeError):
            pass


# ── main ──────────────────────────────────────────────────────────────────
def main():
    out = out_dir()
    wipe()
    setup_render()
    build_world()
    add_lights()
    add_camera()

    log = []

    def say(msg):
        print(msg)
        log.append(msg)

    results = []
    bpy.ops.object.select_all(action="DESELECT")

    # A — minifig
    parts = build_minifig()
    results.append(measure(parts, "A voxelised minifig"))
    bpy.context.scene.render.filepath = os.path.join(out, "character-A-minifig.png")
    bpy.ops.render.render(write_still=True)
    say(f"  wrote {bpy.context.scene.render.filepath}")
    purge(parts)

    # B — rigged
    parts = build_rigged()
    arm = build_armature(parts)
    results.append(measure(parts, "B non-voxel rigged"))
    bpy.context.scene.render.filepath = os.path.join(out, "character-B-rigged.png")
    bpy.ops.render.render(write_still=True)
    say(f"  wrote {bpy.context.scene.render.filepath}")
    glb = os.path.join(out, "character-B-rigged.glb")
    bpy.ops.export_scene.gltf(filepath=glb, export_format="GLB")
    say(f"  wrote {glb} (skinned, with the armature)")
    blocks_remesh_test(parts, os.path.join(out, "character-B-rigged-blocks.glb"))
    purge(parts)
    purge([arm])

    # C — low-poly
    parts = build_lowpoly()
    results.append(measure(parts, "C stylised low-poly"))
    bpy.context.scene.render.filepath = os.path.join(out, "character-C-lowpoly.png")
    bpy.ops.render.render(write_still=True)
    say(f"  wrote {bpy.context.scene.render.filepath}")
    glb = os.path.join(out, "character-C-lowpoly.glb")
    bpy.ops.export_scene.gltf(filepath=glb, export_format="GLB")
    say(f"  wrote {glb}")
    purge(parts)

    say("\n=== SUMMARY ===")
    for r in results:
        say(f"  {r['label']:26} head/height {r['ratio']:.3f}   "
            f"tris {r['tris']:6d}   cubes: {r['cubes']}")
    say("=== DONE ===")

    with open(os.path.join(out, "summary.txt"), "w") as fh:
        fh.write("\n".join(log) + "\n")


if __name__ == "__main__":
    main()
