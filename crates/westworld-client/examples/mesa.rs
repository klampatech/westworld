//! Render the mesa country headlessly, in software, and write a PNG.
//!
//! This is the proof that the whole client pipeline works without a browser:
//! the server's generator makes the chunks, the client's game state holds
//! them, the mesher lights them, and the software renderer draws them. It is
//! also how the country gets *looked at* while the browser path is being
//! built.
//!
//! ```text
//! cargo run --release -p westworld-client --example mesa -- out.png [cx cz]
//! ```

use std::io::Cursor;

use westworld_client::game::Game;
use westworld_client::mesh::Sun;
use westworld_client::render::software::SoftwareRenderer;
use westworld_client::render::{Palette, Renderer};
use westworld_core::AtlasManifest;
use westworld_world::World;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let out = args.first().cloned().unwrap_or_else(|| "mesa.png".into());
    let cx: i32 = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(0);
    let cz: i32 = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(0);
    let width = 960usize;
    let height = 540usize;

    let manifest: AtlasManifest =
        serde_json::from_str(include_str!("../../../assets/textures/atlas.json"))
            .expect("the manifest parses");
    let atlas_png = include_bytes!("../../../assets/textures/atlas.png");
    let decoder = png::Decoder::new(Cursor::new(&atlas_png[..]));
    let mut reader = decoder.read_info().expect("the atlas decodes");
    let mut buf = vec![0; reader.output_buffer_size()];
    let info = reader.next_frame(&mut buf).expect("the atlas decodes");
    buf.truncate(info.buffer_size());

    let mut world = World::new(westworld_core::DEFAULT_SEED);
    let mut game = Game::new(manifest);
    let radius = 2;
    for dz in -radius..=radius {
        for dx in -radius..=radius {
            let chunk = (*world.chunk(cx + dx, cz + dz)).clone();
            game.on_chunk(chunk);
        }
    }
    let spawn = world.spawn();
    game.teleport([spawn[0] as f32, spawn[1] as f32, spawn[2] as f32]);
    // Look toward the mesa country rather than straight down.
    game.yaw = std::env::var("YAW")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(0.6);
    game.pitch = std::env::var("PITCH")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(-0.05);

    let mut renderer = SoftwareRenderer::new(buf, info.width as usize, info.height as usize);
    renderer.resize(width as u32, height as u32);
    let mut quads = 0;
    loop {
        let jobs = game.mesh_jobs(8);
        if jobs.is_empty() {
            break;
        }
        for (key, mesh) in jobs {
            quads += mesh.quads();
            renderer.upload(key, &mesh);
        }
    }
    let frame = game.frame(width as f32 / height as f32);
    renderer.draw(&frame, &Palette::default());

    let image = &renderer.image;
    let mut out_bytes = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut out_bytes, width as u32, height as u32);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder.write_header().expect("png header");
        writer
            .write_image_data(&image.pixels)
            .expect("png image data");
    }
    std::fs::write(&out, out_bytes).expect("write the render");
    let stats = renderer.stats();
    println!(
        "wrote {out} ({width}x{height}) from {} chunks, {} quads, {} triangles; eye {:?}, yaw {}",
        stats.chunks, quads, stats.triangles, frame.eye, game.yaw
    );
    let _ = Sun::default();
}
