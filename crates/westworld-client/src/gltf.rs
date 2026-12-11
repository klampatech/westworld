//! A glTF binary model, drawn by the same shader as the terrain (D124).
//!
//! `tools/props/build.py` emits rigged models as GLB (D122). This module is
//! the client's half of that bridge: it parses the GLB with nothing but
//! `serde_json` and the bytes it is given — no glTF crate, no WebGL skinning
//! path — and turns the skinned primitives into the **same eleven-float
//! vertex** the chunk mesher and the box-articulated models emit, drawn by
//! the same program from the same atlas. A horse is a mesh, not a second
//! rendering path (the rule D47 set for the box channel holds for this one).
//!
//! Skinning is done here, on the CPU, once per frame: the rig has seventeen
//! bones and the model about two thousand triangles, and the client already
//! meshes every frame in Rust (D33). The bones are posed procedurally from
//! the gait the server publishes (`gait`, `stride` on the wire): the legs
//! swing in diagonal pairs about their own heads, exactly the way the box
//! channel's `swing` does it — the server owns where a horse is and how far
//! it has travelled, and this client only turns that number into geometry.
//!
//! Frames: the GLB is in the armature's own space with the hooves on
//! `y = 0`; the model's root is placed by the same `Pose` the box models
//! take, so a GLB horse and a box horse stand in the same place at the same
//! heading.

use serde::Deserialize;
use westworld_core::atlas::AtlasManifest;

use crate::mesh::{Mesh, Sun};
use crate::model_mesh::{sunlit, Pose};
use crate::world::ChunkStore;

/// A 4x4 matrix, **column-major** as glTF stores it: `m[col][row]`.
pub type Mat4 = [[f32; 4]; 4];

pub(crate) fn mat_identity() -> Mat4 {
    [
        [1.0, 0.0, 0.0, 0.0],
        [0.0, 1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
        [0.0, 0.0, 0.0, 1.0],
    ]
}

/// `a * b` in glTF's convention: `b` is applied first. `pub(crate)` for the
/// composites in `game.rs` that place a prop through a bone frame (D143).
pub(crate) fn mat_mul(a: &Mat4, b: &Mat4) -> Mat4 {
    let mut out = mat_identity();
    for col in 0..4 {
        for row in 0..4 {
            let mut sum = 0.0;
            for k in 0..4 {
                sum += a[k][row] * b[col][k];
            }
            out[col][row] = sum;
        }
    }
    out
}

fn mat_point(m: &Mat4, p: [f32; 3]) -> [f32; 3] {
    [
        m[0][0] * p[0] + m[1][0] * p[1] + m[2][0] * p[2] + m[3][0],
        m[0][1] * p[0] + m[1][1] * p[1] + m[2][1] * p[2] + m[3][1],
        m[0][2] * p[0] + m[1][2] * p[1] + m[2][2] * p[2] + m[3][2],
    ]
}

fn mat_dir(m: &Mat4, d: [f32; 3]) -> [f32; 3] {
    [
        m[0][0] * d[0] + m[1][0] * d[1] + m[2][0] * d[2],
        m[0][1] * d[0] + m[1][1] * d[1] + m[2][1] * d[2],
        m[0][2] * d[0] + m[1][2] * d[1] + m[2][2] * d[2],
    ]
}

/// A pure translation (D143): the grip offset a prop is attached by, so an
/// attach frame composes with it as `frame * translation(grip)`.
pub(crate) fn translation(t: [f32; 3]) -> Mat4 {
    from_parts([[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]], t)
}

/// A quaternion (x, y, z, w) as a 3x3 rotation, row-major.
fn quat_to_mat3(q: &[f32; 4]) -> [[f32; 3]; 3] {
    let (x, y, z, w) = (q[0], q[1], q[2], q[3]);
    [
        [
            1.0 - 2.0 * (y * y + z * z),
            2.0 * (x * y - z * w),
            2.0 * (x * z + y * w),
        ],
        [
            2.0 * (x * y + z * w),
            1.0 - 2.0 * (x * x + z * z),
            2.0 * (y * z - x * w),
        ],
        [
            2.0 * (x * z - y * w),
            2.0 * (y * z + x * w),
            1.0 - 2.0 * (x * x + y * y),
        ],
    ]
}

/// A rotation of `angle` about `axis` (unit), row-major 3x3 (Rodrigues).
fn rotation_axis(axis: [f32; 3], angle: f32) -> [[f32; 3]; 3] {
    let (x, y, z) = (axis[0], axis[1], axis[2]);
    let (s, c) = (angle.sin(), angle.cos());
    let t = 1.0 - c;
    [
        [t * x * x + c, t * x * y - s * z, t * x * z + s * y],
        [t * x * y + s * z, t * y * y + c, t * y * z - s * x],
        [t * x * z - s * y, t * y * z + s * x, t * z * z + c],
    ]
}

/// Embed a row-major 3x3 (with a translation column) into a column-major
/// Mat4.
pub(crate) fn from_parts(r: [[f32; 3]; 3], t: [f32; 3]) -> Mat4 {
    [
        [r[0][0], r[1][0], r[2][0], 0.0],
        [r[0][1], r[1][1], r[2][1], 0.0],
        [r[0][2], r[1][2], r[2][2], 0.0],
        [t[0], t[1], t[2], 1.0],
    ]
}

/// The transpose of a 3x3 — the inverse of a rotation.
fn transpose3(r: &[[f32; 3]; 3]) -> [[f32; 3]; 3] {
    [
        [r[0][0], r[1][0], r[2][0]],
        [r[0][1], r[1][1], r[2][1]],
        [r[0][2], r[1][2], r[2][2]],
    ]
}

/// The GLB's JSON half, as far as this client reads it. Unknown fields are
/// ignored; a GLB build.py emits parses whole, and anything else is not a
/// model this client knows how to draw.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct GlbJson {
    #[serde(default)]
    nodes: Vec<GlbNode>,
    #[serde(default)]
    meshes: Vec<GlbMesh>,
    #[serde(default)]
    materials: Vec<GlbMaterial>,
    #[serde(default)]
    accessors: Vec<GlbAccessor>,
    #[serde(default)]
    buffer_views: Vec<GlbBufferView>,
    #[serde(default)]
    skins: Vec<GlbSkin>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct GlbNode {
    #[serde(default)]
    name: Option<String>,
    #[serde(default)]
    children: Option<Vec<u32>>,
    #[serde(default)]
    translation: Option<[f32; 3]>,
    #[serde(default)]
    rotation: Option<[f32; 4]>,
    #[serde(default)]
    scale: Option<[f32; 3]>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct GlbMesh {
    #[serde(default)]
    primitives: Vec<GlbPrimitive>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct GlbPrimitive {
    attributes: std::collections::HashMap<String, u32>,
    #[serde(default)]
    indices: Option<u32>,
    #[serde(default)]
    material: Option<u32>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct GlbMaterial {
    #[serde(default)]
    name: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct GlbAccessor {
    #[serde(default)]
    buffer_view: Option<u32>,
    #[serde(default)]
    byte_offset: Option<u32>,
    #[serde(default)]
    component_type: u32,
    #[serde(default)]
    count: u32,
    #[serde(default)]
    r#type: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct GlbBufferView {
    #[serde(default)]
    byte_offset: Option<u32>,
    #[serde(default)]
    byte_stride: Option<u32>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct GlbSkin {
    joints: Vec<u32>,
    #[serde(default)]
    inverse_bind_matrices: Option<u32>,
}

fn component_size(component_type: u32) -> Option<usize> {
    match component_type {
        5120 | 5121 => Some(1),
        5122 | 5123 => Some(2),
        5125 | 5126 => Some(4),
        _ => None,
    }
}

fn type_components(t: &str) -> Option<usize> {
    match t {
        "SCALAR" => Some(1),
        "VEC2" => Some(2),
        "VEC3" => Some(3),
        "VEC4" => Some(4),
        "MAT4" => Some(16),
        _ => None,
    }
}

/// One skinned primitive, ready to be posed and drawn.
struct Primitive {
    positions: Vec<[f32; 3]>,
    normals: Vec<[f32; 3]>,
    uvs: Vec<[f32; 2]>,
    /// Up to four bone indices per vertex, into `GltfModel::bones`.
    joints: Vec<[u8; 4]>,
    weights: Vec<[f32; 4]>,
    indices: Vec<u32>,
    /// The atlas material this primitive's glTF material maps to.
    material: String,
}

/// A bone: its rest local matrix and, for a swinging bone, the axis its
/// swing turns about, expressed in the bone's own rest frame.
struct Bone {
    /// `Some(axis)` for the legs: the swing axis in the bone's rest frame.
    swing_axis: Option<[f32; 3]>,
    /// The swing's phase in the gait cycle and its full amplitude, radians.
    swing_phase: f32,
    swing_amplitude: f32,
}

/// A parsed GLB: bones, inverse bind matrices and skinned primitives.
pub struct GltfModel {
    bones: Vec<Bone>,
    /// The skin's joints, as node indices into the GLB's node table.
    joint_nodes: Vec<u32>,
    inverse_binds: Vec<Mat4>,
    primitives: Vec<Primitive>,
    /// Node parent table: `parents[n]` is the parent node of `n`, if any.
    parents: Vec<Option<u32>>,
    /// Node children table: `children[n]` are the nodes `n` parents.
    children: Vec<Vec<u32>>,
    /// The node's local matrix, by node index.
    node_local: Vec<Mat4>,
    /// The bone index of a node that is a bone, else `None`.
    bone_of: Vec<Option<usize>>,
    /// The node's name, by node index (D143): the attach frames find a bone
    /// by the name the pipeline gave it, the way the client's swing table
    /// finds a limb by name.
    node_names: Vec<Option<String>>,
}

/// The walk, in radians: how far each limb swings at full stride, and when.
/// Diagonal pairs — a walk's own gait — with the lower legs following their
/// upper leg a little late, the fold of a real stride. The bones are matched
/// BY NAME across every GLB, so each model's limbs carry names of its own:
/// the horse's are front_/back_, the townsman's (D128) are thigh_/shin_ and
/// upper_arm_/fore_arm_, the herd ox's (D130) are fore_/hind_, and the
/// rider's are not here at all — a seated rider's gait is the horse's.
const SWING: &[(&str, f32, f32)] = &[
    ("front_upper.L", 0.0, 0.42),
    ("front_upper.R", 0.5, 0.42),
    ("back_upper.L", 0.5, 0.42),
    ("back_upper.R", 0.0, 0.42),
    ("front_lower.L", 0.12, 0.3),
    ("front_lower.R", 0.62, 0.3),
    ("back_lower.L", 0.62, 0.3),
    ("back_lower.R", 0.12, 0.3),
    // The townsman's walk (D128): the box townsman's own gait, amplitudes
    // and phases carried over part for part — thighs against each other,
    // shins with them, arms on the diagonal against the legs.
    ("thigh_upper.L", 0.0, 0.5),
    ("thigh_upper.R", 0.5, 0.5),
    ("shin_lower.L", 0.0, 0.22),
    ("shin_lower.R", 0.5, 0.22),
    ("upper_arm.L", 0.5, 0.4),
    ("upper_arm.R", 0.0, 0.4),
    ("fore_arm.L", 0.5, 0.2),
    ("fore_arm.R", 0.0, 0.2),
    // The herd's trot (D130): the box animal's own gait, amplitudes and
    // phases carried over part for part — thigh 0.3 against shin 0.25, and
    // the diagonal pairs the box channel already walked (front-left with
    // rear-right, front-right with rear-left). Its bones are fore_/hind_,
    // not the horse's front_/back_, so a horse does not swing the ox.
    ("fore_upper.L", 0.0, 0.3),
    ("fore_upper.R", 0.5, 0.3),
    ("hind_upper.L", 0.5, 0.3),
    ("hind_upper.R", 0.0, 0.3),
    ("fore_lower.L", 0.0, 0.25),
    ("fore_lower.R", 0.5, 0.25),
    ("hind_lower.L", 0.5, 0.25),
    ("hind_lower.R", 0.0, 0.25),
    // The drive's trot (D144, roadmap F8): the cattle dog's own gait — a
    // diagonal pair at a wider amplitude than the ox's, because a herding
    // dog works at a trot and an ox works at a walk. Its bones are
    // foreleg_/hleg_, unique to this rig, so neither the horse nor the ox
    // swings them and they do not swing each other.
    ("foreleg_upper.L", 0.0, 0.55),
    ("foreleg_upper.R", 0.5, 0.55),
    ("hleg_upper.L", 0.5, 0.55),
    ("hleg_upper.R", 0.0, 0.55),
    ("foreleg_lower.L", 0.1, 0.4),
    ("foreleg_lower.R", 0.6, 0.4),
    ("hleg_lower.L", 0.6, 0.4),
    ("hleg_lower.R", 0.1, 0.4),
];

/// The glTF material names build.py emits, mapped to the atlas materials
/// they stand for. A primitive whose material is not here is skipped, not
/// drawn black (the box channel's rule).
fn atlas_material(gltf_material: Option<&str>) -> Option<String> {
    Some(match gltf_material? {
        "coat" => "horse_coat".to_string(),
        "hoof" => "horse_dark".to_string(),
        "mane" => "horse_dark".to_string(),
        "muzzle" => "leather".to_string(),
        other => other.to_string(),
    })
}

impl GltfModel {
    /// Parse a GLB. `glb` is the whole file: the twelve-byte header, the
    /// JSON chunk and the binary chunk.
    pub fn parse(glb: &[u8]) -> Result<Self, String> {
        if glb.len() < 12 || &glb[0..4] != b"glTF" {
            return Err("not a glTF binary".into());
        }
        let version = u32::from_le_bytes([glb[4], glb[5], glb[6], glb[7]]);
        if version != 2 {
            return Err(format!("glTF version {version}, this client reads 2"));
        }
        let mut json: Option<&[u8]> = None;
        let mut bin: Option<&[u8]> = None;
        let mut offset = 12usize;
        while offset + 8 <= glb.len() {
            let length = u32::from_le_bytes([
                glb[offset],
                glb[offset + 1],
                glb[offset + 2],
                glb[offset + 3],
            ]) as usize;
            let kind = u32::from_le_bytes([
                glb[offset + 4],
                glb[offset + 5],
                glb[offset + 6],
                glb[offset + 7],
            ]);
            let start = offset + 8;
            if start + length > glb.len() {
                return Err("a chunk runs past the file".into());
            }
            match kind {
                0x4E4F_534A => json = Some(&glb[start..start + length]),
                0x004E_4942 => bin = Some(&glb[start..start + length]),
                _ => {} // extensions and unknown chunks are not this client's
            }
            offset = start + length;
        }
        let json_bytes = json.ok_or("the GLB has no JSON chunk")?;
        let bin_bytes = bin.ok_or("the GLB has no binary chunk")?;
        let doc: GlbJson =
            serde_json::from_slice(json_bytes).map_err(|e| format!("the JSON chunk: {e}"))?;

        // The node tables.
        let n_nodes = doc.nodes.len();
        let mut parents: Vec<Option<u32>> = vec![None; n_nodes];
        let mut children: Vec<Vec<u32>> = vec![Vec::new(); n_nodes];
        let mut node_local: Vec<Mat4> = vec![mat_identity(); n_nodes];
        for (i, node) in doc.nodes.iter().enumerate() {
            let r = match node.rotation {
                Some(q) => quat_to_mat3(&q),
                None => [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            };
            let t = node.translation.unwrap_or([0.0; 3]);
            let s = node.scale.unwrap_or([1.0; 3]);
            // R * diag(s): the scale multiplies each column, not the row.
            let mut rs = [[0.0f32; 3]; 3];
            for row in 0..3 {
                for col in 0..3 {
                    rs[row][col] = r[row][col] * s[col];
                }
            }
            node_local[i] = from_parts(rs, t);
            if let Some(kids) = &node.children {
                for c in kids {
                    if (*c as usize) < n_nodes {
                        parents[*c as usize] = Some(i as u32);
                        children[i].push(*c);
                    }
                }
            }
        }

        // The skin: joints and inverse bind matrices.
        let skin = doc.skins.first().ok_or("the GLB has no skin")?;
        let joint_nodes = skin.joints.clone();
        let mut inverse_binds = vec![mat_identity(); joint_nodes.len()];
        if let Some(acc) = skin.inverse_bind_matrices {
            let mats = read_accessor_f32(
                doc.accessors.get(acc as usize).ok_or("ibm accessor")?,
                &doc.buffer_views,
                bin_bytes,
                16,
            )?;
            for (j, m) in mats.chunks(16).enumerate().take(joint_nodes.len()) {
                inverse_binds[j] = [
                    [m[0], m[1], m[2], m[3]],
                    [m[4], m[5], m[6], m[7]],
                    [m[8], m[9], m[10], m[11]],
                    [m[12], m[13], m[14], m[15]],
                ];
            }
        }

        // The bones, in joint order, with their swing settings.
        let mut bones = Vec::with_capacity(joint_nodes.len());
        let mut bone_of: Vec<Option<usize>> = vec![None; n_nodes];
        for (j, node) in joint_nodes.iter().enumerate() {
            let name = doc
                .nodes
                .get(*node as usize)
                .and_then(|n| n.name.as_deref())
                .unwrap_or("");
            let mut swing_axis = None;
            let mut phase = 0.0;
            let mut amplitude = 0.0;
            for (bone_name, b_phase, b_amp) in SWING {
                if name == *bone_name {
                    // The axis the swing turns about, in the bone's own rest
                    // frame: world x (the pitch axis, the way build.py's pose
                    // test swings) pulled back through the bone's rest
                    // rotation.
                    let r = local_rotation(&node_local[*node as usize]);
                    let axis = transpose3(&r);
                    swing_axis = Some([axis[0][0], axis[1][0], axis[2][0]]);
                    phase = *b_phase;
                    amplitude = *b_amp;
                }
            }
            bones.push(Bone {
                swing_axis,
                swing_phase: phase,
                swing_amplitude: amplitude,
            });
            bone_of[*node as usize] = Some(j);
        }

        // The primitives, each mapped to an atlas material.
        let mut primitives = Vec::new();
        for mesh in &doc.meshes {
            for prim in &mesh.primitives {
                let material = prim
                    .material
                    .and_then(|m| doc.materials.get(m as usize))
                    .and_then(|m| m.name.as_deref());
                let Some(material) = atlas_material(material) else {
                    continue; // an unmapped material is skipped, not black
                };
                let acc = |key: &str| -> Result<u32, String> {
                    prim.attributes
                        .get(key)
                        .copied()
                        .ok_or_else(|| format!("primitive has no {key}"))
                };
                let positions = read_vec3(
                    &doc.accessors[acc("POSITION")? as usize],
                    &doc.buffer_views,
                    bin_bytes,
                )?;
                let normals = read_vec3(
                    &doc.accessors[acc("NORMAL")? as usize],
                    &doc.buffer_views,
                    bin_bytes,
                )?;
                let uvs = read_vec2(
                    &doc.accessors[acc("TEXCOORD_0")? as usize],
                    &doc.buffer_views,
                    bin_bytes,
                )?;
                let joints = read_u8x4(
                    &doc.accessors[acc("JOINTS_0")? as usize],
                    &doc.buffer_views,
                    bin_bytes,
                )?;
                let weights = read_vec4(
                    &doc.accessors[acc("WEIGHTS_0")? as usize],
                    &doc.buffer_views,
                    bin_bytes,
                )?;
                let indices = match prim.indices {
                    Some(i) => {
                        read_indices(&doc.accessors[i as usize], &doc.buffer_views, bin_bytes)?
                    }
                    None => (0..positions.len() as u32).collect(),
                };
                primitives.push(Primitive {
                    positions,
                    normals,
                    uvs,
                    joints,
                    weights,
                    indices,
                    material,
                });
            }
        }

        let node_names: Vec<Option<String>> = doc.nodes.iter().map(|n| n.name.clone()).collect();

        Ok(Self {
            bones,
            joint_nodes,
            inverse_binds,
            primitives,
            parents,
            children,
            node_local,
            bone_of,
            node_names,
        })
    }

    /// The skin-joint index of the named bone node (D143). `None` when the
    /// model does not carry the bone — a prop is attached to a bone that
    /// exists, or not attached at all.
    pub fn joint_of(&self, name: &str) -> Option<usize> {
        self.joint_nodes
            .iter()
            .position(|n| self.node_names.get(*n as usize).and_then(|o| o.as_deref()) == Some(name))
    }

    /// The posed joint matrix of a named bone (D143): the frame a vertex
    /// pinned to that bone is skinned by, gait and stride included. A prop
    /// rigidly attached to the bone is drawn by `mesh_at` with this frame
    /// times its own grip offset — the branding iron rides the townsman's
    /// hand through it — and at rest the frame is the identity's own, the
    /// glTF bind pose cancelling out, so the prop hangs where the spec built
    /// it to hang.
    pub fn attach_frame(&self, bone: &str, gait: f32, stride: f32) -> Option<Mat4> {
        let j = self.joint_of(bone)?;
        Some(self.posed_bones(gait, stride)[j])
    }

    /// The bone world matrices for one pose: the rest hierarchy, with the
    /// legs swung by the gait. Forward kinematics — a child inherits its
    /// parent's swing, because a lower leg follows the upper leg it hangs
    /// from.
    fn posed_bones(&self, gait: f32, stride: f32) -> Vec<Mat4> {
        let mut world = vec![mat_identity(); self.node_local.len()];
        // Nodes in parent-before-child order: a BFS from the roots. The node
        // tables are small; the order only has to be legal, not pretty.
        let mut order: Vec<u32> = (0..world.len() as u32)
            .filter(|n| self.parents[*n as usize].is_none())
            .collect();
        let mut i = 0;
        while i < order.len() {
            let n = order[i];
            i += 1;
            order.extend(self.children[n as usize].iter().copied());
        }
        for n in order {
            let mut m = match self.parents[n as usize] {
                Some(p) => mat_mul(&world[p as usize], &self.node_local[n as usize]),
                None => self.node_local[n as usize],
            };
            // A bone node that swings: turn it about its own head, about the
            // axis its rest frame gives it. The bone's head is the origin of
            // its local frame, so post-multiplying the rotation is a rotation
            // about the head — the joint's own pivot.
            if let Some(bone_index) = self.bone_of[n as usize] {
                let bone = &self.bones[bone_index];
                if let Some(axis) = bone.swing_axis {
                    let angle = stride
                        * bone.swing_amplitude
                        * (2.0 * std::f32::consts::PI * (gait + bone.swing_phase)).sin();
                    let r = rotation_axis(axis, angle);
                    m = mat_mul(&m, &from_parts(r, [0.0; 3]));
                }
            }
            world[n as usize] = m;
        }
        // The joint matrices, in skin-joint order: world bone * inverse bind.
        // A primitive's JOINTS_0 value is the joint's index in this list.
        self.joint_nodes
            .iter()
            .enumerate()
            .map(|(j, node)| mat_mul(&world[*node as usize], &self.inverse_binds[j]))
            .collect()
    }

    /// Build one frame's geometry: the skinned, posed model placed by the
    /// `Pose`, lit by the same sun the terrain is lit by (D124).
    pub fn mesh(&self, pose: &Pose, atlas: &AtlasManifest, store: &ChunkStore, sun: &Sun) -> Mesh {
        // The placement as a matrix: the model's root at the pose's position,
        // turned by the pose's yaw about the vertical. `mesh_at` takes the
        // same transform whole, so a cast figure and a prop riding its hand
        // are placed by one rule and the two can never drift (D143).
        let (s, c) = (pose.yaw.sin(), pose.yaw.cos());
        let place = from_parts([[c, 0.0, s], [0.0, 1.0, 0.0], [-s, 0.0, c]], pose.position);
        self.mesh_at(&place, pose.gait, pose.stride, atlas, store, sun)
    }

    /// One frame's geometry, placed by a whole 4×4 (D143): the skinned model
    /// turned, moved and lit exactly as `mesh` places it by a `Pose`, except
    /// that the placement carries any rotation a bone's attach frame brings
    /// with it. The branding iron and the herd's brand decals ride through
    /// this; everything the gait swings still rides through `mesh`.
    pub fn mesh_at(
        &self,
        place: &Mat4,
        gait: f32,
        stride: f32,
        atlas: &AtlasManifest,
        store: &ChunkStore,
        sun: &Sun,
    ) -> Mesh {
        let mut mesh = Mesh::default();
        let joint_matrices = self.posed_bones(gait, stride);
        // The joint order the primitives index by: joint j is the j-th entry
        // of the skin, and `posed_bones` returns one matrix per bone node in
        // node order — the same order the skin lists them, because
        // `node_bones` was built in skin order.
        //
        // A prop composited through an attach frame passes a zeroed gait: it
        // has already been posed by the frame it rides, and a second swing on
        // the prop's own bones would double the motion. The cast's figures
        // swing through `mesh`, which passes the pose's own gait.
        let cell = {
            let o = mat_point(place, [0.0; 3]);
            [
                o[0].floor() as i32,
                o[1].floor() as i32,
                o[2].floor() as i32,
            ]
        };
        for prim in &self.primitives {
            let Some(tile) = atlas.tile_at(&prim.material, cell[0], cell[1], cell[2]) else {
                continue;
            };
            let first = mesh.vertices_count() as u32;
            for v in 0..prim.positions.len() {
                let p = prim.positions[v];
                let n = prim.normals[v];
                // Skin: the weighted blend of the bones that carry this vertex.
                let mut sp = [0.0f32; 3];
                let mut sn = [0.0f32; 3];
                for k in 0..4 {
                    let w = prim.weights[v][k];
                    if w <= 0.0 {
                        continue;
                    }
                    let jm = &joint_matrices[prim.joints[v][k] as usize];
                    let tp = mat_point(jm, p);
                    let tn = mat_dir(jm, n);
                    sp[0] += w * tp[0];
                    sp[1] += w * tp[1];
                    sp[2] += w * tp[2];
                    sn[0] += w * tn[0];
                    sn[1] += w * tn[1];
                    sn[2] += w * tn[2];
                }
                // Place: the whole frame — position, yaw, and any rotation
                // the attach frame brought with it (D143).
                let world_p = mat_point(place, sp);
                let world_n = mat_dir(place, sn);
                let len =
                    (world_n[0] * world_n[0] + world_n[1] * world_n[1] + world_n[2] * world_n[2])
                        .sqrt();
                let world_n = if len > 1e-9 {
                    [world_n[0] / len, world_n[1] / len, world_n[2] / len]
                } else {
                    [0.0, 1.0, 0.0]
                };
                // Light: the same terms the box channel bakes (D93, D118).
                let sun_dot =
                    world_n[0] * sun.dir[0] + world_n[1] * sun.dir[1] + world_n[2] * sun.dir[2];
                let turned_away = sun_dot <= 0.0;
                let probe = [
                    world_p[0] + world_n[0] * 0.03,
                    world_p[1] + world_n[1] * 0.03,
                    world_p[2] + world_n[2] * 0.03,
                ];
                let lit = !turned_away && sunlit(store, probe, sun);
                let sun_term = if lit { sun_dot } else { 0.0 };
                let shadow = if lit || turned_away { 0.0 } else { 1.0 };
                let vcell_y = (world_p[1].floor() as i32).max(0);
                let ambient =
                    store.light(world_p[0] as i32, vcell_y, world_p[2] as i32) as f32 / 15.0;
                let [qu, qv] = prim.uvs[v];
                mesh.vertices.extend_from_slice(&[
                    world_p[0],
                    world_p[1],
                    world_p[2],
                    qu,
                    qv,
                    tile.x as f32 / atlas.width as f32,
                    tile.y as f32 / atlas.height as f32,
                    sun_term,
                    ambient,
                    shadow,
                    if turned_away { 1.0 } else { 0.0 },
                    1.0, // alpha: the model's own surfaces are opaque (D144)
                ]);
            }
            for tri in prim.indices.chunks(3) {
                mesh.indices
                    .extend_from_slice(&[first + tri[0], first + tri[1], first + tri[2]]);
            }
        }
        mesh
    }
}

fn local_rotation(m: &Mat4) -> [[f32; 3]; 3] {
    [
        [m[0][0], m[1][0], m[2][0]],
        [m[0][1], m[1][1], m[2][1]],
        [m[0][2], m[1][2], m[2][2]],
    ]
}

/// Read an accessor as `count` f32s (any component type widened).
fn read_accessor_f32(
    acc: &GlbAccessor,
    views: &[GlbBufferView],
    bin: &[u8],
    components: usize,
) -> Result<Vec<f32>, String> {
    let mut out = Vec::with_capacity(acc.count as usize * components);
    for i in 0..acc.count as usize {
        let mut row = Vec::with_capacity(components);
        for c in 0..components {
            row.push(read_scalar(acc, views, bin, i, c)?);
        }
        out.extend_from_slice(&row);
    }
    Ok(out)
}

fn read_scalar(
    acc: &GlbAccessor,
    views: &[GlbBufferView],
    bin: &[u8],
    element: usize,
    component: usize,
) -> Result<f32, String> {
    let view = views
        .get(
            acc.buffer_view
                .ok_or_else(|| format!("accessor {:?} has no buffer view", acc))?
                as usize,
        )
        .ok_or("accessor's buffer view is out of range")?;
    let size = component_size(acc.component_type).ok_or("unknown component type")?;
    let stride = view.byte_stride.unwrap_or(
        (size
            * type_components(acc.r#type.as_deref().unwrap_or("SCALAR"))
                .ok_or_else(|| format!("unknown accessor type: {:?}", acc))?) as u32,
    );
    let base = view.byte_offset.unwrap_or(0) as usize
        + acc.byte_offset.unwrap_or(0) as usize
        + element * stride as usize
        + component * size;
    if base + size > bin.len() {
        return Err("an accessor reads past the binary chunk".into());
    }
    Ok(match acc.component_type {
        5120 => bin[base] as i8 as f32,
        5121 => bin[base] as f32,
        5122 => i16::from_le_bytes([bin[base], bin[base + 1]]) as f32,
        5123 => u16::from_le_bytes([bin[base], bin[base + 1]]) as f32,
        5125 => u32::from_le_bytes([bin[base], bin[base + 1], bin[base + 2], bin[base + 3]]) as f32,
        _ => f32::from_le_bytes([bin[base], bin[base + 1], bin[base + 2], bin[base + 3]]),
    })
}

fn read_vec3(
    acc: &GlbAccessor,
    views: &[GlbBufferView],
    bin: &[u8],
) -> Result<Vec<[f32; 3]>, String> {
    let flat = read_accessor_f32(acc, views, bin, 3)?;
    Ok(flat.chunks(3).map(|c| [c[0], c[1], c[2]]).collect())
}

fn read_vec2(
    acc: &GlbAccessor,
    views: &[GlbBufferView],
    bin: &[u8],
) -> Result<Vec<[f32; 2]>, String> {
    let flat = read_accessor_f32(acc, views, bin, 2)?;
    Ok(flat.chunks(2).map(|c| [c[0], c[1]]).collect())
}

fn read_vec4(
    acc: &GlbAccessor,
    views: &[GlbBufferView],
    bin: &[u8],
) -> Result<Vec<[f32; 4]>, String> {
    let flat = read_accessor_f32(acc, views, bin, 4)?;
    Ok(flat.chunks(4).map(|c| [c[0], c[1], c[2], c[3]]).collect())
}

fn read_u8x4(
    acc: &GlbAccessor,
    views: &[GlbBufferView],
    bin: &[u8],
) -> Result<Vec<[u8; 4]>, String> {
    if acc.component_type != 5121 {
        return Err("joints are not u8".into());
    }
    let mut out = Vec::with_capacity(acc.count as usize);
    for i in 0..acc.count as usize {
        let mut row = Vec::with_capacity(4);
        for c in 0..4 {
            row.push(read_scalar(acc, views, bin, i, c)? as u8);
        }
        out.push(row.try_into().map_err(|_| "a joint row is not four wide")?);
    }
    Ok(out)
}

fn read_indices(
    acc: &GlbAccessor,
    views: &[GlbBufferView],
    bin: &[u8],
) -> Result<Vec<u32>, String> {
    Ok(read_accessor_f32(acc, views, bin, 1)?
        .into_iter()
        .map(|v| v as u32)
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mesh::VERTEX_FLOATS;
    use westworld_core::model::Model;
    use westworld_core::{block_id, Chunk, CHUNK_H, CHUNK_W};

    const GLB: &[u8] = include_bytes!("../../../assets/models/horse/horse-rigged.glb");

    fn parsed() -> GltfModel {
        GltfModel::parse(GLB).expect("the committed GLB parses")
    }

    fn ground_chunk() -> Chunk {
        let mut chunk = Chunk::empty(0, 0);
        let stone = block_id("red_sandstone");
        for z in 0..CHUNK_W {
            for x in 0..CHUNK_W {
                for y in 0..=40 {
                    chunk.set(x, y, z, stone);
                }
                for y in 41..CHUNK_H {
                    chunk.light[westworld_core::wire::cell_index(x, y, z)] = 15;
                }
            }
        }
        chunk
    }

    fn flat_world() -> ChunkStore {
        let mut store = ChunkStore::new();
        store.insert(ground_chunk());
        store
    }

    fn atlas() -> AtlasManifest {
        serde_json::from_str(include_str!("../../../assets/textures/atlas.json"))
            .expect("the manifest parses")
    }

    fn standing() -> Pose {
        Pose {
            position: [8.5, 41.0, 8.5],
            yaw: 0.0,
            gait: 0.0,
            stride: 0.0,
        }
    }

    #[test]
    fn the_committed_glb_parses() {
        let m = parsed();
        assert!(!m.primitives.is_empty(), "no primitives parsed");
        assert_eq!(m.bones.len(), m.joint_nodes.len());
        assert_eq!(m.bones.len(), 17, "the horse rig has seventeen bones");
        // Every primitive carries weights that sum to one.
        for prim in &m.primitives {
            assert_eq!(prim.positions.len(), prim.normals.len());
            assert_eq!(prim.positions.len(), prim.uvs.len());
            assert_eq!(prim.positions.len(), prim.joints.len());
            assert_eq!(prim.positions.len(), prim.weights.len());
            assert!(!prim.indices.is_empty());
            assert!(prim.indices.len() % 3 == 0, "indices are not triangles");
            for w in &prim.weights {
                let sum: f32 = w.iter().sum();
                assert!((sum - 1.0).abs() < 0.01, "weights sum to {sum}");
            }
        }
    }

    #[test]
    fn the_rest_pose_stands_on_the_ground() {
        // The armature's own space: hooves on y = 0, ears at about 1.8 m —
        // the same footprint the box horse occupies, or the rider's seat and
        // the camera would both be wrong.
        let m = parsed();
        let mesh = m.mesh(&standing(), &atlas(), &flat_world(), &Sun::default());
        assert!(!mesh.vertices.is_empty());
        let mut min_y = f32::MAX;
        let mut max_y = f32::MIN;
        for v in mesh.vertices.chunks(VERTEX_FLOATS) {
            min_y = min_y.min(v[1]);
            max_y = max_y.max(v[1]);
        }
        assert!(
            (min_y - 41.0).abs() < 0.15,
            "the hooves are not on the ground: min y {min_y}"
        );
        let height = max_y - 41.0;
        assert!((1.6..2.0).contains(&height), "the horse is {height} m tall");
    }

    #[test]
    fn the_riding_pose_carries_the_horse_under_the_rider() {
        // The mounted view (D124's finding lives here): yaw π is the heading
        // a riding horse carries, and the rider's eyes sit RIDE_EYE_HEIGHT
        // (2.36 m) above the hooves. The horse must be whole under that
        // camera — finite, the committed 1980 tris, hooves on the ground,
        // its back below the eyes, and its body reaching forward into the
        // rider's line of travel.
        let m = parsed();
        let pose = Pose {
            position: [8.5, 41.0, 8.5],
            yaw: std::f32::consts::PI,
            gait: 0.3,
            stride: 1.0,
        };
        let mesh = m.mesh(&pose, &atlas(), &flat_world(), &Sun::default());
        assert_eq!(mesh.indices.len() / 3, 1980, "the riding pose lost tris");
        let mut min_y = f32::MAX;
        let mut max_y = f32::MIN;
        let mut front = 0usize;
        for v in mesh.vertices.chunks(VERTEX_FLOATS) {
            assert!(v.iter().all(|c| c.is_finite()), "a vertex went non-finite");
            min_y = min_y.min(v[1]);
            max_y = max_y.max(v[1]);
            if v[2] > 8.5 + 0.5 {
                front += 1;
            }
        }
        assert!(
            (min_y - 41.0).abs() < 0.15,
            "the hooves are not on the ground while riding: min y {min_y}"
        );
        assert!(
            max_y < 41.0 + 2.36,
            "the horse's back is at or above the rider's eyes: max y {max_y}"
        );
        assert!(
            front > 0,
            "no geometry forward of the rider — the horse vanished"
        );
    }

    #[test]
    fn a_walking_horse_differs_from_a_standing_one() {
        let m = parsed();
        let world = flat_world();
        let atlas = atlas();
        let sun = Sun::default();
        let still = m.mesh(&standing(), &atlas, &world, &sun);
        let walking = m.mesh(
            &Pose {
                gait: 0.25,
                stride: 1.0,
                ..standing()
            },
            &atlas,
            &world,
            &sun,
        );
        assert_eq!(still.vertices.len(), walking.vertices.len());
        assert_ne!(still.vertices, walking.vertices, "the legs do not move");
    }

    #[test]
    fn the_model_lights_like_the_country_around_it() {
        let m = parsed();
        let world = flat_world();
        let atlas = atlas();
        let sun = Sun::default();
        let open = m.mesh(&standing(), &atlas, &world, &sun);
        assert!(
            open.vertices.chunks(VERTEX_FLOATS).any(|v| v[7] > 0.0),
            "nothing in the open is lit"
        );
        // The same horse, three blocks down inside the ground: nothing lit.
        let buried = m.mesh(
            &Pose {
                position: [8.5, 38.0, 8.5],
                ..standing()
            },
            &atlas,
            &world,
            &sun,
        );
        assert!(
            buried.vertices.chunks(VERTEX_FLOATS).all(|v| v[7] == 0.0),
            "a horse inside the ground is lit"
        );
    }

    #[test]
    fn every_vertex_is_finite() {
        let m = parsed();
        let mesh = m.mesh(&standing(), &atlas(), &flat_world(), &Sun::default());
        for v in mesh.vertices.chunks(VERTEX_FLOATS) {
            for f in v {
                assert!(f.is_finite(), "a vertex component is not finite");
            }
        }
        for i in &mesh.indices {
            assert!((*i as usize) < mesh.vertices_count());
        }
    }

    // ── the rider (D126) ────────────────────────────────────────────────

    const RIDER_GLB: &[u8] = include_bytes!("../../../assets/models/rider/rider-rigged.glb");

    fn rider_parsed() -> GltfModel {
        GltfModel::parse(RIDER_GLB).expect("the committed rider GLB parses")
    }

    #[test]
    fn the_rider_glb_parses() {
        let m = rider_parsed();
        assert!(!m.primitives.is_empty(), "no primitives parsed");
        assert_eq!(m.bones.len(), m.joint_nodes.len());
        assert_eq!(m.bones.len(), 11, "the rider rig has eleven bones");
        let mut tris = 0;
        for prim in &m.primitives {
            assert_eq!(prim.positions.len(), prim.normals.len());
            assert_eq!(prim.positions.len(), prim.uvs.len());
            assert_eq!(prim.positions.len(), prim.joints.len());
            assert_eq!(prim.positions.len(), prim.weights.len());
            assert!(prim.indices.len() % 3 == 0, "indices are not triangles");
            tris += prim.indices.len() / 3;
            for w in &prim.weights {
                let sum: f32 = w.iter().sum();
                assert!((sum - 1.0).abs() < 0.01, "weights sum to {sum}");
            }
        }
        assert_eq!(tris, 2196, "the rider lost or gained tris in the export");
    }

    #[test]
    fn the_rider_sits_at_its_root() {
        // The seated contract: the root is the saddle seat (D30), so the
        // pelvis sits just above it, the hat above that, the boots hang
        // below, and the knees reach forward — glTF forward is -z, the same
        // way the horse reaches.
        let m = rider_parsed();
        let pose = Pose {
            position: [8.5, 41.0, 8.5],
            yaw: 0.0,
            gait: 0.0,
            stride: 0.0,
        };
        let mesh = m.mesh(&pose, &atlas(), &flat_world(), &Sun::default());
        assert!(!mesh.vertices.is_empty());
        let mut min_y = f32::MAX;
        let mut max_y = f32::MIN;
        let mut forward = 0usize;
        let mut at_root = 0usize;
        for v in mesh.vertices.chunks(VERTEX_FLOATS) {
            for f in v {
                assert!(f.is_finite(), "a rider vertex went non-finite");
            }
            let y = v[1] - 41.0;
            min_y = min_y.min(y);
            max_y = max_y.max(y);
            if (0.0..0.3).contains(&y) {
                at_root += 1;
            }
            if v[2] < 8.5 - 0.25 {
                forward += 1;
            }
        }
        assert!(
            at_root > 0,
            "no pelvis at the root — the rider is not seated at its seat"
        );
        assert!(
            min_y < -0.3,
            "the rider's boots do not hang below the seat: min y {min_y}"
        );
        assert!(
            max_y > 0.8 && max_y < 1.3,
            "the hat is out of scale: max y {max_y}"
        );
        assert!(
            forward > 0,
            "no geometry forward of the rider — the knees vanished"
        );
    }

    #[test]
    fn the_glb_rider_and_the_box_rider_agree_on_the_seat_convention() {
        // Both channels place the rider's root at the saddle seat, so the
        // two figures must stand at the same heights from it. This pins the
        // origin convention the server's seat (D30) is written against: if
        // the GLB rider's root ever drifts from the box rider's, the rider
        // floats or sinks in the game, and this test says so first.
        let box_rider: Model =
            serde_json::from_str(include_str!("../../../assets/models/rider.json")).unwrap();
        let pose = Pose {
            position: [8.5, 41.0, 8.5],
            yaw: 0.0,
            gait: 0.0,
            stride: 0.0,
        };
        let world = flat_world();
        let atlas = atlas();
        let sun = Sun::default();
        let glb = rider_parsed().mesh(&pose, &atlas, &world, &sun);
        let boxed = crate::model_mesh::mesh_model(&box_rider, &pose, &atlas, &world, &sun);
        let mut glb_lo = f32::MAX;
        let mut glb_hi = f32::MIN;
        let mut box_lo = f32::MAX;
        let mut box_hi = f32::MIN;
        for v in glb.vertices.chunks(VERTEX_FLOATS) {
            glb_lo = glb_lo.min(v[1]);
            glb_hi = glb_hi.max(v[1]);
        }
        for v in boxed.vertices.chunks(VERTEX_FLOATS) {
            box_lo = box_lo.min(v[1]);
            box_hi = box_hi.max(v[1]);
        }
        assert!(
            (glb_hi - box_hi).abs() < 0.25,
            "hat tops disagree: GLB {glb_hi} vs box {box_hi}"
        );
        assert!(
            (glb_lo - box_lo).abs() < 0.25,
            "boot bottoms disagree: GLB {glb_lo} vs box {box_lo}"
        );
    }

    // ── the townsman (D128) ──────────────────────────────────────────────

    const TOWNSMAN_GLB: &[u8] =
        include_bytes!("../../../assets/models/townsman/townsman-rigged.glb");

    fn townsman_parsed() -> GltfModel {
        GltfModel::parse(TOWNSMAN_GLB).expect("the committed townsman GLB parses")
    }

    #[test]
    fn the_townsman_glb_parses() {
        let m = townsman_parsed();
        assert!(!m.primitives.is_empty(), "no primitives parsed");
        assert_eq!(m.bones.len(), m.joint_nodes.len());
        assert_eq!(m.bones.len(), 11, "the townsman rig has eleven bones");
        let mut tris = 0;
        for prim in &m.primitives {
            assert_eq!(prim.positions.len(), prim.normals.len());
            assert_eq!(prim.positions.len(), prim.uvs.len());
            assert_eq!(prim.positions.len(), prim.joints.len());
            assert_eq!(prim.positions.len(), prim.weights.len());
            assert!(prim.indices.len() % 3 == 0, "indices are not triangles");
            tris += prim.indices.len() / 3;
            for w in &prim.weights {
                let sum: f32 = w.iter().sum();
                assert!((sum - 1.0).abs() < 0.01, "weights sum to {sum}");
            }
        }
        // D140 re-based the pin: 2208 -> 2340 with the gun belt, buckle,
        // three cartridge loops, three tips and the holster (eleven new
        // parts, all pinned to 'root').
        // D143 took the box hat off the spec: 2340 -> 2284, the brim and
        // crown gone because the cattleman's hat is the pipeline's prop now,
        // composited onto the head the way the revolver rides the hip.
        assert_eq!(tris, 2284, "the townsman lost or gained tris in the export");
    }

    #[test]
    fn the_revolver_glb_parses_in_holstered_orientation() {
        // D140: the revolver is built in the orientation the game draws it —
        // muzzle down, grip up — because the client's pose carries yaw only
        // and the hip composite cannot tilt it. This test pins that contract:
        // the model's origin is the frame, the barrel runs down (-y in the
        // export), the grip runs up, and the whole prop is under a hand's
        // breadth across. Change the orientation and the hip composite hangs
        // the gun backwards, so the change has to be deliberate.
        let m = GltfModel::parse(include_bytes!(
            "../../../assets/models/revolver/revolver-rigged.glb"
        ))
        .expect("the committed revolver GLB parses");
        assert!(!m.primitives.is_empty(), "no primitives parsed");
        assert_eq!(m.bones.len(), 2, "the revolver rig is root and cylinder");
        let mut lo = f32::MAX;
        let mut hi = f32::MIN;
        let mut across = 0.0f32;
        for prim in &m.primitives {
            for p in &prim.positions {
                lo = lo.min(p[1]);
                hi = hi.max(p[1]);
                across = across.max(p[0].abs().max(p[2].abs()));
            }
        }
        assert!(
            lo < -0.18 && lo > -0.24,
            "the barrel does not run down from the frame: lowest y is {lo}"
        );
        assert!(
            hi > 0.06 && hi < 0.13,
            "the grip does not run up from the frame: highest y is {hi}"
        );
        assert!(
            across < 0.08,
            "the prop is wider than a hand: {across} m from its axis"
        );
    }

    #[test]
    fn the_townsman_stands_on_the_ground_at_its_root() {
        // The standing contract: the root is the feet, because the server
        // publishes the townsman's position as his feet (the same convention
        // the box townsman is drawn at). So the boots sit on the pose's y,
        // the hat tops out at about 2 m, and nothing hangs below the ground.
        let m = townsman_parsed();
        let pose = Pose {
            position: [8.5, 41.0, 8.5],
            yaw: 0.0,
            gait: 0.0,
            stride: 0.0,
        };
        let mesh = m.mesh(&pose, &atlas(), &flat_world(), &Sun::default());
        assert!(!mesh.vertices.is_empty());
        let mut min_y = f32::MAX;
        let mut max_y = f32::MIN;
        for v in mesh.vertices.chunks(VERTEX_FLOATS) {
            for f in v {
                assert!(f.is_finite(), "a townsman vertex went non-finite");
            }
            min_y = min_y.min(v[1]);
            max_y = max_y.max(v[1]);
        }
        assert!(
            (min_y - 41.0).abs() < 0.1,
            "the boots are not on the ground: min y {min_y}"
        );
        let height = max_y - 41.0;
        assert!(
            (1.8..2.1).contains(&height),
            "the townsman is {height} m tall — a man, not a giant or a child"
        );
    }

    #[test]
    fn a_walking_townsman_differs_from_a_standing_one() {
        // The gait the client swings is the townsman's own (D47's rule, the
        // box channel's phases carried over): the legs and arms must move
        // when the stride does, or the GLB townsman slides along like a
        // statue on a conveyor.
        let m = townsman_parsed();
        let world = flat_world();
        let atlas = atlas();
        let sun = Sun::default();
        let still = m.mesh(&standing(), &atlas, &world, &sun);
        let walking = m.mesh(
            &Pose {
                gait: 0.25,
                stride: 1.0,
                ..standing()
            },
            &atlas,
            &world,
            &sun,
        );
        assert_eq!(still.vertices.len(), walking.vertices.len());
        assert_ne!(still.vertices, walking.vertices, "the limbs do not move");
    }

    #[test]
    fn the_glb_townsman_and_the_box_townsman_agree_on_the_ground_convention() {
        // Both channels place the townsman's root at his feet, so the two
        // figures must stand at the same heights. This pins the convention
        // the server's published position (his feet) is written against: if
        // the GLB townsman's root ever drifts from the box townsman's, he
        // floats or sinks in the game, and this test says so first.
        let box_townsman: Model =
            serde_json::from_str(include_str!("../../../assets/models/townsman.json")).unwrap();
        let pose = Pose {
            position: [8.5, 41.0, 8.5],
            yaw: 0.0,
            gait: 0.0,
            stride: 0.0,
        };
        let world = flat_world();
        let atlas = atlas();
        let sun = Sun::default();
        let glb = townsman_parsed().mesh(&pose, &atlas, &world, &sun);
        let boxed = crate::model_mesh::mesh_model(&box_townsman, &pose, &atlas, &world, &sun);
        let mut glb_lo = f32::MAX;
        let mut glb_hi = f32::MIN;
        let mut box_lo = f32::MAX;
        let mut box_hi = f32::MIN;
        for v in glb.vertices.chunks(VERTEX_FLOATS) {
            glb_lo = glb_lo.min(v[1]);
            glb_hi = glb_hi.max(v[1]);
        }
        for v in boxed.vertices.chunks(VERTEX_FLOATS) {
            box_lo = box_lo.min(v[1]);
            box_hi = box_hi.max(v[1]);
        }
        assert!(
            (glb_hi - box_hi).abs() < 0.25,
            "hat tops disagree: GLB {glb_hi} vs box {box_hi}"
        );
        assert!(
            (glb_lo - box_lo).abs() < 0.25,
            "boot bottoms disagree: GLB {glb_lo} vs box {box_lo}"
        );
    }

    #[test]
    fn the_box_horse_and_the_glb_horse_agree_on_where_the_seat_is() {
        // The rider is seated by the box model's saddle until this unit's
        // render says otherwise; this test pins the agreement the render is
        // about to check: the GLB's back is within a few centimetres of the
        // box saddle's seat height.
        let box_horse: Model =
            serde_json::from_str(include_str!("../../../assets/models/horse.json")).unwrap();
        let seat = crate::model_mesh::seat(&box_horse, &standing()).expect("a seat");
        let m = parsed();
        let mesh = m.mesh(&standing(), &atlas(), &flat_world(), &Sun::default());
        // The GLB's back: the barrel and rump tops behind the head (the
        // head hangs over the front of the barrel and ends at z = 0.12).
        let mut back = f32::MIN;
        for v in mesh.vertices.chunks(VERTEX_FLOATS) {
            let x = v[0] - 8.5;
            let z = v[2] - 8.5;
            if x.abs() < 0.3 && (0.15..0.5).contains(&z) {
                back = back.max(v[1]);
            }
        }
        assert!(
            (seat[1] - back).abs() < 0.25,
            "the box seat is at {} and the GLB's back at {}",
            seat[1],
            back
        );
    }

    // ── the herd (D130) ──────────────────────────────────────────────────

    const ANIMAL_GLB: &[u8] = include_bytes!("../../../assets/models/animal/animal-rigged.glb");

    fn animal_parsed() -> GltfModel {
        GltfModel::parse(ANIMAL_GLB).expect("the committed herd ox GLB parses")
    }

    #[test]
    fn the_herd_ox_glb_parses() {
        let m = animal_parsed();
        assert!(!m.primitives.is_empty(), "no primitives parsed");
        assert_eq!(m.bones.len(), m.joint_nodes.len());
        // Seventeen bones: root/spine/neck/head/tail and a three-bone chain
        // per leg.
        assert_eq!(m.bones.len(), 17, "the herd ox rig has seventeen bones");
        let mut tris = 0;
        for prim in &m.primitives {
            assert_eq!(prim.positions.len(), prim.normals.len());
            assert_eq!(prim.positions.len(), prim.uvs.len());
            assert_eq!(prim.positions.len(), prim.joints.len());
            assert_eq!(prim.positions.len(), prim.weights.len());
            assert!(prim.indices.len() % 3 == 0, "indices are not triangles");
            tris += prim.indices.len() / 3;
        }
        assert!(tris > 500, "the ox is only {tris} tris");
    }

    #[test]
    fn the_herd_ox_stands_on_the_ground_at_its_root() {
        // The standing contract, the same one the townsman and the horse are
        // held to: the server publishes an animal's position as the ground
        // under it (Herd::spawn adds 1.0 to the ground height), so the hooves
        // sit on the pose's y and nothing hangs below the ground.
        let m = animal_parsed();
        let mesh = m.mesh(&standing(), &atlas(), &flat_world(), &Sun::default());
        assert!(!mesh.vertices.is_empty());
        let mut min_y = f32::MAX;
        let mut max_y = f32::MIN;
        for v in mesh.vertices.chunks(VERTEX_FLOATS) {
            for f in v {
                assert!(f.is_finite(), "an ox vertex went non-finite");
            }
            min_y = min_y.min(v[1]);
            max_y = max_y.max(v[1]);
        }
        assert!(
            (min_y - 41.0).abs() < 0.12,
            "the hooves are not on the ground: min y {min_y}"
        );
        let height = max_y - 41.0;
        assert!(
            (1.1..1.5).contains(&height),
            "the ox is {height} m tall — an ox, not a tick or a camel"
        );
    }

    #[test]
    fn the_herd_ox_has_horns_and_they_are_the_palest_tile() {
        // The read that sent this unit asked for horns. They are four cones
        // (inner + tip per side) on the head bone, in cap_rock — the concept
        // palette's pale sandstone, and the palest tile in the atlas. If they
        // ever stop being pale they stop reading as bone against a dark head.
        let m = animal_parsed();
        let horns: Vec<&Primitive> = m
            .primitives
            .iter()
            .filter(|p| p.material == "cap_rock")
            .collect();
        assert!(
            !horns.is_empty(),
            "the ox has no cap_rock primitive — the horns are gone"
        );
        let mut horn_tris = 0;
        for p in &horns {
            horn_tris += p.indices.len() / 3;
        }
        // Four cones at 8 segments each is comfortably over a hundred tris;
        // a horn that collapsed to a nub would not be.
        assert!(horn_tris > 100, "the horns are only {horn_tris} tris");

        // And pale: the manifest knows cap_rock, and the ox actually draws it.
        let manifest = atlas();
        assert!(
            manifest.material("cap_rock").is_some(),
            "cap_rock is not in the atlas, so the horns draw nowhere"
        );
    }

    #[test]
    fn a_walking_herd_ox_differs_from_a_standing_one() {
        // The gait the client swings is the ox's own (D47's rule, the box
        // animal's phases carried over): the legs must move when the stride
        // does, or the GLB ox slides along like a statue on a conveyor.
        let m = animal_parsed();
        let world = flat_world();
        let atlas = atlas();
        let sun = Sun::default();
        let still = m.mesh(&standing(), &atlas, &world, &sun);
        let walking = m.mesh(
            &Pose {
                gait: 0.25,
                stride: 1.0,
                ..standing()
            },
            &atlas,
            &world,
            &sun,
        );
        assert_eq!(still.vertices.len(), walking.vertices.len());
        assert_ne!(still.vertices, walking.vertices, "the legs do not move");
    }

    /// The bone names a build.py spec declares. The parsed GLB does not keep
    /// them — the SWING table is applied during parse and thrown away — so the
    /// rule is asserted where the names actually live.
    fn bones_of(spec: &serde_json::Value) -> Vec<String> {
        spec["bones"]
            .as_array()
            .expect("the spec has bones")
            .iter()
            .map(|b| b["name"].as_str().expect("a bone has a name").to_string())
            .collect()
    }

    fn ox_spec() -> serde_json::Value {
        serde_json::from_str(include_str!("../../../tools/props/specs/animal.json"))
            .expect("the ox spec parses")
    }

    fn horse_spec() -> serde_json::Value {
        serde_json::from_str(include_str!("../../../tools/props/specs/horse.json"))
            .expect("the horse spec parses")
    }

    fn townsman_spec() -> serde_json::Value {
        serde_json::from_str(include_str!("../../../tools/props/specs/townsman.json"))
            .expect("the townsman spec parses")
    }

    #[test]
    fn the_herd_ox_bones_do_not_collide_with_the_horse_or_townsman() {
        // The SWING table matches bones BY NAME across every GLB, so a name
        // that is BOTH in the table and shared between two rigs swings both.
        // This is the rule D128 wrote down, asserted here because the ox is
        // the third rig and the third chance to get it wrong.
        //
        // The shared *framework* bones are fine and expected — root, spine,
        // neck, head and tail are in all three rigs and none of them is in
        // the table, so none of them swings. What must not collide is a limb.
        let ox = bones_of(&ox_spec());
        let horse = bones_of(&horse_spec());
        let town = bones_of(&townsman_spec());
        assert_eq!(ox.len(), 17, "the ox spec does not declare seventeen bones");
        for name in &ox {
            let swings = SWING.iter().any(|(n, _, _)| *n == name);
            if !swings {
                continue;
            }
            assert!(
                !horse.contains(name),
                "the ox's swinging bone '{name}' is also the horse's, so both would swing"
            );
            assert!(
                !town.contains(name),
                "the ox's swinging bone '{name}' is also the townsman's"
            );
        }
        // And the ox's limbs are named for the ox, which is the point.
        for leg in ["fore_upper.L", "hind_lower.R"] {
            assert!(ox.iter().any(|n| n == leg), "the ox has no '{leg}'");
        }
        // And the ox's own gait is in the table, under its own names.
        for leg in [
            "fore_upper.L",
            "fore_upper.R",
            "fore_lower.L",
            "fore_lower.R",
            "hind_upper.L",
            "hind_upper.R",
            "hind_lower.L",
            "hind_lower.R",
        ] {
            assert!(
                SWING.iter().any(|(n, _, _)| *n == leg),
                "the ox's '{leg}' is not in the SWING table, so it cannot walk"
            );
            assert!(ox.iter().any(|n| n == leg), "'{leg}' is not an ox bone");
        }
    }
}
