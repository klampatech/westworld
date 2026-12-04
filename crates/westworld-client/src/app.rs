//! The browser application: the frame loop, the network, and the glue
//! between the DOM and the game.
//!
//! The client is a view plus input plus prediction (D13). Everything it
//! draws arrived from the server; the only thing it decides is what the
//! player is asking for.

use std::cell::RefCell;
use std::rc::Rc;

use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::spawn_local;
use web_sys::HtmlCanvasElement;

use westworld_core::atlas::AtlasManifest;
use westworld_core::Chunk;
use westworld_sim::{PlayerInput, TICK};

use crate::game::Game;
use crate::input::{attach, Input};
use crate::net::{fetch_bytes, fetch_text};
use crate::render::webgl2::WebGl2Renderer;
use crate::render::{Palette, Renderer};
use crate::stream::MESH_BUDGET;

thread_local! {
    static APP: RefCell<Option<Rc<RefCell<App>>>> = const { RefCell::new(None) };
}

struct App {
    game: Game,
    renderer: WebGl2Renderer,
    input: Rc<RefCell<Input>>,
    last: f64,
    accumulator: f32,
    palette: Palette,
    ready: bool,
}

/// Start the client. The canvas must already be in the page.
#[wasm_bindgen]
pub fn start(canvas_id: &str) -> Result<(), JsValue> {
    let window = web_sys::window().ok_or("no window")?;
    let document = window.document().ok_or("no document")?;
    let canvas: HtmlCanvasElement = document
        .get_element_by_id(canvas_id)
        .ok_or_else(|| JsValue::from_str(&format!("no element with id {canvas_id}")))?
        .dyn_into()?;
    let canvas_id = canvas_id.to_string();

    spawn_local(async move {
        if let Err(e) = boot(canvas, &canvas_id).await {
            web_sys::console::error_1(&JsValue::from_str(&format!("westworld: {e:?}")));
            report_error(&format!("{e:?}"));
        }
    });
    Ok(())
}

fn report_error(message: &str) {
    if let Some(window) = web_sys::window() {
        if let Some(document) = window.document() {
            if let Some(element) = document.get_element_by_id("status") {
                element.set_text_content(Some(message));
            }
        }
    }
}

async fn boot(canvas: HtmlCanvasElement, _canvas_id: &str) -> Result<(), JsValue> {
    let window = web_sys::window().ok_or("no window")?;
    let performance = window.performance().ok_or("no performance clock")?;

    let manifest_text = fetch_text("/atlas.json").await?;
    let manifest: AtlasManifest = serde_json::from_str(&manifest_text)
        .map_err(|e| JsValue::from_str(&format!("the atlas manifest is not JSON: {e}")))?;
    let atlas_png = fetch_bytes("/atlas.png").await?;
    let decoder = png::Decoder::new(std::io::Cursor::new(atlas_png));
    let mut reader = decoder
        .read_info()
        .map_err(|e| JsValue::from_str(&format!("the atlas is not a PNG: {e}")))?;
    let mut pixels = vec![0; reader.output_buffer_size()];
    let info = reader
        .next_frame(&mut pixels)
        .map_err(|e| JsValue::from_str(&format!("the atlas does not decode: {e}")))?;
    pixels.truncate(info.buffer_size());

    let spawn_text = fetch_text("/spawn.json").await?;
    let spawn: serde_json::Value = serde_json::from_str(&spawn_text)
        .map_err(|e| JsValue::from_str(&format!("spawn.json is not JSON: {e}")))?;
    let position = spawn
        .get("position")
        .and_then(|p| p.as_array())
        .ok_or("spawn.json has no position")?;
    let spawn = [
        position[0].as_f64().unwrap_or(0.0) as f32,
        position[1].as_f64().unwrap_or(0.0) as f32,
        position[2].as_f64().unwrap_or(0.0) as f32,
    ];

    let renderer =
        WebGl2Renderer::new(&canvas, &pixels, info.width as usize, info.height as usize)?;
    let mut game = Game::new(manifest);
    game.teleport(spawn);

    let input = Rc::new(RefCell::new(Input::new()));
    attach(input.clone(), canvas.clone());

    let app = Rc::new(RefCell::new(App {
        game,
        renderer,
        input,
        last: performance.now(),
        accumulator: 0.0,
        palette: Palette::default(),
        ready: true,
    }));
    APP.with(|slot| *slot.borrow_mut() = Some(app.clone()));

    // The frame loop: requestAnimationFrame hands us a timestamp, we advance
    // the body in fixed ticks, mesh what arrived, and draw.
    let loop_cell: Rc<RefCell<Option<Closure<dyn FnMut(f64)>>>> = Rc::new(RefCell::new(None));
    let loop_ref = loop_cell.clone();
    let app_for_loop = app.clone();
    *loop_cell.borrow_mut() = Some(Closure::new(move |now: f64| {
        frame(&app_for_loop, now);
        let window = web_sys::window().expect("a window");
        if let Some(callback) = loop_ref.borrow().as_ref() {
            let _ = window.request_animation_frame(callback.as_ref().unchecked_ref());
        }
    }));
    let window2 = web_sys::window().ok_or("no window")?;
    if let Some(callback) = loop_cell.borrow().as_ref() {
        window2.request_animation_frame(callback.as_ref().unchecked_ref())?;
    }
    Ok(())
}

fn frame(app: &Rc<RefCell<App>>, now: f64) {
    let mut app = app.borrow_mut();
    let dt = ((now - app.last) / 1000.0).clamp(0.0, 0.1) as f32;
    app.last = now;
    app.game.record_frame(dt * 1000.0);

    // Look: the mouse turns the head, and the head is what the body faces.
    let (dx, dy, _pressed) = app.input.borrow_mut().take();
    let sensitivity = app.input.borrow().sensitivity;
    app.game.yaw -= dx * sensitivity;
    app.game.pitch = (app.game.pitch - dy * sensitivity).clamp(-1.55, 1.55);

    // The body advances in fixed ticks, the same tick the server uses, so the
    // prediction and the authority agree.
    app.accumulator += dt;
    let (forward, strafe) = app.input.borrow().axes();
    let jump = app.input.borrow().jump();
    let sprint = app.input.borrow().sprint();
    let mut ticks = 0;
    while app.accumulator >= TICK && ticks < 8 {
        let input = PlayerInput {
            forward,
            strafe,
            jump,
            sprint,
            yaw: app.game.yaw,
        };
        app.game.tick(&input);
        app.accumulator -= TICK;
        ticks += 1;
    }

    // Ask for the chunks around the camera.
    let wanted = app.game.wanted();
    for key in wanted {
        app.game.streamer.mark_requested(key);
        let app_for_chunk = APP.with(|slot| slot.borrow().clone());
        spawn_local(async move {
            let Some(app) = app_for_chunk else {
                return;
            };
            let url = format!("/chunk.bin?x={}&z={}", key.0, key.1);
            match fetch_bytes(&url).await {
                Ok(bytes) => match Chunk::decode(&bytes) {
                    Ok(chunk) => app.borrow_mut().game.on_chunk(chunk),
                    Err(e) => {
                        web_sys::console::error_1(&JsValue::from_str(&format!(
                            "chunk {key:?} did not decode: {e}"
                        )));
                        app.borrow_mut().game.streamer.mark_failed(key);
                    }
                },
                Err(e) => {
                    web_sys::console::error_1(&JsValue::from_str(&format!(
                        "chunk {key:?} did not arrive: {e:?}"
                    )));
                    app.borrow_mut().game.streamer.mark_failed(key);
                }
            }
        });
    }

    // Mesh what arrived, a couple of chunks a frame (D33).
    for (key, mesh) in app.game.mesh_jobs(MESH_BUDGET) {
        app.renderer.upload(key, &mesh);
    }

    // Drop what the camera has walked away from.
    for key in app.game.chunks_to_drop() {
        app.renderer.forget(key);
        app.game.drop_chunk(key);
    }

    let canvas_size = app.renderer.stats();
    let _ = canvas_size;
    let aspect = aspect_of(&app);
    let frame = app.game.frame(aspect);
    let palette = app.palette;
    app.renderer.draw(&frame, &palette);
}

fn aspect_of(app: &App) -> f32 {
    let window = web_sys::window().expect("a window");
    let document = window.document().expect("a document");
    let Some(canvas) = document.get_element_by_id("view") else {
        return 16.0 / 9.0;
    };
    let Ok(canvas) = canvas.dyn_into::<HtmlCanvasElement>() else {
        return 16.0 / 9.0;
    };
    let w = canvas.width().max(1) as f32;
    let h = canvas.height().max(1) as f32;
    let _ = app;
    w / h
}

/// What the HUD shows. The page asks for this once a frame; the numbers are
/// the client's own, and they are what a proof quotes (D39).
#[wasm_bindgen]
pub fn hud() -> String {
    APP.with(|slot| {
        let Some(app) = slot.borrow().clone() else {
            return serde_json::json!({ "ready": false }).to_string();
        };
        let app = app.borrow();
        let state = app.game.sim.state();
        let stats = app.game.stats();
        let render = app.renderer.stats();
        serde_json::json!({
            "ready": app.ready,
            "position": state.position,
            "grounded": state.grounded,
            "yaw": app.game.yaw,
            "pitch": app.game.pitch,
            "frame_ms": app.game.frame_ms,
            "fps": if app.game.frame_ms > 0.0 { 1000.0 / app.game.frame_ms } else { 0.0 },
            "chunks": stats.held,
            "meshed": stats.meshed,
            "dirty": stats.dirty,
            "in_flight": stats.in_flight,
            "triangles": render.triangles,
            "meshes_built": app.game.meshes_built,
            "quads": app.game.quads,
            "locked": app.input.borrow().locked,
        })
        .to_string()
    })
}

/// Point the camera. The page uses this for the title screen and for proofs,
/// which cannot lock a pointer in a headless browser.
#[wasm_bindgen]
pub fn set_look(yaw: f32, pitch: f32) {
    APP.with(|slot| {
        if let Some(app) = slot.borrow().clone() {
            let mut app = app.borrow_mut();
            app.game.yaw = yaw;
            app.game.pitch = pitch.clamp(-1.55, 1.55);
        }
    });
}

/// Put the player somewhere. Used by the page's respawn and by proofs.
#[wasm_bindgen]
pub fn teleport(x: f32, y: f32, z: f32) {
    APP.with(|slot| {
        if let Some(app) = slot.borrow().clone() {
            app.borrow_mut().game.teleport([x, y, z]);
        }
    });
}

/// Mouse sensitivity, in radians per pixel.
#[wasm_bindgen]
pub fn set_sensitivity(radians_per_pixel: f32) {
    APP.with(|slot| {
        if let Some(app) = slot.borrow().clone() {
            app.borrow().input.borrow_mut().sensitivity = radians_per_pixel;
        }
    });
}

/// The camera's eye, for proofs that need to know where the picture was
/// taken from.
#[wasm_bindgen]
pub fn eye() -> Vec<f32> {
    APP.with(|slot| {
        let Some(app) = slot.borrow().clone() else {
            return vec![0.0, 0.0, 0.0];
        };
        let app = app.borrow();
        app.game.eye().to_vec()
    })
}
