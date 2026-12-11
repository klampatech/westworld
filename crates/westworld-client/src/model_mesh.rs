//! An articulated model turned into a frame's geometry (D47).
//!
//! The pipeline's second channel is boxes at a finer scale than a block
//! (D36); this is that channel with two more things a town prop does not
//! need: a **taper**, so a leg narrows to a hoof and a neck narrows to a
//! poll, and a **pivot**, so a leg can swing and a neck can bob.
//!
//! The geometry is the same eleven-float vertex the chunk mesher emits,
//! drawn by the same shader from the same atlas: a horse is a handful of
//! quads with a tile, not a second rendering path.

use westworld_core::atlas::AtlasManifest;
use westworld_core::model::{rotation_yaw, Frame, Model};
use westworld_core::CHUNK_H;

use crate::mesh::{Mesh, Sun};
use crate::world::ChunkStore;

/// Where a model is and what it is doing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose {
    /// The model's root: the feet for a horse, the seat for a rider.
    pub position: [f32; 3],
    /// The heading. `0` faces `-z`, increasing turns left.
    pub yaw: f32,
    /// Where in the gait cycle the model is. Any real number; it wraps.
    pub gait: f32,
    /// How much of the swing is being used: `0` stands still, `1` is a full
    /// stride.
    pub stride: f32,
}

/// One face of a box: four corners, by index. The corners are numbered by
/// sign bits — bit 0 is x, bit 1 is y, bit 2 is z — so corner 0 is
/// `(-,-,-)` and corner 7 is `(+,+,+)`.
const FACES: [[usize; 4]; 6] = [
    [1, 3, 7, 5], // +x
    [0, 4, 6, 2], // -x
    [2, 6, 7, 3], // +y
    [0, 1, 5, 4], // -y
    [4, 5, 7, 6], // +z
    [0, 2, 3, 1], // -z
];

/// The outward direction of each face, so the winding can be checked rather
/// than trusted.
const FACE_NORMALS: [[f32; 3]; 6] = [
    [1.0, 0.0, 0.0],
    [-1.0, 0.0, 0.0],
    [0.0, 1.0, 0.0],
    [0.0, -1.0, 0.0],
    [0.0, 0.0, 1.0],
    [0.0, 0.0, -1.0],
];

fn sub(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// Does the sun reach this point? The same voxel traversal the chunk mesher
/// uses (D26), against the world the client was sent: a horse standing in a
/// porch's shadow is in shadow, and one standing in the street is not.
pub fn sunlit(store: &ChunkStore, origin: [f32; 3], sun: &Sun) -> bool {
    let d = sun.dir;
    let mut cell = [
        origin[0].floor() as i32,
        origin[1].floor() as i32,
        origin[2].floor() as i32,
    ];
    let step = [
        if d[0] > 0.0 { 1 } else { -1 },
        if d[1] > 0.0 { 1 } else { -1 },
        if d[2] > 0.0 { 1 } else { -1 },
    ];
    let t_delta = [
        if d[0].abs() < 1e-6 {
            f32::INFINITY
        } else {
            1.0 / d[0].abs()
        },
        if d[1].abs() < 1e-6 {
            f32::INFINITY
        } else {
            1.0 / d[1].abs()
        },
        if d[2].abs() < 1e-6 {
            f32::INFINITY
        } else {
            1.0 / d[2].abs()
        },
    ];
    let mut t_max = [f32::INFINITY; 3];
    for axis in 0..3 {
        if d[axis].abs() >= 1e-6 {
            let next = if step[axis] > 0 {
                (cell[axis] + 1) as f32
            } else {
                cell[axis] as f32
            };
            t_max[axis] = (next - origin[axis]) / d[axis];
        }
    }
    let mut travelled = 0.0;
    while travelled <= sun.reach {
        if cell[1] >= CHUNK_H as i32 {
            return true;
        }
        if cell[1] >= 0 && store.opaque(cell[0], cell[1], cell[2]) {
            return false;
        }
        let axis = if t_max[0] <= t_max[1] && t_max[0] <= t_max[2] {
            0
        } else if t_max[1] <= t_max[2] {
            1
        } else {
            2
        };
        travelled = t_max[axis];
        t_max[axis] += t_delta[axis];
        cell[axis] += step[axis];
    }
    true
}

/// Where the rider sits: the top of the part called `saddle`, in the world.
/// `None` for a model with no saddle — which is every model that is not a
/// horse.
pub fn seat(model: &Model, pose: &Pose) -> Option<[f32; 3]> {
    let index = model.parts.iter().position(|p| p.name == "saddle")?;
    let root = Frame {
        origin: pose.position,
        rotation: rotation_yaw(pose.yaw),
    };
    let frames = model.frames(pose.gait, pose.stride);
    let saddle = &model.parts[index];
    Some(frames[index].inside(&root).apply([
        saddle.offset[0],
        saddle.offset[1] + saddle.size[1] * 0.5,
        saddle.offset[2],
    ]))
}

/// Build one frame's geometry for a posed model.
pub fn mesh_model(
    model: &Model,
    pose: &Pose,
    atlas: &AtlasManifest,
    store: &ChunkStore,
    sun: &Sun,
) -> Mesh {
    let mut mesh = Mesh::default();
    let root = Frame {
        origin: pose.position,
        rotation: rotation_yaw(pose.yaw),
    };
    let frames = model.frames(pose.gait, pose.stride);
    let cell = [
        pose.position[0].floor() as i32,
        pose.position[1].floor() as i32,
        pose.position[2].floor() as i32,
    ];
    // The light is read one cell **above** the feet. A body that has settled
    // on the ground has its feet a hair below the top of the block it stands
    // on — `63.9999` rather than `64.0` — and the cell it is standing in is
    // the solid block, whose light is nothing. Reading the feet's own cell
    // paints a horse standing in the open street as if it were buried.
    let body_cell = (pose.position[1] + 1.0).floor() as i32;
    let ambient = store.light(cell[0], body_cell.max(0), cell[2]) as f32 / 15.0;

    for (i, (part, frame)) in model.parts.iter().zip(&frames).enumerate() {
        let world = frame.inside(&root);
        let corners = part.corners();
        let placed: Vec<[f32; 3]> = corners.iter().map(|c| world.apply(*c)).collect();
        // The variant is chosen from the part's own index, so a horse's coat
        // does not shimmer as it walks and its two ears do not match.
        let Some(tile) = atlas.tile_at(&part.material, cell[0], cell[1] + i as i32, cell[2]) else {
            continue;
        };
        for (face, quad) in FACES.iter().enumerate() {
            let normal = world.direction(FACE_NORMALS[face]);
            let face_sun = dot(normal, sun.dir).max(0.0);
            let centre = [
                (placed[quad[0]][0] + placed[quad[2]][0]) * 0.5,
                (placed[quad[0]][1] + placed[quad[2]][1]) * 0.5,
                (placed[quad[0]][2] + placed[quad[2]][2]) * 0.5,
            ];
            // Nudged off the surface, so the shadow test does not start
            // inside the box it is testing.
            let probe = [
                centre[0] + normal[0] * 0.03,
                centre[1] + normal[1] * 0.03,
                centre[2] + normal[2] * 0.03,
            ];
            let lit = face_sun > 0.0 && sunlit(store, probe, sun);
            let sun_term = if lit { face_sun } else { 0.0 };
            // D93: the split, as the chunk mesher bakes it — a face turned
            // away from the sun is a shaded face (the warm dark), not a cast
            // shadow (the plum).
            let turned_away = face_sun <= 0.0;
            let shadow = if lit || turned_away { 0.0 } else { 1.0 };

            // Wind the quad counter-clockwise seen from outside. A tapered,
            // turned box's faces are not axis-aligned, so the winding is
            // *checked* against the outward normal rather than assumed.
            let mut order = *quad;
            let wound = cross(
                sub(placed[order[1]], placed[order[0]]),
                sub(placed[order[2]], placed[order[0]]),
            );
            if dot(wound, normal) < 0.0 {
                order.swap(1, 3);
            }

            // Texture coordinates: the face's own two axes, in blocks, so a
            // long face repeats the tile once a block (D36).
            let axis_u = match face {
                0 | 1 => 2,
                _ => 0,
            };
            let axis_v = match face {
                0 | 1 => 1,
                2 | 3 => 2,
                _ => 1,
            };
            let (w, h) = (part.size[axis_u], part.size[axis_v]);
            let first = mesh.vertices_count() as u32;
            for (k, corner) in order.iter().enumerate() {
                let (qu, qv) = match k {
                    0 => (0.0, 0.0),
                    1 => (w, 0.0),
                    2 => (w, h),
                    _ => (0.0, h),
                };
                let p = placed[*corner];
                mesh.vertices.extend_from_slice(&[
                    p[0],
                    p[1],
                    p[2],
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
            mesh.indices.extend_from_slice(&[
                first,
                first + 1,
                first + 2,
                first,
                first + 2,
                first + 3,
            ]);
        }
    }
    mesh
}

#[cfg(test)]
mod tests {
    use super::*;
    use westworld_core::model::Part;
    use westworld_core::{block_id, Chunk, CHUNK_W};

    fn manifest() -> AtlasManifest {
        serde_json::from_str(include_str!("../../../assets/textures/atlas.json"))
            .expect("the manifest parses")
    }

    fn part(name: &str, parent: Option<usize>) -> Part {
        Part {
            name: name.to_string(),
            parent,
            material: "horse_coat".to_string(),
            pivot: [0.0; 3],
            offset: [0.0; 3],
            size: [1.0, 1.0, 1.0],
            taper_axis: 1,
            taper: 1.0,
            pitch: 0.0,
            swing_axis: [1.0, 0.0, 0.0],
            swing: 0.0,
            phase: 0.0,
        }
    }

    fn ground_chunk(wall: bool) -> Chunk {
        let mut chunk = Chunk::empty(0, 0);
        let stone = block_id("red_sandstone");
        for z in 0..CHUNK_W {
            for x in 0..CHUNK_W {
                for y in 0..=40 {
                    chunk.set(x, y, z, stone);
                }
                for y in 41..westworld_core::CHUNK_H {
                    chunk.light[westworld_core::wire::cell_index(x, y, z)] = 15;
                }
            }
        }
        if wall {
            for z in 0..CHUNK_W {
                for y in 41..=46 {
                    chunk.set(6, y, z, stone);
                }
            }
        }
        chunk
    }

    fn flat_world() -> ChunkStore {
        let mut store = ChunkStore::new();
        store.insert(ground_chunk(false));
        store
    }

    fn still() -> Pose {
        Pose {
            position: [8.5, 41.0, 8.5],
            yaw: 0.0,
            gait: 0.0,
            stride: 0.0,
        }
    }

    #[test]
    fn a_part_becomes_six_quads() {
        let model = Model {
            name: "test".into(),
            parts: vec![part("body", None)],
        };
        let mesh = mesh_model(
            &model,
            &still(),
            &manifest(),
            &flat_world(),
            &Sun::default(),
        );
        assert_eq!(mesh.quads(), 6);
        assert_eq!(mesh.vertices_count(), 24);
    }

    #[test]
    fn every_face_is_wound_outward() {
        // A face wound the wrong way is culled and the box is invisible from
        // that side, which is the failure this test exists to catch.
        let mut p = part("body", None);
        p.size = [0.6, 1.4, 2.0];
        p.taper = 0.5;
        p.taper_axis = 1;
        p.pitch = 0.4;
        let model = Model {
            name: "test".into(),
            parts: vec![p],
        };
        let mesh = mesh_model(
            &model,
            &still(),
            &manifest(),
            &flat_world(),
            &Sun::default(),
        );
        let centre = [8.5, 41.0, 8.5];
        for quad in mesh.indices.chunks(6) {
            let v = |i: u32| {
                let o = i as usize * crate::mesh::VERTEX_FLOATS;
                [mesh.vertices[o], mesh.vertices[o + 1], mesh.vertices[o + 2]]
            };
            let (a, b, c) = (v(quad[0]), v(quad[1]), v(quad[2]));
            let n = cross(sub(b, a), sub(c, a));
            let mid = [
                (a[0] + c[0]) * 0.5,
                (a[1] + c[1]) * 0.5,
                (a[2] + c[2]) * 0.5,
            ];
            let outward = sub(mid, centre);
            assert!(
                dot(n, outward) > 0.0,
                "a face is wound inward: normal {n:?} against {outward:?}"
            );
        }
    }

    #[test]
    fn a_model_in_the_shade_is_not_lit_and_one_in_the_open_is() {
        let model = Model {
            name: "test".into(),
            parts: vec![part("body", None)],
        };
        let atlas = manifest();
        let sun = Sun::default();
        let open = mesh_model(&model, &still(), &atlas, &flat_world(), &sun);
        let lit = open
            .vertices
            .chunks(crate::mesh::VERTEX_FLOATS)
            .any(|v| v[7] > 0.0);
        assert!(lit, "nothing in the open is lit");

        // The same box, three blocks down inside the ground: nothing is lit.
        let buried = Pose {
            position: [8.5, 38.0, 8.5],
            ..still()
        };
        let mesh = mesh_model(&model, &buried, &atlas, &flat_world(), &sun);
        assert!(
            mesh.vertices
                .chunks(crate::mesh::VERTEX_FLOATS)
                .all(|v| v[7] == 0.0),
            "a box inside the ground is lit"
        );
    }

    #[test]
    fn a_body_that_has_settled_on_the_ground_is_not_lit_as_if_it_were_buried() {
        // A body resting on the ground has its feet a hair below the top of
        // the block: 40.999, not 41.0. The cell the feet are in is the solid
        // block, and its light is nothing — so the light has to be read from
        // the cell above, where the body actually is.
        let model = Model {
            name: "test".into(),
            parts: vec![part("body", None)],
        };
        let atlas = manifest();
        let world = flat_world();
        let sun = Sun::default();
        let settled = Pose {
            position: [8.5, 40.999, 8.5],
            ..still()
        };
        let standing = mesh_model(&model, &settled, &atlas, &world, &sun);
        let ambient_of = |mesh: &Mesh| {
            mesh.vertices
                .chunks(crate::mesh::VERTEX_FLOATS)
                .map(|v| v[8])
                .fold(f32::MIN, f32::max)
        };
        assert!(
            ambient_of(&standing) > 0.9,
            "a body standing in the open has ambient {}",
            ambient_of(&standing)
        );
        // And a body really inside the ground is still dark.
        let buried = Pose {
            position: [8.5, 38.0, 8.5],
            ..still()
        };
        let mesh = mesh_model(&model, &buried, &atlas, &world, &sun);
        assert!(
            ambient_of(&mesh) < 0.2,
            "a body inside the ground has ambient {}",
            ambient_of(&mesh)
        );
    }

    #[test]
    fn a_horse_has_a_seat_and_a_rider_does_not() {
        let horse: Model =
            serde_json::from_str(include_str!("../../../assets/models/horse.json")).unwrap();
        let rider: Model =
            serde_json::from_str(include_str!("../../../assets/models/rider.json")).unwrap();
        let saddle = seat(&horse, &still()).expect("the horse has a saddle");
        assert!(
            saddle[1] > 41.0,
            "the seat is not above the ground: {saddle:?}"
        );
        // The saddle is not at the horse's exact middle — it sits a little
        // back over the barrel — so this is "on the horse's back", not "at
        // its centre".
        assert!(
            (saddle[0] - 8.5).abs() < 0.1 && (saddle[2] - 8.5).abs() < 0.1,
            "the seat is off the horse's back: {saddle:?}"
        );
        assert!(seat(&rider, &still()).is_none());
    }

    #[test]
    fn a_walking_horse_meshes_differently_from_a_standing_one() {
        let horse: Model =
            serde_json::from_str(include_str!("../../../assets/models/horse.json")).unwrap();
        let atlas = manifest();
        let world = flat_world();
        let sun = Sun::default();
        let standing = mesh_model(&horse, &still(), &atlas, &world, &sun);
        let walking = mesh_model(
            &horse,
            &Pose {
                gait: 0.25,
                stride: 1.0,
                ..still()
            },
            &atlas,
            &world,
            &sun,
        );
        assert_eq!(standing.quads(), walking.quads());
        assert_ne!(
            standing.vertices, walking.vertices,
            "a walking horse has the same geometry as a standing one"
        );
    }

    #[test]
    fn the_generated_horse_meshes() {
        let horse: Model =
            serde_json::from_str(include_str!("../../../assets/models/horse.json")).unwrap();
        let mesh = mesh_model(
            &horse,
            &still(),
            &manifest(),
            &flat_world(),
            &Sun::default(),
        );
        assert_eq!(mesh.quads(), horse.parts.len() * 6);
        assert!(mesh.quads() > 100, "the horse is {} quads", mesh.quads());
    }

    #[test]
    fn a_part_with_an_unknown_material_is_skipped_rather_than_drawn_black() {
        let mut p = part("body", None);
        p.material = "no_such_material".to_string();
        let model = Model {
            name: "test".into(),
            parts: vec![p],
        };
        let mesh = mesh_model(
            &model,
            &still(),
            &manifest(),
            &flat_world(),
            &Sun::default(),
        );
        assert_eq!(mesh.quads(), 0);
    }

    #[test]
    fn the_shadow_test_sees_a_wall_and_misses_open_sky() {
        let mut store = ChunkStore::new();
        store.insert(ground_chunk(true));
        let sun = Sun::default();
        assert!(
            !sunlit(&store, [8.5, 41.5, 8.5], &sun),
            "the wall casts no shadow"
        );
        assert!(
            sunlit(&store, [2.5, 41.5, 8.5], &sun),
            "the open ground is in shadow"
        );
    }
}
