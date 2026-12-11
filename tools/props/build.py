#!/usr/bin/env python3
"""
build.py — the general headless-Blender model pipeline: SPEC IN, RIGGED glTF OUT.

`character-prototype.py` settled the character treatment (D76/D81: Kyle chose
C — stylised low-poly — on B's rig) and recorded the traps the hard way. This
script is the machinery that came out of it: **any** model — townsman, horse,
rider, prop with real geometry — is described by a JSON spec and built from
source, rendered, pose-tested, remeshed to blocks and exported as skinned
glTF. The spec is the source of truth; the script is deterministic, so the
same spec always produces the same bytes (D21 requirement 3) — as of D126,
which is when that claim became true: Blender 4.3.2's primitive operators
emit the same vertices but a different face ORDER per process, its glTF
exporter triangulates whatever order it is handed, and its BLOCKS remesh
ignores `voxel_size` and drops shells of joined meshes. `canonicalize_mesh`
and the pipeline's own voxel remesh are the fixes; before D126 the same spec
produced different GLB bytes run to run (measured: 12 index buffers differed
between two runs of the identical horse spec).

D21's four requirements, and where each is enforced:

  1. not a voxelised minifig   — the spec author's job; the RENDER is the
                                 judge (D81), and this script prints the
                                 path to one so a human or a vision pass
                                 looks at it, not at ratios.
  2. consumable by the voxel
     pipeline                  — every model is ALSO remeshed to blocks and
                                 exported as <name>-blocks.glb, the same way
                                 the prototype proved it.
  3. reproducible from source  — no hand-placed vertices; every number lives
                                 in the spec; the script holds no model data.
  4. glTF in, glTF out         — output is GLB with the armature, plus the
                                 blocks variant. The atlas stays the texture
                                 source of the game; these exports carry the
                                 game palette as materials.

The runbook § 4 traps are baked in, not re-learned:

  - cone radius1 is the BOTTOM, radius2 the TOP (thick at shoulder/hip).
  - abutting parts z-fight: joints get spheres, segments overlap.
  - matrix_world is stale until bpy.context.view_layer.update() — called
    before every measurement.
  - the glTF exporter needs numpy on PATH's python3 — probed by CI, not here.
  - ONE vertex group per bone, named FOR the bone; skin by WORLD position;
    BLEND the two nearest bones; a part may pin itself to one bone with
    `"bone": "<name>"` when the author knows better than proximity.
  - a rig that does not move the mesh FAILS the build (exit 1), it does not
    pass with a warning.
  - primitive face order is not stable across Blender processes (D126):
    every part is canonicalised (`canonicalize_mesh`) before it is touched,
    or the export is not reproducible.
  - the BLOCKS remesh modifier is not trustworthy on this toolchain (D126):
    `blocks_remesh` is the pipeline's own voxel fill, not the modifier.

SPEC FORMAT (JSON)
------------------
{
  "name": "horse",                    // output file stem
  "materials": {"coat": [r,g,b], ...},// game-palette colours, 0..1
  "bones": [                          // optional; omit for a static prop
    {"name": "spine", "head": [x,y,z], "tail": [x,y,z],
     "parent": "root"}                // parent optional; head==tail of
                                      // parent auto-connects
  ],
  "parts": [                          // the geometry, in build order
    {"name": "barrel", "prim": "cone",
     "r1": 0.30, "r2": 0.36, "depth": 1.2,   // r1 bottom, r2 top
     "loc": [0,0,1.0], "rot": [90,0,0],      // rot in degrees, XYZ euler
     "scale": [1,1,1], "segments": 12,
     "mat": "coat", "smooth": false,
     "bone": "spine"}                 // bone pin (optional)
    // prim: "cone" | "sphere" | "cube"
    // sphere: "scale": [sx,sy,sz], "segments", "rings"
    // cube:   "size": [sx,sy,sz]
  ],
  "pose_test": {                      // optional; required if bones exist
    "bones": [{"bone": "front_upper.L", "axis": [1,0,0], "degrees": -35}],
    "measure": "front_upper_leg_L"    // a PART name; its travel must exceed 2 cm
  },
  "voxel": 0.08,                      // blocks-remesh voxel size (default 0.06)
  "render": {"cam_loc": [...], "cam_target": [...], "lens": 50}
}

OUTPUT (into --out)
-------------------
  <name>.png              rest render, one warm sun, violet fill, canyon sky
  <name>-posed.png        the pose test, actually posed (only if pose_test)
  <name>-rigged.glb       skinned GLB with the armature (only if bones)
  <name>-blocks.glb       the same model remeshed to blocks — D21 req 2
  <name>-summary.txt      every number printed, for the record

Run it:
  blender --background --factory-startup --python tools/props/build.py -- \
      --spec tools/props/specs/horse.json --out /tmp/horse-out
"""

import json
import math
import os
import sys
from mathutils import Quaternion, Vector

import bpy

# ── the game's world, held constant so renders are comparable ─────────────
ZENITH = (0x6f / 255, 0xa8 / 255, 0xa7 / 255)
HORIZON = (0xfa / 255, 0xc2 / 255, 0x6b / 255)
DESERT_SAND = (0xd9 / 255, 0xb4 / 255, 0x8a / 255)
CANYON_RED = (0xb5 / 255, 0x50 / 255, 0x2b / 255)
BAND_LIGHT = (0xcf / 255, 0x8a / 255, 0x58 / 255)
BAND_DARK = (0x7d / 255, 0x3a / 255, 0x26 / 255)
CAP_ROCK = (0xe6 / 255, 0xc0 / 255, 0x8a / 255)


def argv_after_ddash():
    argv = sys.argv
    return argv[argv.index("--") + 1:] if "--" in argv else []


def arg(name, default=None, required=False):
    args = argv_after_ddash()
    if name in args:
        return args[args.index(name) + 1]
    if required:
        print(f"build.py: missing required argument {name}")
        sys.exit(2)
    return default


def wipe():
    bpy.ops.object.select_all(action="SELECT")
    bpy.ops.object.delete(use_global=False)
    for coll in (bpy.data.meshes, bpy.data.materials, bpy.data.armatures,
                 bpy.data.lights, bpy.data.cameras):
        for item in list(coll):
            coll.remove(item)


# ── primitives ─────────────────────────────────────────────────────────────
def material(name, rgb, rough=0.92):
    """A material with this exact name, or a hard failure.

    The proof world (build_world) makes `desert_sand`, `strata_*` and
    `cap_rock` before the spec's own materials are made. Blender's
    `materials.new` does not refuse a duplicate name — it appends `.001` —
    so a spec that asks for `cap_rock` (the herd ox's horns, D130) silently
    got `cap_rock.001` in the GLB. The client maps an unknown material name
    straight through and then skips it, so the horns would have exported and
    drawn nowhere at all: a model that looks right in the render and is
    missing a limb in game.

    So a name that already exists is reused when it is the same colour — the
    proof world's cap rock IS the atlas's cap_rock — and refused when it is
    not, because two materials cannot share a name and mean different things.
    """
    existing = bpy.data.materials.get(name)
    if existing is not None:
        bsdf = existing.node_tree.nodes.get("Principled BSDF")
        had = [c for c in bsdf.inputs["Base Color"].default_value[:3]]
        # Compared at one part in a thousand: the spec writes 0.902 where the
        # atlas writes 0xe6/255 = 0.901961, and those are the same colour.
        if any(abs(a - b) > 1e-3 for a, b in zip(had, rgb)):
            raise SystemExit(
                f"build.py: material '{name}' already exists as "
                f"{tuple(round(c, 4) for c in had)} but the spec asks for "
                f"{tuple(round(c, 4) for c in rgb)} — rename it in the spec, "
                f"or the export will carry a name the client cannot map")
        return existing
    mat = bpy.data.materials.new(name)
    mat.use_nodes = True
    bsdf = mat.node_tree.nodes.get("Principled BSDF")
    bsdf.inputs["Base Color"].default_value = (*rgb, 1.0)
    bsdf.inputs["Roughness"].default_value = rough
    if "Specular IOR Level" in bsdf.inputs:
        bsdf.inputs["Specular IOR Level"].default_value = 0.18
    return mat


def canonicalize_mesh(me):
    """Give one mesh a face order that does not depend on the process.

    Measured on this toolchain (Blender 4.3.2, D126): the primitive operators
    emit the same vertex positions every run, but their face/loop ORDER varies
    per process (three runs of one sphere: identical positions, three different
    face hashes and three different triangulations). The glTF exporter
    triangulates via `calc_loop_triangles`, so the exported index buffer — and
    the whole GLB — varied run to run, which is what broke D21 requirement 3's
    "the same spec always produces the same bytes". Sorting faces by a
    canonical key (the min rotation of the face's vertex ring) and carrying
    each face's UVs and smooth flag with it makes the topology, and the export,
    deterministic; vertices are untouched, so geometry and shading are exactly
    what the spec asked for.
    """
    faces = [tuple(p.vertices) for p in me.polygons]
    smooth = [p.use_smooth for p in me.polygons]

    def canon(f):
        n = len(f)
        return min(tuple(f[i:] + f[:i]) for i in range(n))

    order = sorted(range(len(faces)), key=lambda i: canon(faces[i]))
    uv_layer = me.uv_layers.active
    uv_name = uv_layer.name if uv_layer else None
    uvs = {}
    if uv_layer:
        for poly in me.polygons:
            for li in poly.loop_indices:
                uvs[li] = tuple(uv_layer.data[li].uv)
    verts = [tuple(v.co) for v in me.vertices]
    new_faces = [faces[i] for i in order]
    new_smooth = [smooth[i] for i in order]
    new_uvs = []
    if uv_layer:
        for i in order:
            for li in me.polygons[i].loop_indices:
                new_uvs.append(uvs[li])
    me.clear_geometry()
    me.from_pydata(verts, [], new_faces)
    for i, s in enumerate(new_smooth):
        me.polygons[i].use_smooth = s
    if uv_name and new_uvs:
        nl = me.uv_layers.new(name=uv_name)
        for i, uv in enumerate(new_uvs):
            nl.data[i].uv = uv
    me.update()


def full_face_uvs(me):
    """Give every face the whole 0..1 tile: one decal face wears one symbol.

    Blender's primitives ship a cross-layout UV map, so a cube's faces sample
    different sub-rectangles of the tile — fine for a flat-coloured part, wrong
    for a decal whose brand must read whole on its outward face (D143). The
    remap is geometric, not per-loop-index: each loop's UV comes from its
    position in its face's own edge frame — the canonicalised ring's first two
    edge directions — so the result does not depend on the process's loop
    order, and the same geometry always maps the same way.
    """
    layer = me.uv_layers.active
    if layer is None:
        layer = me.uv_layers.new(name="UVMap")
    for poly in me.polygons:
        verts = list(poly.vertices)
        centre = sum((me.vertices[v].co for v in verts), Vector()) / len(verts)
        e1 = (me.vertices[verts[1]].co - me.vertices[verts[0]].co).normalized()
        e2 = (me.vertices[verts[2]].co - me.vertices[verts[1]].co).normalized()
        for li in poly.loop_indices:
            d = me.vertices[me.loops[li].vertex_index].co - centre
            u = 0.5 * (1.0 + (1.0 if d.dot(e1) >= 0.0 else -1.0))
            v = 0.5 * (1.0 + (1.0 if d.dot(e2) >= 0.0 else -1.0))
            layer.data[li].uv = (u, v)
    me.update()


def _finish(obj, name, loc, rot, scale, mat, smooth):
    canonicalize_mesh(obj.data)
    obj.name = name
    obj.location = loc
    obj.rotation_euler = [math.radians(a) for a in rot]
    obj.scale = scale
    obj.data.materials.clear()
    obj.data.materials.append(mat)
    bpy.ops.object.select_all(action="DESELECT")
    obj.select_set(True)
    bpy.context.view_layer.objects.active = obj
    if smooth:
        bpy.ops.object.shade_smooth()
    else:
        bpy.ops.object.shade_flat()
    return obj


def make_part(p, mats):
    """One spec part → one Blender object. All numbers come from the spec."""
    name = p["name"]
    loc = p.get("loc", [0, 0, 0])
    rot = p.get("rot", [0, 0, 0])
    mat = mats[p["mat"]]
    smooth = p.get("smooth", False)  # faceted by default — the D76 read
    prim = p["prim"]
    full = p.get("uv") == "full"
    if prim == "cone":
        # radius1 is the BOTTOM, radius2 the TOP (trap: the sausage one).
        bpy.ops.mesh.primitive_cone_add(
            radius1=p["r1"], radius2=p["r2"], depth=p["depth"],
            vertices=int(p.get("segments", 12)), location=loc)
        obj = bpy.context.object
        out = _finish(obj, name, loc, rot, p.get("scale", [1, 1, 1]),
                      mat, smooth)
    elif prim == "sphere":
        bpy.ops.mesh.primitive_uv_sphere_add(
            radius=1.0, segments=int(p.get("segments", 12)),
            ring_count=int(p.get("rings", 7)), location=loc)
        obj = bpy.context.object
        out = _finish(obj, name, loc, rot, p["scale"], mat, smooth)
    elif prim == "cube":
        bpy.ops.mesh.primitive_cube_add(size=1.0, location=loc)
        obj = bpy.context.object
        out = _finish(obj, name, loc, rot, p.get("size", [1, 1, 1]),
                      mat, smooth)
    else:
        raise SystemExit(f"build.py: part '{name}' has unknown prim '{prim}' "
                         f"(cone | sphere | cube)")
    if full:
        full_face_uvs(out.data)
    return out


# ── the world ──────────────────────────────────────────────────────────────
def build_world():
    scene = bpy.context.scene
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

    bpy.ops.mesh.primitive_plane_add(size=400.0, location=(0, 0, 0))
    ground = bpy.context.object
    ground.name = "ground"
    ground.data.materials.append(material("desert_sand", DESERT_SAND))

    # the mesa on the horizon: strata and a pale cap (W2/W3's rulebook)
    bands = [(0.0, 2.6, CANYON_RED), (2.6, 3.9, BAND_LIGHT),
             (3.9, 5.2, BAND_DARK), (5.2, 6.5, CANYON_RED),
             (6.5, 7.8, BAND_LIGHT), (7.8, 9.1, BAND_DARK)]
    for i, (z0, z1, col) in enumerate(bands):
        bpy.ops.mesh.primitive_cube_add(size=1.0, location=(0.0, 140.0,
                                                            (z0 + z1) / 2))
        o = bpy.context.object
        o.name = f"strata_{i}"
        o.scale = (900.0, 70.0, z1 - z0)
        o.data.materials.append(material(f"strata_{i}", col))
    bpy.ops.mesh.primitive_cube_add(size=1.0, location=(0.0, 140.0, 9.9))
    o = bpy.context.object
    o.name = "cap_rock"
    o.scale = (900.0, 70.0, 1.6)
    o.data.materials.append(material("cap_rock", CAP_ROCK))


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

    sun("sun", 4.0, (1.0, 0.84, 0.62), (-0.84, -0.26, -0.22))
    sun("shadow_fill", 1.15, (0.56, 0.53, 0.86), (0.72, 0.30, -0.42),
        shadows=False)
    sun("ground_bounce", 0.42, (0.88, 0.68, 0.46), (0.0, 0.0, 1.0),
        shadows=False)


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
    scene.render.film_transparent = False
    scene.render.image_settings.file_format = "PNG"
    try:
        scene.eevee.taa_render_samples = 96
    except Exception:
        pass
    # Standard, not AgX: the game is a flat-ish palette renderer.
    try:
        scene.view_settings.view_transform = "Standard"
        scene.view_settings.look = "None"
    except Exception:
        pass


def add_camera(spec_render, name="cam"):
    cam_data = bpy.data.cameras.new(name)
    cam_data.lens = float(spec_render.get("lens", 50.0))
    cam = bpy.data.objects.new(name, cam_data)
    bpy.context.scene.collection.objects.link(cam)
    cam.location = spec_render.get("cam_loc", [2.0, -6.0, 1.3])
    target = Vector(spec_render.get("cam_target", [0.0, 0.0, 1.0]))
    cam.rotation_euler = (target - cam.location).to_track_quat(
        "-Z", "Y").to_euler()
    return cam


# ── rig ────────────────────────────────────────────────────────────────────
def closest_point_on_segment(p, a, b):
    ab = b - a
    denom = ab.dot(ab)
    if denom < 1e-9:
        return a
    t = max(0.0, min(1.0, (p - a).dot(ab) / denom))
    return a + ab * t


def build_armature(bones):
    """Bones from the spec, with parent/connect from the spec.

    Parenting matters for export: an unparented chain exports as N floating
    bones and glTF animators see no hierarchy. A bone whose head equals its
    parent's tail auto-connects; otherwise it just parents.
    """
    arm_data = bpy.data.armatures.new("rig")
    arm = bpy.data.objects.new("rig", arm_data)
    bpy.context.scene.collection.objects.link(arm)
    bpy.context.view_layer.objects.active = arm
    bpy.ops.object.mode_set(mode="EDIT")
    segs = []
    by_name = {}
    for b in bones:
        eb = arm_data.edit_bones.new(b["name"])
        eb.head = Vector(b["head"])
        eb.tail = Vector(b["tail"])
        eb.roll = 0.0
        by_name[b["name"]] = (eb, Vector(b["head"]), Vector(b["tail"]))
        segs.append((b["name"], Vector(b["head"]), Vector(b["tail"])))
    for b in bones:
        parent = b.get("parent")
        if parent:
            if parent not in by_name:
                raise SystemExit(f"build.py: bone '{b['name']}' has unknown "
                                 f"parent '{parent}'")
            peb, _, ptail = by_name[parent]
            eb = by_name[b["name"]][0]
            eb.parent = peb
            if (eb.head - ptail).length < 1e-6:
                eb.use_connect = True
    bpy.ops.object.mode_set(mode="OBJECT")
    return arm, segs


def skin(parts, arm, segs):
    """Weight every part to the rig — pinned where the spec says, nearest-2
    bones blended everywhere else (the prototype's recipe, trap for trap)."""
    for obj in parts:
        mw = obj.modifiers.new("Armature", "ARMATURE")
        mw.object = arm
        obj.parent = arm
        me = obj.data
        pin = obj.get("spec_bone")
        if pin:
            vg = obj.vertex_groups.new(name=pin)
            vg.add(list(range(len(me.vertices))), 1.0, "REPLACE")
            continue
        groups = {}
        for v in me.vertices:
            p = obj.matrix_world @ v.co  # WORLD position — trap: raw v.co
            ds = sorted(
                ((p - closest_point_on_segment(p, h, t)).length, name)
                for name, h, t in segs)
            (d1, n1), (d2, n2) = ds[0], ds[1]
            total = d1 + d2
            if total <= 0.0:
                continue
            for name, w in ((n1, d2 / total), (n2, d1 / total)):
                if w <= 0.0005:
                    continue
                if name not in groups:
                    groups[name] = obj.vertex_groups.new(name=name)
                groups[name].add([v.index], w, "REPLACE")


def measure(parts, label):
    bpy.context.view_layer.update()  # stale matrix_world — trap
    zs, tris = [], 0
    for o in parts:
        if o.type != "MESH":
            continue
        for v in o.data.vertices:
            zs.append((o.matrix_world @ v.co).z)
        o.data.calc_loop_triangles()
        tris += len(o.data.loop_triangles)
    height = max(zs) - min(zs) if zs else 0.0
    print(f"[{label}] height {height:.3f} m, {tris} tris, "
          f"{len(parts)} parts")
    return height, tris


def pose_test(parts, arm, spec_pose, out_path, log):
    """A rig that does not move the mesh is not a rig — it FAILS the build."""
    bpy.ops.object.select_all(action="DESELECT")
    bpy.context.view_layer.objects.active = arm
    arm.select_set(True)
    bpy.ops.object.mode_set(mode="POSE")

    def deformed(ob):
        dg = bpy.context.evaluated_depsgraph_get()
        ev = ob.evaluated_get(dg)
        me = ev.to_mesh()
        pts = [ev.matrix_world @ v.co for v in me.vertices]
        ev.to_mesh_clear()
        return pts

    part_by_name = {o.name: o for o in parts}
    measure_name = spec_pose["measure"]
    if measure_name not in part_by_name:
        raise SystemExit(f"build.py: pose_test.measure '{measure_name}' is "
                         f"not a part name — measure the part the pose moves")
    bpy.context.view_layer.update()
    rest = {o.name: deformed(o) for o in parts if o.type == "MESH"}

    def swing(bone_name, world_axis, degrees):
        bone = arm.data.bones[bone_name]
        local = bone.matrix_local.to_3x3().inverted() @ Vector(world_axis)
        pb = arm.pose.bones[bone_name]
        pb.rotation_mode = "QUATERNION"
        pb.rotation_quaternion = Quaternion(local.normalized(),
                                            math.radians(degrees))

    for b in spec_pose["bones"]:
        swing(b["bone"], b["axis"], b["degrees"])
    bpy.context.view_layer.update()
    posed = {o.name: deformed(o) for o in parts if o.type == "MESH"}

    travel = max(max((a - b).length for a, b in zip(rest[n], posed[n]))
                 for n in rest)
    travel_measured = max((a - b).length
                          for a, b in zip(rest[measure_name],
                                          posed[measure_name]))
    msg = (f"  [{label_of(arm)}] '{measure_name}' travels "
           f"{travel_measured:.3f} m, whole model {travel:.3f} m")
    print(msg)
    log.append(msg)
    ok = travel_measured >= 0.02 and travel >= 0.02
    if not ok:
        msg = (f"  THE RIG DID NOT MOVE THE MESH — this is not a rig; "
               f"build FAILS")
        print(msg)
        log.append(msg)
    else:
        msg = "  the rig moves the mesh"
        print(msg)
        log.append(msg)

    bpy.context.scene.render.filepath = out_path
    bpy.ops.render.render(write_still=True)
    print(f"  wrote {out_path}")

    for b in spec_pose["bones"]:
        arm.pose.bones[b["bone"]].rotation_quaternion = \
            Quaternion((1.0, 0.0, 0.0, 0.0))
    bpy.context.view_layer.update()
    bpy.ops.object.mode_set(mode="OBJECT")
    if not ok:
        raise SystemExit("build.py: rig failed the pose test")
    return travel


def label_of(arm):
    return arm.name


def select_only(objects):
    """glTF exports carry the whole scene by default — and the proof world
    (ground, strata, cap rock) is NOT part of the model. Select exactly the
    model and export with use_selection."""
    bpy.ops.object.select_all(action="DESELECT")
    for o in objects:
        if o is not None:
            o.select_set(True)
    if objects:
        bpy.context.view_layer.objects.active = objects[0]


def _world_triangles(obj):
    """One object's mesh as world-space triangles (numpy (m,3,3))."""
    import numpy as np

    verts = np.array([tuple(obj.matrix_world @ v.co) for v in obj.data.vertices])
    obj.data.calc_loop_triangles()
    return verts[np.array([t.vertices for t in obj.data.loop_triangles])]


def _inside_mask(tris, centers, direction):
    """Ray-parity fill: which voxel centres are inside a closed manifold.

    One ray per voxel centre in a fixed, deliberately non-axis direction; a
    centre inside an odd number of the part's triangles is inside the part.
    Vectorised over centres, looped over parts — the union of the parts is
    the OR of their insides, which is what makes overlapping shells count
    once instead of twice.
    """
    import numpy as np

    v0 = tris[:, 0, :]
    e1 = tris[:, 1, :] - v0
    e2 = tris[:, 2, :] - v0
    h = np.cross(direction, e2)
    a = np.einsum("ij,ij->i", e1, h)
    valid = np.abs(a) > 1e-12
    f = np.where(valid, 1.0 / np.where(valid, a, 1.0), 0.0)
    s = centers[:, None, :] - v0[None, :, :]
    u = np.einsum("kmi,mi->km", s, h) * f[None, :]
    q = np.cross(s, e1[None, :, :])
    v = np.einsum("kmi,i->km", q, direction) * f[None, :]
    t = np.einsum("kmi,mi->km", q, e2) * f[None, :]
    hit = (
        valid[None, :]
        & (u >= 0.0)
        & (u <= 1.0)
        & (v >= 0.0)
        & (u + v <= 1.0)
        & (t > 1e-6)
    )
    return (hit.sum(axis=1) % 2) == 1


def blocks_remesh(parts, arm, voxel, out_path, log):
    """D21 requirement 2, proven not asserted: the model is ALSO consumable
    by the voxel pipeline — remeshed to blocks, exported as its own GLB.

    The remesh is the pipeline's own, not Blender's modifier: measured on
    this toolchain (Blender 4.3.2, D126), the REMESH modifier's BLOCKS mode
    ignores `voxel_size` outright (a 1 m cube returns the same 1352 verts at
    0.05, 0.1 and 0.2, at any object scale) and a joined multi-shell mesh
    loses whole shells (the rider's joined remesh kept 36 of 958 verts; the
    horse's committed blocks variant was partial for the same reason). The
    VOXEL mode honours the size but returns a smooth surface, which is not
    what D21 asks for.

    So: ray-parity fill per part (every primitive is a closed manifold),
    union = OR of the insides, then one axis-aligned quad per exposed face.
    Deterministic, truly blocky, independent of the broken modifier, and the
    numbers in the log are the model's own surface measured at `voxel`.
    """
    import numpy as np

    mesh_parts = [o for o in parts if o.type == "MESH"]
    tris = [_world_triangles(o) for o in mesh_parts]
    all_v = np.concatenate([t.reshape(-1, 3) for t in tris])
    lo = all_v.min(axis=0) - voxel
    hi = all_v.max(axis=0) + voxel
    dims = np.maximum(np.ceil((hi - lo) / voxel).astype(int), 1)
    # A direction no facet of an axis-aligned or 30-degree-rotated primitive
    # is parallel to: parity stays well-defined on every face.
    direction = np.array([1.0, 0.3171, 0.5291])
    direction /= np.linalg.norm(direction)

    xs = lo[0] + (np.arange(dims[0]) + 0.5) * voxel
    ys = lo[1] + (np.arange(dims[1]) + 0.5) * voxel
    zs = lo[2] + (np.arange(dims[2]) + 0.5) * voxel
    gx, gy, gz = np.meshgrid(xs, ys, zs, indexing="ij")
    centers = np.stack([gx.ravel(), gy.ravel(), gz.ravel()], axis=1)

    filled = np.zeros(len(centers), dtype=bool)
    for t in tris:
        filled |= _inside_mask(t, centers, direction)
    filled = filled.reshape(dims)

    # One quad per exposed face: a filled cell face against an empty
    # neighbour (or the grid edge). Windings are CCW seen from outside.
    verts = []
    faces = []
    DIRS = [
        ((1, 0, 0), [(1, 0, 0), (1, 1, 0), (1, 1, 1), (1, 0, 1)]),
        ((-1, 0, 0), [(0, 0, 0), (0, 0, 1), (0, 1, 1), (0, 1, 0)]),
        ((0, 1, 0), [(0, 1, 0), (0, 1, 1), (1, 1, 1), (1, 1, 0)]),
        ((0, -1, 0), [(0, 0, 0), (1, 0, 0), (1, 0, 1), (0, 0, 1)]),
        ((0, 0, 1), [(0, 0, 1), (1, 0, 1), (1, 1, 1), (0, 1, 1)]),
        ((0, 0, -1), [(0, 0, 0), (0, 1, 0), (1, 1, 0), (1, 0, 0)]),
    ]
    n_faces = 0
    for (dx, dy, dz), corners in DIRS:
        # The neighbour in this face's own direction; the grid edge counts
        # as empty, so a model that reaches the margin keeps its face.
        neighbour = np.zeros_like(filled)
        if dx > 0:
            neighbour[:-1, :, :] = filled[1:, :, :]
        elif dx < 0:
            neighbour[1:, :, :] = filled[:-1, :, :]
        elif dy > 0:
            neighbour[:, :-1, :] = filled[:, 1:, :]
        elif dy < 0:
            neighbour[:, 1:, :] = filled[:, :-1, :]
        elif dz > 0:
            neighbour[:, :, :-1] = filled[:, :, 1:]
        else:
            neighbour[:, :, 1:] = filled[:, :, :-1]
        # a face is exposed where the cell is filled and the neighbour on
        # the face's own side is not
        exposed = filled & ~neighbour
        idx = np.argwhere(exposed)
        if len(idx) == 0:
            continue
        for i, j, k in idx:
            base = len(verts)
            quad = []
            for cx, cy, cz in corners:
                p = (lo[0] + (i + cx) * voxel,
                     lo[1] + (j + cy) * voxel,
                     lo[2] + (k + cz) * voxel)
                quad.append(p)
            verts.extend(quad)
            faces.append((base, base + 1, base + 2))
            faces.append((base, base + 2, base + 3))
        n_faces += len(idx)

    if arm:
        try:
            bpy.data.objects.remove(arm, do_unlink=True)
        except (ReferenceError, RuntimeError):
            pass

    mesh = bpy.data.meshes.new("model_blocks")
    mesh.from_pydata(verts, [], faces)
    mesh.validate()
    joined = bpy.data.objects.new("model", mesh)
    bpy.context.scene.collection.objects.link(joined)
    bpy.context.view_layer.objects.active = joined
    bpy.ops.object.select_all(action="DESELECT")
    joined.select_set(True)
    joined.data.calc_loop_triangles()
    msg = (f"  remeshed to blocks      {len(joined.data.vertices)} verts, "
           f"{len(joined.data.loop_triangles)} tris, voxel {voxel} m")
    print(msg)
    log.append(msg)
    select_only([joined])
    bpy.ops.export_scene.gltf(filepath=out_path, export_format="GLB",
                              use_selection=True)
    print(f"  wrote {out_path}")
    return len(joined.data.vertices)


# ── main ───────────────────────────────────────────────────────────────────
def main():
    spec_path = arg("--spec", required=True)
    out = arg("--out", default=os.path.join(os.getcwd(), "props-out"))
    os.makedirs(out, exist_ok=True)
    with open(spec_path) as fh:
        spec = json.load(fh)

    name = spec["name"]
    wipe()
    setup_render()
    build_world()
    add_lights()
    cam = add_camera(spec.get("render", {}))
    bpy.context.scene.camera = cam
    cam_alt = add_camera(spec["render_alt"], "cam_alt") \
        if "render_alt" in spec else None
    cam_face = add_camera(spec["render_face"], "cam_face") \
        if "render_face" in spec else None

    log = []

    def say(msg):
        print(msg)
        log.append(msg)

    mats = {k: material(k, tuple(v)) for k, v in spec["materials"].items()}
    parts = []
    for p in spec["parts"]:
        obj = make_part(p, mats)
        if "bone" in p:
            obj["spec_bone"] = p["bone"]
        parts.append(obj)

    bones = spec.get("bones")
    arm, segs = (None, [])
    if bones:
        unknown = {p["bone"] for p in spec["parts"] if "bone" in p} - \
                  {b["name"] for b in bones}
        if unknown:
            raise SystemExit(f"build.py: parts pin unknown bones "
                             f"{sorted(unknown)}")
        arm, segs = build_armature(bones)
        bpy.context.view_layer.update()  # skin reads matrix_world
        skin(parts, arm, segs)

    height, tris = measure(parts, name)
    say(f"[{name}] height {height:.3f} m, {tris} tris, {len(parts)} parts, "
        f"rigged: {bool(bones)}")

    bpy.context.scene.render.filepath = os.path.join(out, f"{name}.png")
    bpy.ops.render.render(write_still=True)
    say(f"  wrote {bpy.context.scene.render.filepath}")

    if cam_alt:
        # a second angle is not decoration: the front view hides the tail,
        # the side view hides the stance. A model is reviewed in both.
        bpy.context.scene.camera = cam_alt
        bpy.context.scene.render.filepath = os.path.join(out,
                                                         f"{name}-side.png")
        bpy.ops.render.render(write_still=True)
        say(f"  wrote {bpy.context.scene.render.filepath}")
        bpy.context.scene.camera = cam

    if cam_face:
        # the face close-up is not decoration either (D131): a cast figure's
        # face is the part a human looks at, and a full-body camera cannot
        # prove an eye is on the head. The face gets its own picture.
        bpy.context.scene.camera = cam_face
        bpy.context.scene.render.filepath = os.path.join(out,
                                                         f"{name}-face.png")
        bpy.ops.render.render(write_still=True)
        say(f"  wrote {bpy.context.scene.render.filepath}")
        bpy.context.scene.camera = cam

    if arm:
        if "pose_test" not in spec:
            raise SystemExit(f"build.py: model '{name}' has bones but no "
                             f"pose_test — a rig is proven by movement or "
                             f"it is not shipped")
        pose_test(parts, arm, spec["pose_test"],
                  os.path.join(out, f"{name}-posed.png"), log)
        glb = os.path.join(out, f"{name}-rigged.glb")
        select_only(parts + [arm])
        bpy.ops.export_scene.gltf(filepath=glb, export_format="GLB",
                                  use_selection=True)
        say(f"  wrote {glb} (skinned, with the armature)")

    blocks_remesh(parts, arm, float(spec.get("voxel", 0.06)),
                  os.path.join(out, f"{name}-blocks.glb"), log)

    with open(os.path.join(out, f"{name}-summary.txt"), "w") as fh:
        fh.write("\n".join(log) + "\n")
    print("BUILD OK")


if __name__ == "__main__":
    main()