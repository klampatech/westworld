//! A diagnostic probe for the graphics loop, not a shipped assertion: mesh
//! the real town chunks and print the west-facing quads of the church's and
//! the hotel's street faces — their merge structure, their atlas tile, and
//! their vertex light channels (sun / ambient / shadow / turned) — so a
//! luminance band measured in a picture can be attributed to the mesher's
//! quads, its tile choice, or its lighting, or exonerated.
//!
//! This is how the facade banding was settled: the band's boundaries matched
//! the merge-region boundaries, the band's contrast matched the two atlas
//! variants' luminance ratio, and every light channel on the wall was
//! uniform — so the band was the tile, not the light.
//!
//! A vertex at x = 42.0 is not necessarily a facade vertex: the south, up
//! and north faces of the wall blocks all carry vertices on that plane.
//! The facade is isolated by the vertex's `q` (its position in the face's
//! own axes): on the west face q = (z, y), so a facade vertex has
//! q[0] in the facade's z range and q[1] = y, while the up face carries
//! q[1] = x (>= 42) and the south/north faces carry q[0] = x.
//!
//! It is `#[ignore]`d because it generates fifty chunks and prints a page:
//! a tool, not a gate. The invariant it was written to find is gated by
//! `a_flat_chunk_keeps_its_variants_across_the_merge` in mesh.rs.
//!
//! Run with:
//!   cargo test -p westworld-client --test facade_probe -- --ignored --nocapture

use westworld_client::mesh::{mesh_chunk, Sun, VERTEX_FLOATS};
use westworld_client::world::ChunkStore;
use westworld_core::atlas::AtlasManifest;
use westworld_world::World;

#[test]
#[ignore]
fn facade_probe() {
    let json = include_str!("../../../assets/textures/atlas.json");
    let atlas: AtlasManifest = serde_json::from_str(json).unwrap();
    let mut world = World::new(westworld_core::DEFAULT_SEED);

    // The chunks the client would hold with the camera near the church:
    // the mesher pads a chunk by the sun's reach, so the store must hold
    // every chunk that padding can read, or the probe measures a world the
    // client never meshes.
    let mut store = ChunkStore::new();
    for cx in 0..=6 {
        for cz in 2..=8 {
            let chunk = world.chunk(cx, cz);
            store.insert((*chunk).clone());
        }
    }

    let sun = Sun::default();
    // Quad counts over town chunks and plain country, so the cost of a
    // change to the merge rule can be measured on both.
    let mut counts = Vec::new();
    let start = std::time::Instant::now();
    for (cx, cz) in [(2, 2), (2, 4), (2, 5), (5, 5), (6, 5), (5, 6)] {
        let mesh = mesh_chunk(&store, cx, cz, &atlas, &sun);
        counts.push((cx, cz, mesh.quads()));
    }
    let elapsed = start.elapsed();
    println!(
        "MESH TIME for 6 chunks: {:?} ({:?} each)",
        elapsed,
        elapsed / 6
    );
    let line = counts
        .iter()
        .map(|(x, z, n)| format!("({x},{z})={n}"))
        .collect::<Vec<_>>()
        .join(" ");
    println!("QUAD COUNTS: {line}");
    for (cx, cz) in [(2, 4), (2, 5)] {
        let mesh = mesh_chunk(&store, cx, cz, &atlas, &sun);
        println!("== chunk ({cx},{cz}): {} quads total", mesh.quads());
        // Walk the quads; keep the ones whose four vertices are all on the
        // church's street face: x = 42, q[0] (the face's z axis) in
        // 73..85, q[1] (the face's y axis) at most 70.5.
        let mut kept = 0;
        for q in 0..mesh.quads() {
            let idx = &mesh.indices[q * 6..q * 6 + 6];
            let verts: Vec<&[f32]> = idx
                .iter()
                .map(|&v| {
                    &mesh.vertices[v as usize * VERTEX_FLOATS..(v as usize + 1) * VERTEX_FLOATS]
                })
                .collect();
            let facade = verts.iter().all(|d| {
                (d[0] - 42.0).abs() < 1e-3
                    && d[3] > 73.0 - 1e-3
                    && d[3] < 85.0 + 1e-3
                    && d[4] < 72.5 + 1e-3
            });
            if !facade {
                continue;
            }
            kept += 1;
            // The quad's extent in world y and z, from its corners.
            let ys: Vec<f32> = verts.iter().map(|d| d[1]).collect();
            let zs: Vec<f32> = verts.iter().map(|d| d[2]).collect();
            let (y0, y1) = (
                ys.iter().cloned().fold(f32::MAX, f32::min),
                ys.iter().cloned().fold(f32::MIN, f32::max),
            );
            let (z0, z1) = (
                zs.iter().cloned().fold(f32::MAX, f32::min),
                zs.iter().cloned().fold(f32::MIN, f32::max),
            );
            let tile = (verts[0][5], verts[0][6]);
            // One line per quad: extent, tile, and whether every corner is
            // identical in the light channels.
            let uniform = verts.windows(2).all(|w| {
                (w[0][7] - w[1][7]).abs() < 1e-4
                    && (w[0][8] - w[1][8]).abs() < 1e-4
                    && (w[0][9] - w[1][9]).abs() < 1e-4
                    && (w[0][10] - w[1][10]).abs() < 1e-4
            });
            let (s0, a0, h0, t0) = (verts[0][7], verts[0][8], verts[0][9], verts[0][10]);
            print!(
                "  quad y [{y0:.2}..{y1:.2}] z [{z0:.2}..{z1:.2}] tile ({:.3},{:.3})  sun {:.2} amb {:.2} sh {:.2} turn {:.2}  uniform={}",
                tile.0, tile.1, s0, a0, h0, t0, uniform
            );
        }
        println!("   {} facade quads", kept);
    }
}
