//! The street's plum, decomposed by ablation: the same frame the town proof
//! shoots, rendered natively with the software renderer — the mesher, the
//! camera, the palette and the haze exactly as the game draws them — and each
//! object class removed in turn. The plum delta *is* that object's exact
//! contribution to the frame's shadow read: no unprojection, no vision read,
//! no guessing.
//!
//! The frame is the street camera (x=36, z=50, looking north, the proof's own
//! shot) at the proof's own hour: the server starts at 9.0 and publishes
//! `daylight(9.0)` as the palette's light.
//!
//! Run with: `cargo test -p westworld-client --test street_attribution -- --nocapture`

use westworld_client::game::{FAR, FOV, NEAR};
use westworld_client::math::{cross, look_at, multiply, normalize, perspective, view_direction};
use westworld_client::mesh::{mesh_chunk, Sun};
use westworld_client::render::{software::SoftwareRenderer, Frame, Palette, Renderer};
use westworld_client::world::ChunkStore;
use westworld_core::atlas::AtlasManifest;
use westworld_core::DetailBox;
use westworld_world::World;

const W: u32 = 1280;
const H: u32 = 720;
/// The proof's street box (D98): the region `measure_street.py` reads.
const BOX: (i32, i32, i32, i32) = (320, 280, 960, 700);

fn atlas() -> (AtlasManifest, Vec<u8>, usize, usize) {
    let manifest: AtlasManifest =
        serde_json::from_str(include_str!("../../../assets/textures/atlas.json")).unwrap();
    let png = include_bytes!("../../../assets/textures/atlas.png");
    let decoder = png::Decoder::new(std::io::Cursor::new(png));
    let mut reader = decoder.read_info().expect("the atlas decodes");
    let mut buf = vec![0; reader.output_buffer_size()];
    let info = reader.next_frame(&mut buf).expect("the atlas decodes");
    buf.truncate(info.buffer_size());
    (manifest, buf, info.width as usize, info.height as usize)
}

/// One rendered frame's populations inside the street box, counted the way
/// `measure_street.py` counts them — the same thresholds, so the number here
/// and the number there mean the same thing.
#[derive(Debug, Default, Clone, Copy)]
struct Counts {
    plum: usize,
    warm_lit: usize,
    warm_dark: usize,
    other: usize,
}

fn classify(px: [u8; 3]) -> &'static str {
    let r = px[0] as i32;
    let g = px[1] as i32;
    let b = px[2] as i32;
    let lum = (r * 299 + g * 587 + b * 114) / 1000;
    if lum < 90 && b >= r - 8 {
        "plum"
    } else if r > b + 12 && lum >= 90 {
        "warm_lit"
    } else if r > b + 12 && lum < 90 {
        "warm_dark"
    } else {
        "other"
    }
}

/// Render the street frame with the town's boxes filtered by `drop`, and hand
/// back the frame's pixels and the box's counts.
fn shot(drop: &dyn Fn(&DetailBox) -> bool) -> (Vec<u8>, Counts) {
    let (manifest, pixels, aw, ah) = atlas();
    let mut world = World::new(westworld_core::DEFAULT_SEED);
    let mut store = ChunkStore::new();
    // The streamed square the camera sees: radius 3 around its own chunk.
    let chunks: Vec<(i32, i32)> = (0..=6)
        .flat_map(|cz| (-1..=5).map(move |cx| (cx, cz)))
        .collect();
    for &(cx, cz) in &chunks {
        let mut c = (*world.chunk(cx, cz)).clone();
        c.boxes.retain(|b| !drop(b));
        store.insert(c);
    }
    let sun = Sun::default();
    let mut r = SoftwareRenderer::new(pixels, aw, ah);
    r.resize(W, H);
    for &(cx, cz) in &chunks {
        let mesh = mesh_chunk(&store, cx, cz, &manifest, &sun);
        r.upload((cx, cz), &mesh);
    }
    // The proof's camera: the server placed the eye where the script asked —
    // (36, 50), on the street's midline, looking north.
    let eye = [36.0f32, 64.0 + 1.62, 50.0];
    let forward = view_direction(std::f32::consts::PI, 0.0);
    // The game's own basis (game.rs `frame_at`): right is perpendicular to
    // forward and to the world's up, up completes the triple.
    let right = normalize(cross(forward, [0.0, 1.0, 0.0]));
    let up = cross(right, forward);
    let view = look_at(eye, forward, [0.0, 1.0, 0.0]);
    let proj = perspective(FOV, W as f32 / H as f32, NEAR, FAR);
    let edge = 3.0 * 16.0; // WANT_RADIUS * CHUNK_W, the game's own haze end
    let frame = Frame {
        view_proj: multiply(&proj, &view),
        eye,
        right,
        up,
        forward,
        sun_dir: sun.dir,
        haze_start: edge / 6.0,
        haze_end: edge,
    };
    // The proof's hour: the server starts at 9.0 and the shot is taken the
    // moment it is up, so the palette is the 9 o'clock light.
    let palette = Palette::at(westworld_sim::daylight(9.0));
    r.draw(&frame, &palette);

    let mut counts = Counts::default();
    let (x0, y0, x1, y1) = BOX;
    for py in y0..y1 {
        for px in x0..x1 {
            let o = ((py * W as i32 + px) * 4) as usize;
            match classify([
                r.image.pixels[o],
                r.image.pixels[o + 1],
                r.image.pixels[o + 2],
            ]) {
                "plum" => counts.plum += 1,
                "warm_lit" => counts.warm_lit += 1,
                "warm_dark" => counts.warm_dark += 1,
                _ => counts.other += 1,
            }
        }
    }
    (r.image.pixels.clone(), counts)
}

fn ratio(c: &Counts) -> f64 {
    let denom = c.plum + c.warm_lit;
    if denom == 0 {
        0.0
    } else {
        c.plum as f64 / denom as f64 * 100.0
    }
}

fn report(label: &str, c: &Counts) {
    let total = c.plum + c.warm_lit + c.warm_dark + c.other;
    println!(
        "{label:<22} plum {:>6} ({:4.1}%)  warm_lit {:>6} ({:4.1}%)  warm_dark {:>6} ({:4.1}%)  ratio {:5.1}%",
        c.plum,
        c.plum as f64 / total as f64 * 100.0,
        c.warm_lit,
        c.warm_lit as f64 / total as f64 * 100.0,
        c.warm_dark,
        c.warm_dark as f64 / total as f64 * 100.0,
        ratio(c),
    );
}

fn write_png(name: &str, pixels: &[u8]) {
    let file = std::fs::File::create(format!("/tmp/attribution-{name}.png")).unwrap();
    let mut encoder = png::Encoder::new(std::io::BufWriter::new(file), W, H);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header().unwrap();
    writer.write_image_data(pixels).unwrap();
}

#[test]
fn the_street_plum_decomposes_by_object() {
    let none = |_: &DetailBox| false;
    // The wagon and its spilled cargo: the bed, its sides, the tongue, the
    // wheels, the crate and the barrel at the kerb.
    let wagon = |b: &DetailBox| {
        let c = b.centre;
        c[0] > 36.3 && c[0] < 39.6 && c[2] > 52.2 && c[2] < 59.8 && c[1] < 67.0
    };
    // The telegraph line: the pole posts, crossarms, insulators and wires
    // on the west boardwalk.
    let poles = |b: &DetailBox| {
        let c = b.centre;
        c[0] > 29.9 && c[0] < 31.1 && c[1] > 66.0
    };

    let (full_pixels, full) = shot(&none);
    let (no_wagon_pixels, no_wagon) = shot(&wagon);
    let (_, no_poles) = shot(&poles);
    let (_, no_both) = shot(&(|b| wagon(b) || poles(b)));

    println!(
        "== the street box (320,280,960,700), software-rendered at the proof's camera and hour"
    );
    report("full town", &full);
    report("without wagon+cargo", &no_wagon);
    report("without telegraph", &no_poles);
    report("without both", &no_both);
    println!(
        "wagon+cargo plum share of the full frame: {:.1}%",
        (full.plum - no_wagon.plum) as f64 / full.plum as f64 * 100.0
    );
    println!(
        "telegraph plum share of the full frame: {:.1}%",
        (full.plum - no_poles.plum) as f64 / full.plum as f64 * 100.0
    );

    // The fidelity anchor: the software frame must land near the browser
    // frame's measured numbers (plum 4.1% of the box, ratio 5.5% — the
    // D105 re-shoot, after the mesher's shadow ray began testing the boxes'
    // own AABBs instead of their rasterised cells), or this decomposition is
    // measuring a frame nobody sees.
    let total = full.plum + full.warm_lit + full.warm_dark + full.other;
    let plum_share = full.plum as f64 / total as f64 * 100.0;
    println!("plum share of box: {plum_share:.1}% (the browser frame measured 4.1%)");
    // The anchor is pinned to the shipped sun's browser frame (D105). A sun
    // probe (tools/proofs/sun-probe.sh, D106) deliberately moves the sun away
    // from it, so `WW_PROBE=1` skips the anchor and keeps the measurements —
    // the probe reads the printed ratios, not the assertion. The default run
    // keeps the anchor: a decomposition that measures a frame nobody sees is
    // not evidence.
    if std::env::var("WW_PROBE").is_err() {
        assert!(
            (plum_share - 4.1).abs() < 2.0,
            "the software frame's plum share {plum_share:.1}% is far from the browser's 4.1% — \
             this decomposition would be measuring a frame nobody sees"
        );
        assert!(
            (ratio(&full) - 5.5).abs() < 2.5,
            "the software frame's ratio {:.1}% is far from the browser's 5.5%",
            ratio(&full)
        );
    }

    write_png("full", &full_pixels);
    write_png("no-wagon", &no_wagon_pixels);
}
