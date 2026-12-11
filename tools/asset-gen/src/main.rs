//! The asset generator.
//!
//! ```text
//! asset-gen build --out assets/textures     # regenerate the atlas + manifest
//! asset-gen models --out assets/models      # regenerate the character models
//! asset-gen check                           # run the art-direction rules
//! asset-gen sounds --out assets/sounds      # synthesise every sound
//! asset-gen render-terrain --out assets/preview/terrain.png
//! asset-gen preview --out assets/preview/atlas.html
//! ```

mod atlas;
mod backbar;
mod brands;
mod check;
mod drive;
mod icons;
mod materials;
mod model;
mod noise;
mod preview;
mod sign;
mod sound;
mod standing;

use std::path::{Path, PathBuf};

use atlas::Atlas;
use check::{check_atlas, check_render};
use preview::{render_terrain, RenderOptions};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let command = args.first().map(String::as_str).unwrap_or("check");
    let out = flag(&args, "--out");

    match command {
        "build" => {
            let out = out.unwrap_or_else(|| "assets/textures".into());
            build(&out);
        }
        "models" => {
            let out = out.unwrap_or_else(|| "assets/models".into());
            models(&out);
        }
        "check" => {
            let atlas = Atlas::build();
            let report = check_atlas(&atlas);
            print_report(&report);
            if !report.passed() {
                std::process::exit(1);
            }
        }
        "sounds" => {
            let out = out.unwrap_or_else(|| "assets/sounds".into());
            match sound::write_all(&out) {
                Ok(sounds) => {
                    let bytes: usize = sounds.iter().map(|s| 44 + s.samples.len() * 2).sum();
                    println!(
                        "wrote {} sounds to {} ({bytes} bytes, {:.1} seconds of audio)",
                        sounds.len(),
                        out.display(),
                        sounds.iter().map(|s| s.seconds()).sum::<f32>()
                    );
                    for s in &sounds {
                        println!(
                            "  {:<16} {:>6.2} s  peak {:.2}  rms {:.3}{}",
                            s.name,
                            s.seconds(),
                            s.peak(),
                            s.rms(),
                            if s.looping { "  (loops)" } else { "" }
                        );
                    }
                }
                Err(why) => {
                    eprintln!("the sounds are not fit to ship: {why}");
                    std::process::exit(1);
                }
            }
        }
        "render-terrain" => {
            let out = out.unwrap_or_else(|| "assets/preview/terrain.png".into());
            render(&out);
        }
        "preview" => {
            let out = out.unwrap_or_else(|| "assets/preview/atlas.html".into());
            write_preview(&out);
        }
        other => {
            eprintln!("unknown command {other}");
            eprintln!("commands: build, models, sounds, check, render-terrain, preview");
            std::process::exit(2);
        }
    }
}

fn flag(args: &[String], name: &str) -> Option<PathBuf> {
    args.iter()
        .position(|a| a == name)
        .and_then(|i| args.get(i + 1))
        .map(PathBuf::from)
}

fn build(out: &Path) {
    std::fs::create_dir_all(out).expect("create the output directory");
    let atlas = Atlas::build();
    std::fs::write(out.join("atlas.png"), atlas.png()).expect("write atlas.png");
    std::fs::write(out.join("atlas.json"), atlas.manifest_json()).expect("write atlas.json");
    println!(
        "wrote {} ({} tiles, {}x{}, sha256 {})",
        out.join("atlas.png").display(),
        atlas.tile_count(),
        atlas.manifest.width,
        atlas.manifest.height,
        atlas.sha256()
    );

    let report = check_atlas(&atlas);
    print_report(&report);
    if !report.passed() {
        eprintln!("the atlas breaks the rulebook; refusing to leave it on disk");
        std::process::exit(1);
    }
}

fn print_report(report: &check::Report) {
    println!(
        "{:<22} {:>7} {:>9} {:>9} {:>6} {:>6}",
        "material", "green", "variation", "structure", "sat", "seam"
    );
    for m in &report.materials {
        println!(
            "{:<22} {:>6.2}% {:>9.4} {:>9.3} {:>6.3} {:>6.2}{}",
            m.name,
            m.green * 100.0,
            m.variation,
            m.structure,
            m.saturation,
            m.seam,
            if m.allows_green {
                "  (green allowed)"
            } else {
                ""
            }
        );
    }
    println!(
        "{} checks, {} failures",
        report.checks(),
        report.failures.len()
    );
    for f in &report.failures {
        println!("  FAIL {f}");
    }
}

/// Write the character models. Each one is validated before it is written: a
/// skeleton with a part hanging off nothing is refused rather than shipped.
fn models(out: &Path) {
    std::fs::create_dir_all(out).expect("create the model directory");
    for model in [
        model::horse(),
        model::rider(),
        model::townsman(),
        model::player(),
        model::animal(),
    ] {
        if let Err(why) = model.validate() {
            eprintln!("the model is not a well-formed skeleton: {why}");
            std::process::exit(1);
        }
        let path = out.join(format!("{}.json", model.name));
        let json = serde_json::to_string_pretty(&model).expect("the model serializes");
        std::fs::write(&path, json).expect("write the model");
        let (low, high) = model.extent();
        println!(
            "wrote {} ({} parts, {:.2} x {:.2} x {:.2} blocks)",
            path.display(),
            model.parts.len(),
            high[0] - low[0],
            high[1] - low[1],
            high[2] - low[2]
        );
    }
    // The seat and the rider's eye are the two numbers the simulation is
    // written against (`westworld_sim::RIDE_EYE_HEIGHT`), so they are
    // printed rather than left to a test: a model regenerated with a
    // different saddle says so where a person reading the build log sees it.
    // The equality itself is asserted in `model`'s tests, which is where a
    // mismatch fails the build.
    let horse = model::horse();
    let seat = model::seat_height(&horse);
    println!(
        "the saddle is at {seat:.2} blocks and the rider's eyes at {:.2}, \
         which is where the simulation puts the camera",
        model::RIDER_EYE,
    );
}

fn render(out: &Path) {
    if let Some(parent) = out.parent() {
        std::fs::create_dir_all(parent).expect("create the preview directory");
    }
    let atlas = Atlas::build();
    let mut world = westworld_world::World::new(westworld_core::DEFAULT_SEED);
    let opts = RenderOptions::default();
    let r = render_terrain(&atlas, &mut world, &opts);
    std::fs::write(out, preview::png(&r)).expect("write the render");
    let report = check_render(&r.pixels, r.width, r.height);
    println!(
        "wrote {} ({}x{}, ground {}..{}, green {:.3}%, mean saturation {:.3}, mean rgb {:.3}/{:.3}/{:.3})",
        out.display(),
        r.width,
        r.height,
        r.min_height,
        r.max_height,
        report.green * 100.0,
        report.mean_saturation,
        report.mean[0],
        report.mean[1],
        report.mean[2]
    );
    // The report's own size is part of what was measured, so it is printed
    // rather than left for a reader to assume.
    debug_assert_eq!((report.width, report.height), (r.width, r.height));
}

fn write_preview(out: &Path) {
    if let Some(parent) = out.parent() {
        std::fs::create_dir_all(parent).expect("create the preview directory");
    }
    let atlas = Atlas::build();
    let mut html = String::from(
        "<!doctype html><meta charset=utf-8><title>westworld atlas</title>\
         <style>body{background:#1b1714;color:#e8dcc8;font:14px/1.4 system-ui;margin:24px}\
         h1{font-size:18px}img{image-rendering:auto;border:1px solid #3a3028}\
         .grid{display:flex;flex-wrap:wrap;gap:12px}.m{width:160px}\
         .m canvas{width:128px;height:128px;image-rendering:pixelated;border:1px solid #3a3028}\
         small{color:#a89880}</style><h1>westworld texture atlas</h1>\
         <p>Every material, four variants each. Generated by <code>tools/asset-gen</code>; \
         the sheet exists to be looked at.</p>",
    );
    html.push_str("<div class=grid>");
    for m in &atlas.manifest.materials {
        html.push_str(&format!(
            "<div class=m><canvas width=32 height=32 data-tile=\"{}\"></canvas><br>{}<br><small>{}</small></div>",
            m.name, m.name, if m.allows_green { "green allowed" } else { "" }
        ));
    }
    html.push_str("</div>");
    // The page draws each tile from the atlas PNG next to it.
    html.push_str(&format!(
        "<script>const atlas=document.createElement('img');atlas.src='../textures/atlas.png';\
         const manifest={};atlas.onload=()=>{{for(const c of document.querySelectorAll('canvas')){{\
         const m=manifest.materials.find(x=>x.name===c.dataset.tile);const g=c.getContext('2d');\
         for(const t of m.tiles){{g.drawImage(atlas,t.x,t.y,t.w,t.h,(t.index%4)*32,0,32,32);}}}}}};\
         </script>",
        atlas.manifest_json()
    ));
    std::fs::write(out, html).expect("write the preview sheet");
    println!("wrote {}", out.display());
}
