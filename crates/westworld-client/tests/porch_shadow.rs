//! The porch slab is blocks, and D94's lesson is that a projecting element
//! casts: this meshes the hotel's chunk — the east row's two-storey flagship
//! with a porch — and reads the light channels on its street face.
//!
//! The concept's signature (reading 10) is the porch roof throwing "a broad
//! horizontal shadow across the lower wall and windows". The slab now sits
//! in the block store, so the mesher's own shadow ray can be blocked by it:
//! the wall's lower rows must carry the cast shadow (the plum band), and
//! nothing above the band may — the parapet and the upper wall wear the sun.
//! The slab's kerb-side fascia must be meshed and lit, which is what proves
//! the slab is real geometry and not a box that the shadow cannot see.
//!
//! Run with: `cargo test -p westworld-client --test porch_shadow`

use westworld_client::mesh::{mesh_chunk, Sun, VERTEX_FLOATS};
use westworld_client::world::ChunkStore;
use westworld_core::atlas::AtlasManifest;
use westworld_world::World;

#[test]
fn the_porch_slab_shadows_the_wall_under_it() {
    let json = include_str!("../../../assets/textures/atlas.json");
    let atlas: AtlasManifest = serde_json::from_str(json).unwrap();
    let mut world = World::new(westworld_core::DEFAULT_SEED);

    // The hotel stands at x 42..48, z 32..44 (east row, front x=42), with
    // its slab at z 31..45. The mesher pads by the sun's reach (40 blocks),
    // so the store holds every chunk that padding can read.
    let mut store = ChunkStore::new();
    for cx in 0..=6 {
        for cz in 0..=5 {
            let chunk = world.chunk(cx, cz);
            store.insert((*chunk).clone());
        }
    }

    let sun = Sun::default();
    let mesh = mesh_chunk(&store, 2, 2, &atlas, &sun);

    // Vertex layout (mesh.rs): [0..3] position, [3..5] q (the face's own
    // axes: on a west face q = (z, y)), [5..7] tile, then sun, ambient,
    // shadow, turned.
    let mut band = 0usize; // shadowed corners on the lower wall and windows
    let mut above = 0usize; // shadowed corners above the band — must be none
    let mut fascia = 0usize; // lit corners on the slab's kerb-side face
    let mut wall_quads = 0usize;
    for q in 0..mesh.quads() {
        let idx = &mesh.indices[q * 6..q * 6 + 6];
        let verts: Vec<&[f32]> = idx
            .iter()
            .map(|&v| &mesh.vertices[v as usize * VERTEX_FLOATS..(v as usize + 1) * VERTEX_FLOATS])
            .collect();
        let on_plane = |x: f32| verts.iter().all(|d| (d[0] - x).abs() < 1e-3);
        let ys: Vec<f32> = verts.iter().map(|d| d[1]).collect();
        let zs: Vec<f32> = verts.iter().map(|d| d[3]).collect();
        let in_porch_z = zs.iter().cloned().fold(f32::MAX, f32::min) >= 31.0 - 1e-3
            && zs.iter().cloned().fold(f32::MIN, f32::max) <= 46.0 + 1e-3;

        if on_plane(42.0) && in_porch_z {
            // The hotel's street face: x = 42, over the porch's z span.
            wall_quads += 1;
            let y0 = ys.iter().cloned().fold(f32::MAX, f32::min);
            let y1 = ys.iter().cloned().fold(f32::MIN, f32::max);
            if y0 < 68.5 && y1 > 64.0 {
                for d in verts.iter() {
                    let y = d[1];
                    if (65.5..68.5).contains(&y) && d[9] > 0.5 {
                        band += 1;
                    }
                    if (68.5..72.0).contains(&y) && d[9] > 0.5 {
                        above += 1;
                    }
                }
            }
        }
        if on_plane(40.0) && in_porch_z {
            // The slab's kerb-side fascia: x = 40, the slab's own row.
            for d in verts.iter() {
                if (67.0..68.0).contains(&d[1]) && d[7] > 0.1 {
                    fascia += 1;
                }
            }
        }
    }

    println!(
        "hotel street face: {wall_quads} quads, {band} shadowed corners in the band, \
         {above} above it, {fascia} lit fascia corners"
    );
    assert!(wall_quads > 0, "the hotel's street face is not meshed");
    assert!(
        band >= 5,
        "the porch slab casts no shadow band on the wall under it ({band} corners)"
    );
    assert_eq!(
        above, 0,
        "shadow above the porch band — something else is shading the facade"
    );
    assert!(
        fascia >= 5,
        "the slab's fascia is not meshed or not lit ({fascia} corners)"
    );
}
