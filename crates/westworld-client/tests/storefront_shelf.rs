//! The storefront shelf is the shadow-side row's horizontal, and it must
//! read the way reading 09's shadow-side ledges read: as a line that is
//! *not* the wall. The mesher's two shadow populations (D93) are what
//! draw it — the saloon's street face turns away from the one low sun and
//! wears the warm dark, while the shelf's own top face looks up at the sun
//! and is turned into the cast shadow's plum by the false front above it.
//! A shelf that meshed without those channels — or that interpenetrated
//! the joinery — would read flat, and this gate is where that shows up.
//!
//! Run with: `cargo test -p westworld-client --test storefront_shelf`

use westworld_client::mesh::{mesh_chunk, Sun, VERTEX_FLOATS};
use westworld_client::world::ChunkStore;
use westworld_core::atlas::AtlasManifest;
use westworld_world::World;

#[test]
fn the_shelf_reads_the_plum_line_against_the_warm_dark_wall() {
    let json = include_str!("../../../assets/textures/atlas.json");
    let atlas: AtlasManifest = serde_json::from_str(json).unwrap();
    let mut world = World::new(westworld_core::DEFAULT_SEED);

    // The saloon stands at x 18..24, z 18..29 (west row, front x=24 —
    // D103 set the row back from the kerb), in chunk (1, 1). The mesher
    // pads by the sun's reach (40 blocks), so the store holds every chunk
    // that padding can read.
    let mut store = ChunkStore::new();
    for cx in 0..=3 {
        for cz in 0..=3 {
            let chunk = world.chunk(cx, cz);
            store.insert((*chunk).clone());
        }
    }

    let sun = Sun::default();
    let mesh = mesh_chunk(&store, 1, 1, &atlas, &sun);

    // Vertex layout (mesh.rs): [0..3] position, [3..5] q, [5..7] tile,
    // then sun, ambient, shadow, turned.
    let mut shelf_plum = 0usize; // shadowed corners on the shelf's top face
    let mut shelf_turned = 0usize; // turned corners on the same face — must be none
    let mut wall_turned = 0usize; // warm-dark corners on the street face under the shelf
    for q in 0..mesh.quads() {
        let idx = &mesh.indices[q * 6..q * 6 + 6];
        let verts: Vec<&[f32]> = idx
            .iter()
            .map(|&v| &mesh.vertices[v as usize * VERTEX_FLOATS..(v as usize + 1) * VERTEX_FLOATS])
            .collect();
        let ys: Vec<f32> = verts.iter().map(|d| d[1]).collect();
        let xs: Vec<f32> = verts.iter().map(|d| d[0]).collect();
        let zs: Vec<f32> = verts.iter().map(|d| d[2]).collect();

        // The shelf's top face: the y = 67.25 plane, standing ¼ proud of
        // the face at x = 25, over the saloon's own z span.
        let on_shelf_top = ys.iter().all(|&y| (y - 67.25).abs() < 1e-3)
            && xs
                .iter()
                .all(|&x| (25.0 - 1e-3..=25.25 + 1e-3).contains(&x))
            && zs.iter().all(|&z| (18.0 - 1e-3..=30.0 + 1e-3).contains(&z));
        if on_shelf_top {
            for d in verts.iter() {
                if d[9] > 0.5 {
                    shelf_plum += 1;
                }
                if d[10] > 0.5 {
                    shelf_turned += 1;
                }
            }
        }

        // The saloon's street face: the x = 25 plane, below the shelf,
        // over the saloon's own z span.
        let on_street_face = xs.iter().all(|&x| (x - 25.0).abs() < 1e-3)
            && ys
                .iter()
                .all(|&y| (64.0 - 1e-3..=67.25 + 1e-3).contains(&y))
            && zs.iter().all(|&z| (18.0 - 1e-3..=30.0 + 1e-3).contains(&z));
        if on_street_face {
            for d in verts.iter() {
                if d[10] > 0.5 {
                    wall_turned += 1;
                }
            }
        }
    }

    println!(
        "saloon: {shelf_plum} plum corners on the shelf top, {shelf_turned} turned on it, \
         {wall_turned} warm-dark corners on the street face under it"
    );
    assert!(
        shelf_plum >= 4,
        "the shelf's top face is not meshed, or the false front casts nothing on it ({shelf_plum})"
    );
    assert_eq!(
        shelf_turned, 0,
        "the shelf's top face reads turned-away, not cast-shadowed — the populations are mixed"
    );
    assert!(
        wall_turned >= 20,
        "the street face under the shelf does not read the warm dark ({wall_turned} corners)"
    );
}
