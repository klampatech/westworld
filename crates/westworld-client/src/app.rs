//! The browser application: the frame loop, the network, and the glue
//! between the DOM and the game.
//!
//! The client is a view plus input plus prediction (D13). Everything it
//! draws arrived from the server; the only thing it decides is what the
//! player is asking for.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::atomic::AtomicBool;

use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::spawn_local;
use web_sys::HtmlCanvasElement;

use westworld_core::atlas::AtlasManifest;
use westworld_core::model::Model;
use westworld_core::Chunk;
use westworld_sim::{PlayerInput, TICK};

use crate::audio::Audio;
use crate::game::{
    AnimalEntity, DogEntity, DoorEntity, Game, HorseEntity, NpcEntity, RemotePlayer, SounderEntity,
    StakeEntity, StationEntity, UsableEntity, UseAction, WorldClock,
};
use crate::input::{attach, Input};
use crate::net::{fetch_bytes, fetch_text, get_json, post_json};
use crate::predict::{Answer, Predictor};
use crate::ray::{ray_cast, Hit};
use crate::render::webgl2::WebGl2Renderer;
use crate::render::{Palette, Renderer};
use crate::sound_plan::{
    family_at, hoof_name, position_of, step_name, town_gain, wind_gain, HOOF_STRIDE, STEP_STRIDE,
};
use crate::stream::MESH_BUDGET;
use crate::ui::{Panel, UiSpec, UiState};
use westworld_core::{BlockDef, BlockId};

/// The frame loop's own handle: a cell that holds the callback that
/// re-registers itself with `requestAnimationFrame`.
type FrameLoop = Rc<RefCell<Option<Closure<dyn FnMut(f64)>>>>;

thread_local! {
    static APP: RefCell<Option<Rc<RefCell<App>>>> = const { RefCell::new(None) };
}

/// What the page asked for, remembered independently of the app's existence.
///
/// `?edit=0` and `?reconcile=0` are applied by the page, and the page can
/// only apply them once the client exists — but the client starts talking to
/// the server the moment it boots, and on a fast machine the first `/input`
/// answer arrives before the page has run a single poll tick. A correction
/// that slipped in before the switch landed is a correction the negative
/// control cannot have (D30's proof measured exactly that in CI: one
/// correction with `?reconcile=0`). So the setters record the wanted value
/// here as well, and `boot` reads it again when the app is built: the switch
/// applies whether the page sets it before or after `start`.
static EDITS_WANTED: AtomicBool = AtomicBool::new(true);
static RECONCILE_WANTED: AtomicBool = AtomicBool::new(true);
/// Whether the town's bodies are carried between publications (D148,
/// roadmap F28). `?ease=0` in the page's address stores false here before
/// the client exists, the way the other two switches do: the setter
/// remembers what the page asked for and the client reads it again as it
/// boots.
static EASE_WANTED: AtomicBool = AtomicBool::new(true);

struct App {
    game: Game,
    renderer: WebGl2Renderer,
    input: Rc<RefCell<Input>>,
    /// The drive's dust (D144, roadmap F8): the puffs in the air, spawned at
    /// the positions and velocities the server publishes and drawn through
    /// the renderer's soft pass. The client owns the presentation — the rate,
    /// the drift, the fade — and none of it is a fact about the world.
    dust: crate::dust::Dust,
    last: f64,
    accumulator: f32,
    ready: bool,
    /// The id the server gave this client when it joined. Every request
    /// carries it; a client the server has never seen cannot change the
    /// world (D32).
    client: String,
    /// The newest edit revision this client has seen.
    revision: u64,
    /// The last time the client asked the server what had changed.
    last_poll: f64,
    /// `?edit=0` turns the edits off, so a proof capture cannot change the
    /// world it measures (D38).
    edits_enabled: bool,
    /// The blocks the hotbar offers, and which one is selected. The hotbar
    /// **is the pack** (D60): what a body can place is what its pack holds,
    /// so the slots are rebuilt from the server's own `/survival` answer and
    /// the client decides nothing.
    hotbar: Vec<(BlockId, String)>,
    selected: usize,
    /// The server's recipe table, fetched once at boot. The client draws
    /// what the pack can make of it; the server still decides (D60).
    crafts: String,
    /// The last thing the server said when it refused a craft.
    craft_refusal: String,
    /// What the crosshair is on, if anything.
    target: Option<Hit>,
    /// The last thing the server said when it refused an edit.
    last_refusal: String,
    /// The inputs in flight and what to do with the server's answer (D30).
    predictor: Predictor,
    /// Whether an `/input` request is on its way. One at a time: a second
    /// batch would race the first one's answer.
    input_in_flight: bool,
    /// How many input batches have been sent, for the HUD and the proofs.
    input_batches: usize,
    /// The last time the client asked the server what the horses were doing.
    last_entities: f64,
    /// The last time the client asked the server where the other players are.
    last_players: f64,
    /// The last thing the server said when it refused a mount or a dismount.
    mount_refusal: String,
    /// The last time the client asked the server for its own survival stats.
    last_survival: f64,
    /// This client's hunger, thirst, stamina and deaths, as the server
    /// published them. The client computes nothing (D30's rule applied to a
    /// body's needs): between polls the bars hold their last answer.
    survival: Option<serde_json::Value>,
    /// The last thing the server said when it refused a drink.
    drink_refusal: String,
    /// The last thing the server said when it refused a meal.
    eat_refusal: String,
    /// The last thing the server said when it refused a swing.
    hit_refusal: String,
    /// The client's ears. `None` until the sounds have loaded: a client with
    /// no sound is a client that has not finished starting, not a client
    /// with a broken audio graph.
    audio: Option<Rc<Audio>>,
    /// The server's block table, kept for the ear as well as the eye: which
    /// footstep a block gets is the server's `sound` field (D24).
    blocks: Vec<BlockDef>,
    /// The palette the last frame was drawn with. The sky follows the
    /// server's hour (D61); the palette is rebuilt only when the light it
    /// carries changes by a visible step, so the frame loop does not rebuild
    /// it sixty times a second.
    palette: Palette,
    palette_light: f32,
    /// How far the body has travelled since the last footstep, in blocks.
    stride: f32,
    /// How many footsteps have been played, which picks the next variant.
    steps: usize,
    /// Whether the body was on the ground last frame, so a landing can be
    /// heard as a landing.
    was_grounded: bool,
    /// How fast the body was falling last frame, so a landing is as loud as
    /// the fall was.
    fall_speed: f32,
    /// When each door last squeaked (D112): the squeak tracks the leaf's
    /// angular speed, and a cooldown keeps a long flap from ringing every
    /// frame of it.
    door_squeak_at: HashMap<u32, f64>,
    /// Where the town is, as the server published it. `None` in a country
    /// with no town, which is the negative control for the town's ambience.
    town: Option<[f32; 2]>,
    /// Where the town board stands, as the server published it (Phase 1c).
    /// `None` in a country with no town — the same negative control the
    /// ambience uses. The client decides nothing about where the board is
    /// (D24); it only tells the player where to walk.
    board_pos: Option<[f32; 2]>,
    /// The last answer the server gave for `GET /board`: the postings, the
    /// day, and where the board stands. The client keeps no board of its
    /// own (D30): between reads the last answer holds, and the page draws
    /// what the server said.
    board_answer: Option<serde_json::Value>,
    /// The last thing the server said when it refused to read the board or
    /// to take a posting. A refusal is shown, not swallowed.
    board_refusal: String,
    /// Where the store stands (Phase 2, F1), as the server published it:
    /// the client tells the player where to walk, and the server still
    /// measures the reach against where *it* says the player is (D32).
    /// `--no-town` publishes no store, the negative control the board uses.
    shop_pos: Option<[f32; 2]>,
    /// The last answer the server gave for `GET /shop`: the price list, the
    /// purse, the day, and where the store stands. The client keeps no shop
    /// of its own (D30): between reads the last answer holds, and the page
    /// draws what the server said — every price is the server's, and the
    /// purse is the pack's own coin count.
    shop_answer: Option<serde_json::Value>,
    /// The last thing the server said when it refused to read the store or
    /// to trade with it. A refusal is shown, not swallowed.
    shop_refusal: String,
    /// The modal's state (Phase 1b, unit 1): which panel is open. While a
    /// panel is open the body takes **no new input** — no look, no walk, no
    /// swing — but the world keeps running underneath it: the ticks still
    /// advance, the server's clock still moves, the chunks still stream.
    /// `docs/WESTERN-LAYER.md` § 2.1: "a modal that pauses input without
    /// pausing the world".
    ui: UiState,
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

    // The block table, so the ear knows what a footstep on a block sounds
    // like (D24). The hotbar is **not** built from it: the hotbar is the
    // pack (D60), rebuilt from the server's own `/survival` answer.
    let blocks_text = fetch_text("/blocks.json").await?;
    let blocks: Vec<BlockDef> = serde_json::from_str(&blocks_text)
        .map_err(|e| JsValue::from_str(&format!("the block table is not blocks: {e}")))?;
    // The recipe table, fetched once: the client draws what the pack can
    // make of it, and the server decides (D60).
    let crafts = fetch_text("/crafts").await?;

    // The join happens LAST, below: after the models and the sounds are in
    // hand, not before them (D83). A client the server has seen but that
    // has then gone quiet for five seconds is forgotten (D43), and the
    // silence between an early join and the first frame is exactly that
    // long — five models and every sound take longer to load and decode
    // than the server's memory of a client.

    let renderer =
        WebGl2Renderer::new(&canvas, &pixels, info.width as usize, info.height as usize)?;

    // The generated character models (D18, D24). The client poses and draws
    // them; it decides nothing about what a horse looks like.
    let horse_model: Model = serde_json::from_str(&fetch_text("/models/horse.json").await?)
        .map_err(|e| JsValue::from_str(&format!("the horse model is not JSON: {e}")))?;
    let rider_model: Model = serde_json::from_str(&fetch_text("/models/rider.json").await?)
        .map_err(|e| JsValue::from_str(&format!("the rider model is not JSON: {e}")))?;
    let townsman_model: Model =
        serde_json::from_str(&fetch_text("/models/townsman.json").await?)
            .map_err(|e| JsValue::from_str(&format!("the townsman model is not JSON: {e}")))?;
    let player_model: Model = serde_json::from_str(&fetch_text("/models/player.json").await?)
        .map_err(|e| JsValue::from_str(&format!("the player model is not JSON: {e}")))?;
    let animal_model: Model = serde_json::from_str(&fetch_text("/models/animal.json").await?)
        .map_err(|e| JsValue::from_str(&format!("the animal model is not JSON: {e}")))?;

    // The rigged GLB horse (D124): the same horse the box channel draws,
    // from the model the 3D pipeline built. It is optional on purpose — a
    // server that does not serve it leaves the client on the box channel,
    // and a client that cannot parse it says so instead of drawing nothing.
    let gltf_horse = match fetch_bytes("/models/horse/horse-rigged.glb").await {
        Ok(bytes) => match crate::gltf::GltfModel::parse(&bytes) {
            Ok(model) => Some(model),
            Err(why) => {
                return Err(JsValue::from_str(&format!(
                    "the rigged horse is not a GLB this client reads: {why}"
                )))
            }
        },
        Err(_) => None,
    };

    // The rigged GLB rider (D126): the seated figure the 3D pipeline built,
    // drawn on every horse this client does not ride itself. Optional the
    // same way the horse is — a server without it leaves the box rider —
    // and a client that cannot parse it says so instead of drawing nothing.
    let gltf_rider = match fetch_bytes("/models/rider/rider-rigged.glb").await {
        Ok(bytes) => match crate::gltf::GltfModel::parse(&bytes) {
            Ok(model) => Some(model),
            Err(why) => {
                return Err(JsValue::from_str(&format!(
                    "the rigged rider is not a GLB this client reads: {why}"
                )))
            }
        },
        Err(_) => None,
    };

    // The rigged GLB townsman (D128): the standing figure the 3D pipeline
    // built, drawn on the server's NPC. Optional the same way the horse and
    // the rider are — a server without it leaves the box townsman — and a
    // client that cannot parse it says so instead of drawing nothing.
    let gltf_townsman = match fetch_bytes("/models/townsman/townsman-rigged.glb").await {
        Ok(bytes) => match crate::gltf::GltfModel::parse(&bytes) {
            Ok(model) => Some(model),
            Err(why) => {
                return Err(JsValue::from_str(&format!(
                    "the rigged townsman is not a GLB this client reads: {why}"
                )))
            }
        },
        Err(_) => None,
    };

    // The rigged GLB revolver (D140): the single-action the 3D pipeline
    // built in holstered orientation, composited onto the townsman's hip at
    // his own yaw. Optional the same way the cast's are — a server without it
    // leaves its figures unarmed — and a client that cannot parse it says so
    // instead of drawing nothing.
    let gltf_revolver = match fetch_bytes("/models/revolver/revolver-rigged.glb").await {
        Ok(bytes) => match crate::gltf::GltfModel::parse(&bytes) {
            Ok(model) => Some(model),
            Err(why) => {
                return Err(JsValue::from_str(&format!(
                    "the revolver is not a GLB this client reads: {why}"
                )))
            }
        },
        Err(_) => None,
    };

    // The ranching kit (D143, roadmap F7): the branding iron that rides the
    // townsman's hand, the cattleman's hat that rides his head, and the four
    // brand decals that ride the herd's flanks at the server's published
    // brand. Optional the same way the cast's are — a server without them
    // leaves its figures unarmed, unhatted and its herd unbranded — and a
    // client that cannot parse one says so instead of drawing nothing.
    async fn fetch_glb(path: &str, what: &str) -> Result<Option<crate::gltf::GltfModel>, JsValue> {
        match fetch_bytes(path).await {
            Ok(bytes) => match crate::gltf::GltfModel::parse(&bytes) {
                Ok(model) => Ok(Some(model)),
                Err(why) => Err(JsValue::from_str(&format!(
                    "the {what} is not a GLB this client reads: {why}"
                ))),
            },
            Err(_) => Ok(None),
        }
    }
    let gltf_iron = fetch_glb(
        "/models/branding-iron/branding-iron-rigged.glb",
        "branding iron",
    )
    .await?;
    let gltf_hat = fetch_glb(
        "/models/cattleman-hat/cattleman-hat-rigged.glb",
        "cattleman's hat",
    )
    .await?;
    // The brands keep their indices: brand 1 is the bar whether or not the
    // server had a ring, or a cross. A partial fetch leaves a gap, and a gap
    // wears no brand — it does not shift the herd's brands along.
    let mut gltf_brands: Vec<Option<crate::gltf::GltfModel>> = Vec::new();
    for (path, what) in [
        ("/models/brand-ring/brand-ring-rigged.glb", "ring brand"),
        ("/models/brand-bar/brand-bar-rigged.glb", "bar brand"),
        ("/models/brand-star/brand-star-rigged.glb", "star brand"),
        ("/models/brand-cross/brand-cross-rigged.glb", "cross brand"),
    ] {
        gltf_brands.push(fetch_glb(path, what).await?);
    }

    // The rigged GLB herd ox (D130): the longhorn the 3D pipeline built,
    // drawn on every body the server publishes at /animals. Optional the same
    // way the horse, the rider and the townsman are — a server without it
    // leaves the box animal — and a client that cannot parse it says so
    // instead of drawing nothing.
    let gltf_animal = match fetch_bytes("/models/animal/animal-rigged.glb").await {
        Ok(bytes) => match crate::gltf::GltfModel::parse(&bytes) {
            Ok(model) => Some(model),
            Err(why) => {
                return Err(JsValue::from_str(&format!(
                    "the rigged herd ox is not a GLB this client reads: {why}"
                )))
            }
        },
        Err(_) => None,
    };

    // The rigged GLB cattle dog (D144, roadmap F8): the herding dog the 3D
    // pipeline built, drawn on every body the server publishes at /dogs.
    // Optional the same way the cast's are — a server without it leaves the
    // drive without its dog — and a client that cannot parse it says so
    // instead of drawing nothing.
    let gltf_dog = match fetch_bytes("/models/cattle-dog/cattle-dog-rigged.glb").await {
        Ok(bytes) => match crate::gltf::GltfModel::parse(&bytes) {
            Ok(model) => Some(model),
            Err(why) => {
                return Err(JsValue::from_str(&format!(
                    "the rigged cattle dog is not a GLB this client reads: {why}"
                )))
            }
        },
        Err(_) => None,
    };

    // The rigged GLB saloon door leaf (D142, roadmap F6): the batwing leaf
    // the 3D pipeline built in its closed orientation with the pin at the
    // model origin, composited at the server's published hinge and angle.
    // Optional the same way the cast's are — a server without it leaves the
    // doors undrawn — and a client that cannot parse it says so instead of
    // drawing nothing.
    // The rigged GLB claim stake (D145, roadmap F9): the surveyor's post the
    // 3D pipeline built, drawn at every stake the server publishes. Optional
    // the same way the cast's are — a server without it leaves the plat
    // unstaked — and a client that cannot parse it says so instead of drawing
    // nothing.
    // The rigged GLB surveyor's theodolite (D146, roadmap F9): the instrument
    // on its tripod the 3D pipeline built, drawn at the station the server
    // published. Optional the same way the cast's are.
    let gltf_station =
        match fetch_bytes("/models/survey-theodolite/survey-theodolite-rigged.glb").await {
            Ok(bytes) => match crate::gltf::GltfModel::parse(&bytes) {
                Ok(model) => Some(model),
                Err(why) => {
                    return Err(JsValue::from_str(&format!(
                        "the surveyor's theodolite is not a GLB this client reads: {why}"
                    )))
                }
            },
            Err(_) => None,
        };

    // The rigged GLB telegraph sounder (D147, roadmap F11): the instrument the
    // town's wire lands on, drawn where the server put it at the foot of the
    // line. Optional the same way the cast's are — a server without it leaves
    // the country with no instrument — and a client that cannot parse it says
    // so instead of drawing nothing.
    let gltf_sounder =
        match fetch_bytes("/models/telegraph-sounder/telegraph-sounder-rigged.glb").await {
            Ok(bytes) => match crate::gltf::GltfModel::parse(&bytes) {
                Ok(model) => Some(model),
                Err(why) => {
                    return Err(JsValue::from_str(&format!(
                        "the telegraph sounder is not a GLB this client reads: {why}"
                    )))
                }
            },
            Err(_) => None,
        };

    let gltf_stake = match fetch_bytes("/models/claim-stake/claim-stake-rigged.glb").await {
        Ok(bytes) => match crate::gltf::GltfModel::parse(&bytes) {
            Ok(model) => Some(model),
            Err(why) => {
                return Err(JsValue::from_str(&format!(
                    "the claim stake is not a GLB this client reads: {why}"
                )))
            }
        },
        Err(_) => None,
    };

    let gltf_door = match fetch_bytes("/models/saloon-door/saloon-door-rigged.glb").await {
        Ok(bytes) => match crate::gltf::GltfModel::parse(&bytes) {
            Ok(model) => Some(model),
            Err(why) => {
                return Err(JsValue::from_str(&format!(
                    "the saloon door is not a GLB this client reads: {why}"
                )))
            }
        },
        Err(_) => None,
    };

    // The sounds. They are fetched and decoded before the first frame, so a
    // game that starts silently because a file 404'd says so instead.
    let audio = Audio::new()?;
    audio.load().await?;
    let audio = Rc::new(audio);

    // Join: the server says who this client is and where it stands. This is
    // the last thing the boot does, so the client is on the server's books
    // a frame before it first speaks (D83).
    //
    // The join may carry the player's name (Phase 2, F1): the token the
    // browser keeps between visits, so the purse and the goods survive a
    // server restart. The server owns the book — this is a name on it,
    // never a claim on what it holds. A browser that will not keep one (a
    // proof, an incognito window) joins ephemeral: a session with a pack
    // that dies with it, exactly as every proof before F1 joined.
    let join_body = match player_id() {
        Some(pid) => serde_json::json!({ "player": pid }).to_string(),
        None => "{}".to_string(),
    };
    let joined = post_json("/join", &join_body).await?;
    let joined = match joined {
        Ok(bytes) => bytes,
        Err(why) => {
            return Err(JsValue::from_str(&format!(
                "the server refused the join: {why}"
            )))
        }
    };
    let joined: serde_json::Value = serde_json::from_slice(&joined)
        .map_err(|e| JsValue::from_str(&format!("the join answer is not JSON: {e}")))?;
    let client = joined
        .get("client")
        .and_then(|c| c.as_str())
        .ok_or("the join answer has no client id")?
        .to_string();
    let position = joined
        .get("position")
        .and_then(|p| p.as_array())
        .ok_or("the join answer has no position")?;
    let spawn = [
        position[0].as_f64().unwrap_or(0.0) as f32,
        position[1].as_f64().unwrap_or(0.0) as f32,
        position[2].as_f64().unwrap_or(0.0) as f32,
    ];

    let mut game = Game::new(manifest);
    game.set_models(horse_model, rider_model);
    if let Some(glb) = gltf_horse {
        game.set_gltf_horse(glb);
    }
    if let Some(glb) = gltf_rider {
        game.set_gltf_rider(glb);
    }
    game.set_townsman(townsman_model);
    if let Some(glb) = gltf_townsman {
        game.set_gltf_townsman(glb);
    }
    if let Some(glb) = gltf_revolver {
        game.set_gltf_revolver(glb);
    }
    if let Some(glb) = gltf_iron {
        game.set_gltf_iron(glb);
    }
    if let Some(glb) = gltf_hat {
        game.set_gltf_hat(glb);
    }
    if gltf_brands.iter().any(|b| b.is_some()) {
        game.set_gltf_brands(gltf_brands);
    }
    game.set_player_model(player_model);
    game.set_animal_model(animal_model);
    if let Some(glb) = gltf_animal {
        game.set_gltf_animal(glb);
    }
    if let Some(glb) = gltf_dog {
        game.set_gltf_dog(glb);
    }
    if let Some(glb) = gltf_door {
        game.set_gltf_door(glb);
    }
    if let Some(glb) = gltf_stake {
        game.set_gltf_stake(glb);
    }
    if let Some(glb) = gltf_station {
        game.set_gltf_station(glb);
    }
    if let Some(glb) = gltf_sounder {
        game.set_gltf_sounder(glb);
    }
    game.client = client.clone();
    game.teleport(spawn);
    // The ease the page asked for, read again as the client boots (D148):
    // the page applies `?ease=0` before the client exists, and a fast
    // machine must not draw a frame of smooth town before the control takes
    // hold.
    game.body_ease = EASE_WANTED.load(std::sync::atomic::Ordering::Relaxed);

    let input = Rc::new(RefCell::new(Input::new()));
    attach(input.clone(), canvas.clone());

    let app = Rc::new(RefCell::new(App {
        game,
        renderer,
        input,
        dust: crate::dust::Dust::new(),
        last: performance.now(),
        accumulator: 0.0,
        palette: Palette::default(),
        palette_light: 1.0,
        ready: true,
        client,
        revision: 0,
        last_poll: 0.0,
        edits_enabled: EDITS_WANTED.load(std::sync::atomic::Ordering::Relaxed),
        hotbar: Vec::new(),
        selected: 0,
        crafts,
        craft_refusal: String::new(),
        target: None,
        last_refusal: String::new(),
        predictor: {
            let mut predictor = Predictor::new();
            predictor.reconcile = RECONCILE_WANTED.load(std::sync::atomic::Ordering::Relaxed);
            predictor
        },
        input_in_flight: false,
        input_batches: 0,
        last_entities: 0.0,
        last_players: 0.0,
        mount_refusal: String::new(),
        last_survival: 0.0,
        survival: None,
        drink_refusal: String::new(),
        eat_refusal: String::new(),
        hit_refusal: String::new(),
        audio: Some(audio),
        blocks,
        stride: 0.0,
        steps: 0,
        was_grounded: true,
        fall_speed: 0.0,
        door_squeak_at: HashMap::new(),
        town: None,
        board_pos: None,
        board_answer: None,
        board_refusal: String::new(),
        shop_pos: None,
        shop_answer: None,
        shop_refusal: String::new(),
        ui: UiState::new(),
    }));
    APP.with(|slot| *slot.borrow_mut() = Some(app.clone()));

    // The frame loop: requestAnimationFrame hands us a timestamp, we advance
    // the body in fixed ticks, mesh what arrived, and draw.
    let loop_cell: FrameLoop = Rc::new(RefCell::new(None));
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
    // The cell itself, kept for the calls that hand it to an async task: the
    // `RefMut` below is a borrow of it, not the thing.
    let cell = app.clone();
    let mut app = app.borrow_mut();
    let dt = ((now - app.last) / 1000.0).clamp(0.0, 0.1) as f32;
    app.last = now;
    app.game.record_frame(dt * 1000.0);

    // Look: the mouse turns the head, and the head is what the body faces.
    // `take` also hands back the keys pressed since the last frame. Reading
    // them again later would read an empty list — `take` has already emptied
    // it — so the hotbar's number keys would silently do nothing.
    let (dx, dy, pressed) = app.input.borrow_mut().take();
    // The modal gate (Phase 1b): while a panel is open the body takes no
    // new input at all. The world underneath keeps running — the ticks below
    // still advance, the clock still moves, the frame still draws — only the
    // body's ears are covered.
    let modal = app.ui.modal();
    let (dx, dy, pressed) = if modal {
        (0.0, 0.0, Vec::new())
    } else {
        (dx, dy, pressed)
    };
    let sensitivity = app.input.borrow().sensitivity;
    app.game.yaw -= dx * sensitivity;
    app.game.pitch = (app.game.pitch - dy * sensitivity).clamp(-1.55, 1.55);

    // The body advances in fixed ticks, the same tick the server uses, so the
    // prediction and the authority agree.
    app.accumulator += dt;
    let (forward, strafe) = if modal {
        (0.0, 0.0)
    } else {
        app.input.borrow().axes()
    };
    let jump = !modal && app.input.borrow().jump();
    let sprint = !modal && app.input.borrow().sprint();
    let mut ticks = 0;
    // A body with no ground under it would fall through the world, and the
    // server would then have to drag it back: the client waits for the chunk
    // it is standing on (D33).
    if app.game.has_ground() {
        while app.accumulator >= TICK && ticks < 8 {
            let input = PlayerInput {
                forward,
                strafe,
                jump,
                sprint,
                yaw: app.game.yaw,
            };
            let state = app.game.tick(&input);
            // Every tick is an input the server has not seen yet, and the
            // answer the client predicted for it (D30).
            app.predictor.record(input, state);
            app.accumulator -= TICK;
            ticks += 1;
        }
    } else {
        app.accumulator = 0.0;
    }

    // The inputs go to the server, one batch in flight at a time. The server
    // consumes them on its own clock and answers with where the player is and
    // which input that answer is about (D30).
    if !app.input_in_flight && app.predictor.pending_len() > 0 {
        let pending = app.predictor.pending();
        let body = serde_json::json!({
            "client": app.client,
            "inputs": pending.iter().map(|sent| serde_json::json!({
                "seq": sent.seq,
                "forward": sent.input.forward,
                "strafe": sent.input.strafe,
                "jump": sent.input.jump,
                "sprint": sent.input.sprint,
                "yaw": sent.input.yaw,
            })).collect::<Vec<_>>(),
        })
        .to_string();
        app.input_in_flight = true;
        app.input_batches += 1;
        let app_for_input = APP.with(|slot| slot.borrow().clone());
        spawn_local(async move {
            let Some(app) = app_for_input else {
                return;
            };
            match post_json("/input", &body).await {
                Ok(Ok(bytes)) => {
                    let Ok(answer) = serde_json::from_slice::<serde_json::Value>(&bytes) else {
                        app.borrow_mut().input_in_flight = false;
                        return;
                    };
                    let position = answer
                        .get("position")
                        .and_then(|p| p.as_array())
                        .map(|p| {
                            [
                                p.first().and_then(|v| v.as_f64()).unwrap_or(0.0) as f32,
                                p.get(1).and_then(|v| v.as_f64()).unwrap_or(0.0) as f32,
                                p.get(2).and_then(|v| v.as_f64()).unwrap_or(0.0) as f32,
                            ]
                        })
                        .unwrap_or([0.0; 3]);
                    let velocity = answer
                        .get("velocity")
                        .and_then(|v| v.as_array())
                        .map(|v| {
                            [
                                v.first().and_then(|x| x.as_f64()).unwrap_or(0.0) as f32,
                                v.get(1).and_then(|x| x.as_f64()).unwrap_or(0.0) as f32,
                                v.get(2).and_then(|x| x.as_f64()).unwrap_or(0.0) as f32,
                            ]
                        })
                        .unwrap_or([0.0; 3]);
                    let mounted = answer
                        .get("mounted")
                        .and_then(|m| m.as_u64())
                        .map(|m| m as u32);
                    let answer = Answer {
                        seq: answer.get("seq").and_then(|s| s.as_u64()),
                        position,
                        velocity,
                        grounded: answer
                            .get("grounded")
                            .and_then(|g| g.as_bool())
                            .unwrap_or(false),
                    };
                    let mut app = app.borrow_mut();
                    // One deref of the `RefMut`, so the two field borrows are
                    // disjoint rather than two overlapping borrows of the
                    // cell.
                    let app: &mut App = &mut app;
                    // The server says which body this client has. A client
                    // that mounted or dismounted by any other route — a
                    // second tab on the same id, a refused request it
                    // misread — is put right here, before the correction,
                    // because a correction applied to the wrong body shape
                    // is a correction to the wrong place.
                    if mounted != app.game.mounted {
                        app.game.set_mounted(mounted);
                    }
                    if let Some(plan) = app.predictor.plan(&answer) {
                        app.game.reconcile(&mut app.predictor, &plan);
                    }
                    app.input_in_flight = false;
                }
                Ok(Err(why)) => {
                    // The server refused: its inputs go back, so the two
                    // simulations are not left permanently apart.
                    let mut app = app.borrow_mut();
                    app.predictor.requeue(&pending);
                    app.input_in_flight = false;
                    web_sys::console::warn_1(&JsValue::from_str(&format!(
                        "the server refused the inputs: {why}"
                    )));
                }
                Err(e) => {
                    let mut app = app.borrow_mut();
                    app.predictor.requeue(&pending);
                    app.input_in_flight = false;
                    web_sys::console::warn_1(&JsValue::from_str(&format!(
                        "the inputs did not reach the server: {e:?}"
                    )));
                }
            }
        });
    }

    // The body's ears. Every sound here is a consequence of something the
    // server's world did — where the body is, what it stands on, how fast it
    // is going — and none of it is decided by a timer of the client's own.
    if let Some(audio) = app.audio.clone() {
        // A browser will not start audio until the player has done
        // something; the first key or click is that something.
        if !pressed.is_empty() || !app.input.borrow().locked {
            audio.resume();
        }
        let state = app.game.sim.state();
        let p = state.position;
        let speed =
            (state.velocity[0] * state.velocity[0] + state.velocity[2] * state.velocity[2]).sqrt();
        let riding = app.game.mounted.is_some();
        // The block under the feet: what a footstep is made of.
        let under = app.game.store.block(
            p[0].floor() as i32,
            (p[1] - 0.1).floor() as i32,
            p[2].floor() as i32,
        );
        let family = family_at(&app.blocks, under);
        if state.grounded {
            app.stride += speed * dt;
            let stride = if riding { HOOF_STRIDE } else { STEP_STRIDE };
            if app.stride >= stride && speed > 0.5 {
                app.stride = 0.0;
                let name = if riding {
                    hoof_name(app.steps)
                } else {
                    step_name(family, app.steps)
                };
                app.steps += 1;
                audio.play(&name, if riding { 0.5 } else { 0.35 });
            }
            // A landing: the body was in the air and now it is not. The
            // louder the fall, the louder the thud.
            if !app.was_grounded && app.fall_speed > 2.0 {
                let gain = (app.fall_speed / 14.0).clamp(0.15, 0.7);
                audio.play("land", gain);
            }
        }
        app.was_grounded = state.grounded;
        app.fall_speed = -state.velocity[1];

        // The beds: the wind by altitude, the town by how far away it is.
        audio.start_bed("wind", wind_gain(p[1]));
        audio.set_bed_gain("wind", wind_gain(p[1]));
        let town = match app.town {
            Some([x, z]) => {
                let d = ((p[0] - x) * (p[0] - x) + (p[2] - z) * (p[2] - z)).sqrt();
                town_gain(d)
            }
            None => 0.0,
        };
        audio.start_bed("town", town);
        audio.set_bed_gain("town", town);

        // The saloon's doors (D112): the squeak tracks the leaf's angular
        // speed — a door nudged open is a quiet creak, one shoved through is
        // a proper flap — and the cooldown keeps a long flap from ringing
        // every frame of it. The server owns the angle; the ear reads it.
        let squeaks: Vec<(u32, [f32; 3], f32)> = app
            .game
            .doors
            .iter()
            .filter(|d| d.vel.abs() > SQUEAK_SPEED)
            .filter(|d| {
                app.door_squeak_at
                    .get(&d.id)
                    .map(|t| now - *t > SQUEAK_COOLDOWN)
                    .unwrap_or(true)
            })
            .map(|d| (d.id, d.hinge, (d.vel.abs() * SQUEAK_GAIN).clamp(0.08, 0.4)))
            .collect();
        for (id, hinge, gain) in squeaks {
            app.door_squeak_at.insert(id, now);
            play_at(&app, "door_squeak", gain, hinge);
        }
    }

    // The camera catches up with a body the server moved.
    app.predictor.decay(dt);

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

    // The crosshair: what block is the camera looking at, and which face of
    // it? A pure function of the world the client was sent (D32).
    let eye = app.game.eye();
    let forward = app.game.forward();
    let target = ray_cast(&app.game.store, eye, forward, REACH);

    // The hotbar: number keys and the wheel choose a block.
    let (clicks, wheel) = app.input.borrow_mut().take_clicks();
    // ...and while a panel is open, clicks and wheel belong to the panel,
    // not to the world (the lock is released when it opens, so this is the
    // belt to the DOM's braces).
    let (clicks, wheel) = if modal {
        (Vec::new(), 0.0)
    } else {
        (clicks, wheel)
    };
    // `E` is the hand (roadmap F29): it does whatever the server's own
    // publications say is in reach — get off the horse this client rides,
    // read the board, trade at the store, or ride the nearest free horse.
    // The server still decides every one of them (D30/D32): the guess is
    // built only from what the server published, the board and the store
    // open only on the yes, and a client cannot put itself on a horse
    // across the country.
    // The body is built under the borrow this frame already holds; only the
    // sending is handed to a task. Borrowing the cell again here would be a
    // second borrow of a cell that is already mutably borrowed, and the
    // client would panic on the key press.
    if pressed.iter().any(|code| code == "KeyE") {
        match app.game.use_action() {
            Some(UseAction::Dismount) => {
                let body = dismount_request(&app);
                spawn_dismount(&cell, body);
            }
            Some(UseAction::Board) => {
                spawn_open_board(&cell, app.client.clone());
            }
            Some(UseAction::Shop(_)) => {
                spawn_open_shop(&cell, app.client.clone());
            }
            Some(UseAction::Ride) => {
                if let Some(body) = mount_request(&app) {
                    spawn_mount(&cell, body);
                }
            }
            None => {}
        }
    }
    // `R` is the waterside: it asks the server to drink. The server decides
    // (D32's rule a fifth time): it measures the water in reach of where *it*
    // says this player is, and refuses if there is none.
    if pressed.iter().any(|code| code == "KeyR") {
        // The body is built from the borrow this frame already holds: a
        // second synchronous borrow of the cell would trap the frame — the
        // same rule the mount path follows by borrowing only inside its
        // async task.
        spawn_drink(
            &cell,
            serde_json::json!({ "client": app.client }).to_string(),
        );
    }
    // `F` is the meal: it asks the server to eat one of whatever food is in
    // the pack. The server decides (D32's rule a sixth time): the pack is a
    // server-owned fact, and a body cannot eat what it does not carry.
    if pressed.iter().any(|code| code == "KeyF") {
        spawn_eat(
            &cell,
            serde_json::json!({ "client": app.client }).to_string(),
        );
    }

    if !app.hotbar.is_empty() {
        for code in &pressed {
            if let Some(digit) = code.strip_prefix("Digit") {
                if let Ok(n) = digit.parse::<usize>() {
                    if n >= 1 && n <= app.hotbar.len() {
                        app.selected = n - 1;
                    }
                }
            }
        }
        if wheel > 0.0 {
            app.selected = (app.selected + 1) % app.hotbar.len();
        } else if wheel < 0.0 {
            app.selected = (app.selected + app.hotbar.len() - 1) % app.hotbar.len();
        }
    }

    // Left click is the swing when an animal is within reach of the hand, and
    // the block edit otherwise. Which one it *is* is the server's decision
    // (D30): the client only guesses, from the animals the server published,
    // whether a swing is worth asking for — and the server measures the reach
    // against where it says the player is, and refuses if nothing is there.
    let swing = !app.game.animals.is_empty()
        && app
            .game
            .nearest_animal()
            .map(|(_, d)| d <= HIT_REACH_GUESS)
            .unwrap_or(false);
    // The edits: the client asks, the server decides (D32).
    if app.edits_enabled && app.input.borrow().locked {
        for button in clicks {
            if button == 0 && swing {
                spawn_hit(
                    &cell,
                    serde_json::json!({ "client": app.client }).to_string(),
                );
                continue;
            }
            let Some(hit) = target else {
                continue;
            };
            let (x, y, z, block) = if button == 0 {
                (hit.block[0], hit.block[1], hit.block[2], 0u16)
            } else if button == 2 {
                let Some((id, _)) = app.hotbar.get(app.selected).cloned() else {
                    continue;
                };
                (hit.place[0], hit.place[1], hit.place[2], id)
            } else {
                continue;
            };
            // The sound the edit will make, decided from the block it
            // touches — but played only if the server agrees (D32).
            let sound = {
                let id = if button == 0 {
                    app.game.store.block(x, y, z)
                } else {
                    block
                };
                let family = family_at(&app.blocks, id);
                if button == 0 {
                    format!("break_{family}")
                } else {
                    format!("place_{family}")
                }
            };
            let body = serde_json::json!({
                "client": app.client,
                "x": x,
                "y": y,
                "z": z,
                "block": block,
            })
            .to_string();
            let app_for_edit = APP.with(|slot| slot.borrow().clone());
            spawn_local(async move {
                let Some(app) = app_for_edit else {
                    return;
                };
                match post_json("/edit", &body).await {
                    Ok(Ok(bytes)) => match Chunk::decode(&bytes) {
                        Ok(chunk) => {
                            let mut app = app.borrow_mut();
                            app.game.on_chunk_changed(chunk);
                            // The sound is made at the block it touched, so
                            // it is heard from there (D65) — not from the
                            // middle of the head.
                            play_at(
                                &app,
                                &sound,
                                0.6,
                                [x as f32 + 0.5, y as f32 + 0.5, z as f32 + 0.5],
                            );
                        }
                        Err(e) => {
                            web_sys::console::error_1(&JsValue::from_str(&format!(
                                "the changed chunk did not decode: {e}"
                            )));
                        }
                    },
                    Ok(Err(why)) => {
                        app.borrow_mut().last_refusal = why;
                    }
                    Err(e) => {
                        web_sys::console::error_1(&JsValue::from_str(&format!(
                            "the edit did not reach the server: {e:?}"
                        )));
                    }
                }
            });
        }
    }
    app.target = target;

    // What has changed since the revision this client has seen? The usual
    // answer is an empty list, so asking on a timer costs nothing (D32).
    if now - app.last_poll > 1000.0 {
        app.last_poll = now;
        let since = app.revision;
        let client = app.client.clone();
        let app_for_poll = APP.with(|slot| slot.borrow().clone());
        spawn_local(async move {
            let Some(app) = app_for_poll else {
                return;
            };
            let url = format!("/edits?since={since}&client={client}");
            let Ok(text) = fetch_text(&url).await else {
                return;
            };
            let Ok(answer) = serde_json::from_str::<serde_json::Value>(&text) else {
                return;
            };
            let revision = answer
                .get("revision")
                .and_then(|r| r.as_u64())
                .unwrap_or(since);
            let mut chunks: Vec<(i32, i32)> = Vec::new();
            if let Some(list) = answer.get("edits").and_then(|e| e.as_array()) {
                for edit in list {
                    let x = edit.get("x").and_then(|v| v.as_i64()).unwrap_or(0) as i32;
                    let z = edit.get("z").and_then(|v| v.as_i64()).unwrap_or(0) as i32;
                    let key = (x.div_euclid(16), z.div_euclid(16));
                    if !chunks.contains(&key) {
                        chunks.push(key);
                    }
                }
            }
            {
                let mut app = app.borrow_mut();
                app.revision = app.revision.max(revision);
            }
            // The chunk is re-fetched rather than patched: a chunk that
            // arrives is by definition the newest one (D32).
            for key in chunks {
                let url = format!("/chunk.bin?x={}&z={}", key.0, key.1);
                if let Ok(bytes) = fetch_bytes(&url).await {
                    if let Ok(chunk) = Chunk::decode(&bytes) {
                        let mut app = app.borrow_mut();
                        if app.game.store.get(key.0, key.1).is_some() {
                            app.game.on_chunk_changed(chunk);
                        }
                    }
                }
            }
        });
    }

    // Mesh what arrived, a couple of chunks a frame (D33).
    for (key, mesh) in app.game.mesh_jobs(MESH_BUDGET) {
        app.renderer.upload(key, &mesh);
    }

    // What are the horses doing? The server owns them (D30), so this is a
    // question, not a decision. It is asked four times a second: a horse
    // standing at a rail does not move, and one being ridden by somebody
    // else is corrected by the same reconciliation this client's own body
    // gets.
    if now - app.last_entities > 250.0 {
        app.last_entities = now;
        let app_for_entities = APP.with(|slot| slot.borrow().clone());
        spawn_local(async move {
            let Some(app) = app_for_entities else {
                return;
            };
            let Ok(text) = fetch_text("/entities").await else {
                return;
            };
            let Ok(answer) = serde_json::from_str::<serde_json::Value>(&text) else {
                return;
            };
            let list = answer
                .get("horses")
                .and_then(|h| h.as_array())
                .cloned()
                .unwrap_or_default();
            let vec3 = |v: Option<&serde_json::Value>| {
                v.and_then(|v| v.as_array()).map(|a| {
                    [
                        a.first().and_then(|x| x.as_f64()).unwrap_or(0.0) as f32,
                        a.get(1).and_then(|x| x.as_f64()).unwrap_or(0.0) as f32,
                        a.get(2).and_then(|x| x.as_f64()).unwrap_or(0.0) as f32,
                    ]
                })
            };
            let entities: Vec<HorseEntity> = list
                .iter()
                .filter_map(|h| {
                    Some(HorseEntity {
                        id: h.get("id")?.as_u64()? as u32,
                        position: vec3(h.get("position"))?,
                        yaw: h.get("yaw").and_then(|y| y.as_f64()).unwrap_or(0.0) as f32,
                        velocity: vec3(h.get("velocity")).unwrap_or([0.0; 3]),
                        distance: h.get("distance").and_then(|d| d.as_f64()).unwrap_or(0.0) as f32,
                        rider: h
                            .get("rider")
                            .and_then(|r| r.as_str())
                            .map(|r| r.to_string()),
                        // The drawn place starts at the publication (D148);
                        // `set_entities` carries it between publications.
                        drawn: vec3(h.get("position")).unwrap_or([0.0; 3]),
                        age: 0.0,
                    })
                })
                .collect();
            // The townsmen, and the clock their day is scheduled against.
            let npc_list = answer
                .get("npcs")
                .and_then(|n| n.as_array())
                .cloned()
                .unwrap_or_default();
            let npcs: Vec<NpcEntity> = npc_list
                .iter()
                .filter_map(|n| {
                    Some(NpcEntity {
                        id: n.get("id")?.as_u64()? as u32,
                        position: vec3(n.get("position"))?,
                        yaw: n.get("yaw").and_then(|y| y.as_f64()).unwrap_or(0.0) as f32,
                        velocity: vec3(n.get("velocity")).unwrap_or([0.0; 3]),
                        distance: n.get("distance").and_then(|d| d.as_f64()).unwrap_or(0.0) as f32,
                        stop: n
                            .get("stop")
                            .and_then(|s| s.as_str())
                            .unwrap_or("")
                            .to_string(),
                        walking: n.get("walking").and_then(|w| w.as_bool()).unwrap_or(false),
                        hour: n.get("hour").and_then(|h| h.as_f64()).unwrap_or(0.0) as f32,
                        // The drawn place starts at the publication (D148);
                        // `set_world_state` carries it between publications.
                        drawn: vec3(n.get("position")).unwrap_or([0.0; 3]),
                        age: 0.0,
                    })
                })
                .collect();
            let clock = answer
                .get("clock")
                .map(|c| WorldClock {
                    hour: c.get("hour").and_then(|h| h.as_f64()).unwrap_or(0.0) as f32,
                    label: c
                        .get("label")
                        .and_then(|l| l.as_str())
                        .unwrap_or("")
                        .to_string(),
                    night: c.get("night").and_then(|n| n.as_bool()).unwrap_or(false),
                    light: c.get("light").and_then(|l| l.as_f64()).unwrap_or(1.0) as f32,
                })
                .unwrap_or_default();
            let town = answer
                .get("town")
                .and_then(|t| Some([t.get("x")?.as_f64()? as f32, t.get("z")?.as_f64()? as f32]));
            // Where the board stands (Phase 1c), published with the town:
            // the client tells the player where to walk, and the server
            // still decides whether they may read it (D32). `--no-town`
            // publishes no board, the same negative control the town's
            // ambience uses.
            let board = answer
                .get("board")
                .and_then(|b| Some([b.get("x")?.as_f64()? as f32, b.get("z")?.as_f64()? as f32]));
            // Where the store stands (Phase 2, F1), published with the
            // town: the client tells the player where to walk, and the
            // server still decides whether they may trade (D32).
            let shop = answer
                .get("shop")
                .and_then(|b| Some([b.get("x")?.as_f64()? as f32, b.get("z")?.as_f64()? as f32]));
            // What E can open and how far it reaches (roadmap F29): the
            // usable places the server publishes — the board's face and
            // the store's counter — each with the reach its own endpoint
            // measures. The client prompts from them; whether the panel
            // opens is the server's decision (D30/D32). `--no-town`
            // publishes no usable places, and this client prompts for
            // none of them.
            let usable_list = answer
                .get("usable")
                .and_then(|u| u.as_array())
                .cloned()
                .unwrap_or_default();
            let usable: Vec<UsableEntity> = usable_list
                .iter()
                .filter_map(|u| {
                    Some(UsableEntity {
                        kind: u.get("kind")?.as_str()?.to_string(),
                        position: [u.get("x")?.as_f64()? as f32, u.get("z")?.as_f64()? as f32],
                        radius: u.get("radius").and_then(|r| r.as_f64()).unwrap_or(0.0) as f32,
                        name: u
                            .get("name")
                            .and_then(|n| n.as_str())
                            .map(|n| n.to_string()),
                    })
                })
                .collect();
            let mount_reach = answer
                .get("mount_reach")
                .and_then(|m| m.as_f64())
                .unwrap_or(0.0) as f32;
            // The herd: bodies the server owns (D30), published like every
            // other body. A country with no herd publishes an empty list, and
            // the client draws no animals — which is the negative control
            // (D38), not a missing feature.
            let animal_list = answer
                .get("animals")
                .and_then(|a| a.as_array())
                .cloned()
                .unwrap_or_default();
            let animals: Vec<AnimalEntity> = animal_list
                .iter()
                .filter_map(|a| {
                    Some(AnimalEntity {
                        id: a.get("id")?.as_u64()? as u32,
                        position: vec3(a.get("position"))?,
                        yaw: a.get("yaw").and_then(|y| y.as_f64()).unwrap_or(0.0) as f32,
                        velocity: vec3(a.get("velocity")).unwrap_or([0.0; 3]),
                        distance: a.get("distance").and_then(|d| d.as_f64()).unwrap_or(0.0) as f32,
                        // The brand (D143): the server owns it, the client
                        // draws the one it is told. An animal published
                        // without a brand wears brand 0 — the ring — which is
                        // a server that has not caught up with F7, not a
                        // client that invented one.
                        brand: a.get("brand").and_then(|b| b.as_u64()).unwrap_or(0) as u32,
                        // The drawn place starts at the publication (D148);
                        // `set_animals` carries it between publications.
                        drawn: vec3(a.get("position")).unwrap_or([0.0; 3]),
                        age: 0.0,
                    })
                })
                .collect();
            // The saloon's doors (D112's mechanism, roadmap F6): the server
            // owns the angle, the spring and the flap, and publishes them
            // like every other server-owned fact. A country with no town
            // publishes no doors, and this client draws none — the negative
            // control the board and the shop use, not a missing feature.
            // The drive's dogs (D144, roadmap F8): bodies the server owns and
            // steers at the herd's centre, published like every other
            // server-owned body. A country with no herd publishes no dogs,
            // which is the same negative control the herd uses.
            let dog_list = answer
                .get("dogs")
                .and_then(|d| d.as_array())
                .cloned()
                .unwrap_or_default();
            let dogs: Vec<DogEntity> = dog_list
                .iter()
                .filter_map(|d| {
                    Some(DogEntity {
                        id: d.get("id")?.as_u64()? as u32,
                        position: vec3(d.get("position"))?,
                        yaw: d.get("yaw").and_then(|y| y.as_f64()).unwrap_or(0.0) as f32,
                        velocity: vec3(d.get("velocity")).unwrap_or([0.0; 3]),
                        distance: d.get("distance").and_then(|x| x.as_f64()).unwrap_or(0.0) as f32,
                        // The drawn place starts at the publication (D148);
                        // `set_dogs` carries it between publications.
                        drawn: vec3(d.get("position")).unwrap_or([0.0; 3]),
                        age: 0.0,
                    })
                })
                .collect();
            // The town's claim stakes (D145, roadmap F9): static bodies the
            // server placed at startup and publishes like every other
            // server-owned body. A country with no town publishes no stakes,
            // which is the negative control the herd and the dogs use.
            let stake_list = answer
                .get("stakes")
                .and_then(|s| s.as_array())
                .cloned()
                .unwrap_or_default();
            let stakes: Vec<StakeEntity> = stake_list
                .iter()
                .filter_map(|s| {
                    Some(StakeEntity {
                        position: vec3(s.get("position"))?,
                        yaw: s.get("yaw").and_then(|y| y.as_f64()).unwrap_or(0.0) as f32,
                    })
                })
                .collect();
            // The surveyor's station (D146, roadmap F9): a static body the
            // server set up beside the stakes. No town, no surveyor.
            let station_list = answer
                .get("stations")
                .and_then(|s| s.as_array())
                .cloned()
                .unwrap_or_default();
            let stations: Vec<StationEntity> = station_list
                .iter()
                .filter_map(|s| {
                    Some(StationEntity {
                        position: vec3(s.get("position"))?,
                        yaw: s.get("yaw").and_then(|y| y.as_f64()).unwrap_or(0.0) as f32,
                    })
                })
                .collect();
            // The town's telegraph sounder (D147, roadmap F11): a static body
            // the server set up at the foot of its own line. No town, no wire,
            // no instrument.
            let sounder_list = answer
                .get("sounders")
                .and_then(|s| s.as_array())
                .cloned()
                .unwrap_or_default();
            let sounders: Vec<SounderEntity> = sounder_list
                .iter()
                .filter_map(|s| {
                    Some(SounderEntity {
                        position: vec3(s.get("position"))?,
                        yaw: s.get("yaw").and_then(|y| y.as_f64()).unwrap_or(0.0) as f32,
                    })
                })
                .collect();
            let door_list = answer
                .get("doors")
                .and_then(|d| d.as_array())
                .cloned()
                .unwrap_or_default();
            let doors: Vec<DoorEntity> = door_list
                .iter()
                .filter_map(|d| {
                    Some(DoorEntity {
                        id: d.get("id")?.as_u64()? as u32,
                        leaf: d.get("leaf")?.as_u64()? as u32,
                        hinge: vec3(d.get("hinge"))?,
                        angle: d.get("angle").and_then(|a| a.as_f64()).unwrap_or(0.0) as f32,
                        vel: d.get("vel").and_then(|v| v.as_f64()).unwrap_or(0.0) as f32,
                        // The drawn swing starts at the publication (D148);
                        // `set_doors` carries it between publications.
                        drawn_angle: d.get("angle").and_then(|a| a.as_f64()).unwrap_or(0.0) as f32,
                        age: 0.0,
                    })
                })
                .collect();
            let mut app = app.borrow_mut();
            app.town = town;
            app.board_pos = board;
            app.shop_pos = shop;
            app.game.set_usable(usable);
            app.game.set_mount_reach(mount_reach);
            app.game.set_entities(entities);
            app.game.set_world_state(npcs, clock);
            app.game.set_animals(animals);
            app.game.set_dogs(dogs);
            app.game.set_stakes(stakes);
            app.game.set_stations(stations);
            app.game.set_sounders(sounders);
            app.game.set_doors(doors);
        });
    }

    // Where are the other players? They are bodies the server owns (D30), so
    // this is a question and not a decision. It is asked four times a second,
    // like the horses; the drawn bodies are carried between the answers by
    // their published velocity, so a body does not move in steps a person
    // can see.
    if now - app.last_players > 250.0 {
        app.last_players = now;
        let app_for_players = APP.with(|slot| slot.borrow().clone());
        spawn_local(async move {
            let Some(app) = app_for_players else {
                return;
            };
            let Ok(text) = fetch_text("/players").await else {
                return;
            };
            let Ok(answer) = serde_json::from_str::<serde_json::Value>(&text) else {
                return;
            };
            let list = answer
                .get("players")
                .and_then(|p| p.as_array())
                .cloned()
                .unwrap_or_default();
            let vec3 = |v: Option<&serde_json::Value>| {
                v.and_then(|v| v.as_array()).map(|a| {
                    [
                        a.first().and_then(|x| x.as_f64()).unwrap_or(0.0) as f32,
                        a.get(1).and_then(|x| x.as_f64()).unwrap_or(0.0) as f32,
                        a.get(2).and_then(|x| x.as_f64()).unwrap_or(0.0) as f32,
                    ]
                })
            };
            let players: Vec<RemotePlayer> = list
                .iter()
                .filter_map(|p| {
                    let position = vec3(p.get("position"))?;
                    Some(RemotePlayer {
                        client: p.get("client")?.as_str()?.to_string(),
                        position,
                        velocity: vec3(p.get("velocity")).unwrap_or([0.0; 3]),
                        yaw: p.get("yaw").and_then(|y| y.as_f64()).unwrap_or(0.0) as f32,
                        mounted: p.get("mounted").and_then(|m| m.as_u64()).map(|m| m as u32),
                        drawn: position,
                        age: 0.0,
                        distance: 0.0,
                    })
                })
                .collect();
            app.borrow_mut().game.set_players(players);
        });
    }
    app.game.advance_players(dt);
    // And the town's own bodies — the horses, the townsman, the herd, the
    // dogs, the doors — by the same rule (D148, roadmap F28): drawn where
    // this client is drawing them, carried between the four-times-a-second
    // publications, so the town moves like a town and not like a slideshow.
    app.game.advance_bodies(dt);

    // How is this body holding up? The server owns the meters (D30); the
    // client draws them. Asked four times a second, like the players: the
    // bars move in quarters of a second, which is finer than the curves run.
    if now - app.last_survival > 250.0 {
        app.last_survival = now;
        let app_for_survival = APP.with(|slot| slot.borrow().clone());
        // Client ids are hex and a dash ("c…-…"); they need no escaping in
        // a query string. The id is read from the borrow this frame already
        // holds: borrowing the cell again here would be a second borrow of
        // a cell that is already mutably borrowed, and the frame would trap
        // on every poll tick — the wasm "unreachable" page error.
        let url = format!("/survival?client={}", app.client);
        spawn_local(async move {
            let Some(app) = app_for_survival else {
                return;
            };
            let Ok(text) = fetch_text(&url).await else {
                return;
            };
            let Ok(answer) = serde_json::from_str::<serde_json::Value>(&text) else {
                return;
            };
            let mut app = app.borrow_mut();
            app.survival = Some(answer.clone());
            // The hotbar is the pack (D60): what a body can place is what
            // its pack holds. The server's published entry says which items
            // are blocks; the client sorts them by id and decides nothing.
            let mut slots: Vec<(BlockId, String)> = Vec::new();
            if let Some(pack) = answer.get("pack").and_then(|p| p.as_array()) {
                for entry in pack {
                    if !entry
                        .get("block")
                        .and_then(|b| b.as_bool())
                        .unwrap_or(false)
                    {
                        continue;
                    }
                    let id = entry.get("id").and_then(|v| v.as_u64()).unwrap_or(0) as BlockId;
                    let name = entry
                        .get("name")
                        .and_then(|v| v.as_str())
                        .unwrap_or("?")
                        .to_string();
                    slots.push((id, name));
                }
            }
            slots.sort_by_key(|(id, _)| *id);
            if slots != app.hotbar {
                app.hotbar = slots;
                app.selected = app.selected.min(app.hotbar.len().saturating_sub(1));
            }
        });
    }

    // The horses and their riders, posed for this frame. They are rebuilt
    // every frame because they are posed every frame (D47).
    let entities = app.game.entity_meshes();
    app.renderer.set_dynamic(&entities);

    // The drive's dust (D144, roadmap F8): puffs spawned at the herd's and
    // the dogs' published positions and velocities, advanced one frame, and
    // drawn through the soft pass. The client decides nothing about where a
    // body is (D30); it owns the rate, the drift and the fade, and none of
    // that is a fact about the world.
    {
        let mut sources: Vec<([f32; 3], [f32; 3])> = Vec::new();
        for a in app.game.animals.iter() {
            sources.push((a.position, a.velocity));
        }
        for d in app.game.dogs.iter() {
            sources.push((d.position, d.velocity));
        }
        let light = app.game.clock.light;
        app.dust.update(dt, &sources, light);
        let soft = app.dust.mesh(&app.game.atlas, light);
        match soft {
            Some(mesh) => app.renderer.set_soft(&[mesh]),
            None => app.renderer.set_soft(&[]),
        }
    }

    // Drop what the camera has walked away from.
    for key in app.game.chunks_to_drop() {
        app.renderer.forget(key);
        app.game.drop_chunk(key);
    }

    let canvas_size = app.renderer.stats();
    let _ = canvas_size;
    let aspect = aspect_of(&app);
    let frame = app.game.frame_at(aspect, app.predictor.ease);
    // The sky follows the server's hour (D61): the palette is rebuilt from
    // the published light, and only when it changes by a visible step.
    let light = app.game.clock.light;
    if (light - app.palette_light).abs() >= 0.004 {
        app.palette = Palette::at(light);
        app.palette_light = light;
    }
    let palette = app.palette;
    app.renderer.draw(&frame, &palette);
}

/// The request that asks the server to put this client on the nearest
/// horse no one rides. `None` when there is no free horse to ask about.
/// The client does not decide whether it may ride: the server measures
/// the distance against its own position for the player and refuses if
/// the horse is out of reach, is already ridden, or does not exist.
fn mount_request(app: &App) -> Option<String> {
    let (id, _) = app.game.nearest_free_horse()?;
    Some(serde_json::json!({ "client": app.client, "horse": id }).to_string())
}

/// Send a mount request and apply the server's answer.
fn spawn_mount(cell: &Rc<RefCell<App>>, body: String) {
    let app_for_mount = cell.clone();
    spawn_local(async move {
        match post_json("/mount", &body).await {
            Ok(Ok(bytes)) => {
                let Ok(answer) = serde_json::from_slice::<serde_json::Value>(&bytes) else {
                    return;
                };
                let mut app = app_for_mount.borrow_mut();
                let app: &mut App = &mut app;
                let id = answer
                    .get("mounted")
                    .and_then(|m| m.as_u64())
                    .map(|m| m as u32);
                let position = answer
                    .get("position")
                    .and_then(|p| p.as_array())
                    .map(|p| {
                        [
                            p.first().and_then(|v| v.as_f64()).unwrap_or(0.0) as f32,
                            p.get(1).and_then(|v| v.as_f64()).unwrap_or(0.0) as f32,
                            p.get(2).and_then(|v| v.as_f64()).unwrap_or(0.0) as f32,
                        ]
                    })
                    .unwrap_or_else(|| app.game.sim.state().position);
                // The body changes shape, so the inputs in flight were
                // simulated by a body that no longer exists: they go, and
                // the server's next answer is adopted.
                app.predictor.forget_pending();
                app.game.set_mounted(id);
                app.game.teleport(position);
                if let Some(yaw) = answer.get("yaw").and_then(|y| y.as_f64()) {
                    app.game.yaw = yaw as f32;
                }
                // A horse that is mounted says so — from the horse, where
                // the whinny actually is (D65), not from the middle of the
                // head.
                if id.is_some() {
                    play_at(app, "whinny", 0.5, position);
                }
                app.mount_refusal.clear();
            }
            Ok(Err(why)) => app_for_mount.borrow_mut().mount_refusal = why,
            Err(e) => {
                app_for_mount.borrow_mut().mount_refusal =
                    format!("the mount did not reach the server: {e:?}")
            }
        }
    });
}

/// Ask the server to drink. The server decides whether there is water in
/// reach (D32's rule a fifth time); a refusal is shown, not swallowed.
fn spawn_drink(cell: &Rc<RefCell<App>>, body: String) {
    let app_for_drink = cell.clone();
    spawn_local(async move {
        match post_json("/drink", &body).await {
            Ok(Ok(_bytes)) => app_for_drink.borrow_mut().drink_refusal.clear(),
            Ok(Err(why)) => app_for_drink.borrow_mut().drink_refusal = why,
            Err(e) => {
                app_for_drink.borrow_mut().drink_refusal =
                    format!("the drink did not reach the server: {e:?}")
            }
        }
    });
}

/// Ask the server to eat one of whatever food is in the pack. The server
/// decides (D32's rule a sixth time); a refusal is shown, not swallowed.
fn spawn_eat(cell: &Rc<RefCell<App>>, body: String) {
    let app_for_eat = cell.clone();
    spawn_local(async move {
        match post_json("/eat", &body).await {
            Ok(Ok(_bytes)) => app_for_eat.borrow_mut().eat_refusal.clear(),
            Ok(Err(why)) => app_for_eat.borrow_mut().eat_refusal = why,
            Err(e) => {
                app_for_eat.borrow_mut().eat_refusal =
                    format!("the meal did not reach the server: {e:?}")
            }
        }
    });
}

/// Ask the server to read the town board (Phase 1c). The server decides
/// (D32's rule applied to the board): it answers with the postings, or with
/// the reason it refused. The panel opens only on the yes; a refusal is
/// shown, not swallowed.
/// The player's token (Phase 2, F1): read from localStorage, or minted and
/// stored on the first visit. The server owns the book this token names —
/// the token is a name on it, never a claim on what it holds. A browser
/// that will not keep one (a proof driving headless Chromium with storage
/// off, an incognito window) gets `None`: the join is ephemeral, the pack
/// dies with the session, and no purse outlives it.
fn player_id() -> Option<String> {
    const KEY: &str = "westworld.player";
    let storage = web_sys::window()?.local_storage().ok()??;
    if let Ok(Some(id)) = storage.get_item(KEY) {
        if !id.is_empty() {
            return Some(id);
        }
    }
    // A token worth keeping: 16 bytes from the browser's own generator,
    // hex-encoded. Without `crypto` the fallback is the clock, and the
    // server refuses any id that is not a token it would keep.
    let id = match web_sys::window().and_then(|w| w.crypto().ok()) {
        Some(crypto) => {
            let mut bytes = [0u8; 16];
            crypto
                .get_random_values_with_u8_array(&mut bytes)
                .ok()
                .map(|_| bytes.iter().map(|b| format!("{b:02x}")).collect::<String>())
        }
        None => None,
    }
    .unwrap_or_else(|| {
        // The clock's own millisecond count: the shape the server keeps is
        // what matters, and a proof without `crypto` still joins.
        format!(
            "p{:.0}",
            web_sys::window()
                .and_then(|w| w.performance())
                .map(|p| p.now())
                .unwrap_or(0.0)
        )
    });
    let _ = storage.set_item(KEY, &id);
    Some(id)
}

fn spawn_open_board(cell: &Rc<RefCell<App>>, client: String) {
    let app_for_board = cell.clone();
    spawn_local(async move {
        match get_json(&format!("/board?client={client}")).await {
            Ok(Ok(bytes)) => {
                let Ok(answer) = serde_json::from_slice::<serde_json::Value>(&bytes) else {
                    return;
                };
                let mut app = app_for_board.borrow_mut();
                app.board_answer = Some(answer);
                app.board_refusal.clear();
                app.ui.open(Panel::Board);
            }
            Ok(Err(why)) => app_for_board.borrow_mut().board_refusal = why,
            Err(e) => {
                app_for_board.borrow_mut().board_refusal =
                    format!("the board did not reach the server: {e:?}")
            }
        }
    });
}

/// Ask the server to take a posting from the board (Phase 1c). The server
/// decides (D30): the answer carries the posting as the server now holds
/// it, and the client folds it into the held board answer so the page
/// repaints the card as taken — the world changed because the server
/// changed it, and the client only draws the change.
fn spawn_accept_posting(cell: &Rc<RefCell<App>>, body: String) {
    let app_for_accept = cell.clone();
    spawn_local(async move {
        match post_json("/board/accept", &body).await {
            Ok(Ok(bytes)) => {
                let Ok(answer) = serde_json::from_slice::<serde_json::Value>(&bytes) else {
                    return;
                };
                let mut app = app_for_accept.borrow_mut();
                app.board_refusal.clear();
                let taken_id = answer
                    .get("posting")
                    .and_then(|p| p.get("id"))
                    .and_then(|v| v.as_u64());
                let taken = answer.get("posting").cloned();
                if let (Some(id), Some(posting)) = (taken_id, taken) {
                    if let Some(board) = app.board_answer.as_mut() {
                        if let Some(postings) =
                            board.get_mut("postings").and_then(|p| p.as_array_mut())
                        {
                            if let Some(slot) = postings
                                .iter_mut()
                                .find(|p| p.get("id").and_then(|v| v.as_u64()) == Some(id))
                            {
                                *slot = posting;
                            }
                        }
                    }
                }
            }
            Ok(Err(why)) => app_for_accept.borrow_mut().board_refusal = why,
            Err(e) => {
                app_for_accept.borrow_mut().board_refusal =
                    format!("the posting did not reach the server: {e:?}")
            }
        }
    });
}

/// Play a one-shot at a place in the world (D65). The gain and the pan are
/// the pure function's — `sound_plan::position_of` reads the sound's distance
/// and side off the eye and the yaw — and a sound past the far edge is not
/// played at all. The player's own footsteps and the beds stay mono and
/// centred: your own feet are where your head is.
fn play_at(app: &App, name: &str, gain: f32, pos: [f32; 3]) {
    let Some(audio) = app.audio.clone() else {
        return;
    };
    let Some((scale, pan)) = position_of(app.game.eye(), app.game.yaw, pos) else {
        return;
    };
    audio.play_panned(name, gain * scale, pan);
}

/// Ask the server to swing at the nearest animal. The server decides (D30):
/// it measures the reach against where *it* says the player is, and refuses
/// if nothing is there. A refusal is shown, not swallowed.
fn spawn_hit(cell: &Rc<RefCell<App>>, body: String) {
    let app_for_hit = cell.clone();
    spawn_local(async move {
        match post_json("/hit", &body).await {
            Ok(Ok(_bytes)) => app_for_hit.borrow_mut().hit_refusal.clear(),
            Ok(Err(why)) => app_for_hit.borrow_mut().hit_refusal = why,
            Err(e) => {
                app_for_hit.borrow_mut().hit_refusal =
                    format!("the swing did not reach the server: {e:?}")
            }
        }
    });
}

/// The request that asks the server to take this client off its horse.
fn dismount_request(app: &App) -> String {
    serde_json::json!({ "client": app.client }).to_string()
}

/// Send a dismount request and apply the server's answer. The server picks
/// the spot: beside the horse, on a block that is free, never inside a wall.
fn spawn_dismount(cell: &Rc<RefCell<App>>, body: String) {
    let app_for_dismount = cell.clone();
    spawn_local(async move {
        match post_json("/dismount", &body).await {
            Ok(Ok(bytes)) => {
                let Ok(answer) = serde_json::from_slice::<serde_json::Value>(&bytes) else {
                    return;
                };
                let mut app = app_for_dismount.borrow_mut();
                let app: &mut App = &mut app;
                let position = answer
                    .get("position")
                    .and_then(|p| p.as_array())
                    .map(|p| {
                        [
                            p.first().and_then(|v| v.as_f64()).unwrap_or(0.0) as f32,
                            p.get(1).and_then(|v| v.as_f64()).unwrap_or(0.0) as f32,
                            p.get(2).and_then(|v| v.as_f64()).unwrap_or(0.0) as f32,
                        ]
                    })
                    .unwrap_or_else(|| app.game.sim.state().position);
                app.predictor.forget_pending();
                app.game.set_mounted(None);
                app.game.teleport(position);
                app.mount_refusal.clear();
            }
            Ok(Err(why)) => app_for_dismount.borrow_mut().mount_refusal = why,
            Err(e) => {
                app_for_dismount.borrow_mut().mount_refusal =
                    format!("the dismount did not reach the server: {e:?}")
            }
        }
    });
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

/// How far the crosshair reaches, in blocks.
pub const REACH: f32 = 6.0;
/// How close an animal must be for a left click to be a swing rather than a
/// block edit — the client's *guess*. The server's reach is the decision
/// (D30), and the guess is deliberately a little generous: a swing the
/// server refuses costs one refused request, while a swing the client hides
/// costs the hunt.
pub const HIT_REACH_GUESS: f32 = 4.5;

/// The saloon door's squeak (D112): the leaf must be moving at least this
/// fast, in radians per second, for the hinge to complain — a door hanging
/// still is silent, and a door the spring is carrying home quietly is not.
const SQUEAK_SPEED: f32 = 1.1;
/// How long after one squeak the next is allowed, milliseconds: a long flap
/// creaks a time or two, not sixty times a second.
const SQUEAK_COOLDOWN: f64 = 450.0;
/// How loud the squeak is per radian per second of leaf speed, before the
/// clamp: a shove is louder than a nudge, the way D112 specced it.
const SQUEAK_GAIN: f32 = 0.09;

/// The hotbar, for the page to draw. The ids and names are the server's.
#[wasm_bindgen]
pub fn hotbar() -> String {
    APP.with(|slot| {
        let Some(app) = slot.borrow().clone() else {
            return "[]".to_string();
        };
        let app = app.borrow();
        let slots: Vec<serde_json::Value> = app
            .hotbar
            .iter()
            .enumerate()
            .map(|(i, (id, name))| {
                serde_json::json!({ "slot": i, "id": id, "name": name, "selected": i == app.selected })
            })
            .collect();
        serde_json::Value::Array(slots).to_string()
    })
}

/// Choose a hotbar slot.
#[wasm_bindgen]
pub fn select_slot(slot: usize) {
    APP.with(|slot_cell| {
        if let Some(app) = slot_cell.borrow().clone() {
            let mut app = app.borrow_mut();
            if slot < app.hotbar.len() {
                app.selected = slot;
            }
        }
    });
}

/// The recipe table, annotated with what this body's pack can make of it.
/// The annotation is **display only**: the server owns the pack and the
/// graph, and `craft` is the question the server answers (D60).
#[wasm_bindgen]
pub fn crafts() -> String {
    let Some(app) = APP.with(|slot| slot.borrow().clone()) else {
        return "[]".to_string();
    };
    let app = app.borrow();
    let table: Vec<serde_json::Value> = serde_json::from_str(&app.crafts).unwrap_or_default();
    let out: Vec<serde_json::Value> = table
        .iter()
        .map(|recipe| {
            let satisfiable = recipe
                .get("inputs")
                .and_then(|i| i.as_array())
                .map(|inputs| {
                    inputs.iter().all(|entry| {
                        let id = entry.get(0).and_then(|v| v.as_u64()).unwrap_or(0) as u16;
                        let n = entry.get(1).and_then(|v| v.as_u64()).unwrap_or(0) as u32;
                        pack_count(&app, id) >= n
                    })
                })
                .unwrap_or(false);
            serde_json::json!({
                "id": recipe.get("id"),
                "name": recipe.get("name"),
                "inputs": recipe.get("inputs"),
                "shape": recipe.get("shape"),
                "outputs": recipe.get("outputs"),
                "craftable": satisfiable,
            })
        })
        .collect();
    serde_json::Value::Array(out).to_string()
}

/// How many of an item this body's pack holds, as the server published it.
/// The client counts nothing of its own: between polls the last answer holds.
fn pack_count(app: &App, id: u16) -> u32 {
    app.survival
        .as_ref()
        .and_then(|s| s.get("pack"))
        .and_then(|p| p.as_array())
        .and_then(|pack| {
            pack.iter().find_map(|entry| {
                (entry.get("id").and_then(|v| v.as_u64()) == Some(id as u64))
                    .then(|| entry.get("count").and_then(|v| v.as_u64()).unwrap_or(0) as u32)
            })
        })
        .unwrap_or(0)
}

/// Ask the server to run one recipe against this body's pack. The server
/// decides (D30): the pack arrives in the next `/survival` poll, and a
/// refusal is a refusal, drawn on the HUD.
#[wasm_bindgen]
pub fn craft(recipe_id: &str) {
    let Some(app) = APP.with(|slot| slot.borrow().clone()) else {
        return;
    };
    let body = {
        let app = app.borrow();
        serde_json::json!({ "client": app.client, "recipe": recipe_id }).to_string()
    };
    spawn_local(async move {
        match post_json("/craft", &body).await {
            Ok(Ok(_answer)) => {
                app.borrow_mut().craft_refusal = String::new();
            }
            Ok(Err(why)) => {
                app.borrow_mut().craft_refusal = why;
            }
            Err(e) => {
                app.borrow_mut().craft_refusal =
                    format!("the craft did not reach the server: {e:?}");
            }
        }
    });
}

/// Ask the server to answer this bench grid (Phase 1b, unit 2). The grid is
/// nine cells, row-major, each an item id or null — the page's JSON array.
/// **The server decides** (D30): it matches the shape the grid lays out
/// against its own table, spends the pack, and answers; the page plays the
/// answer and the client decides nothing. The refusal is the server's words,
/// and it names the shape the nearest recipe wanted — the page shows them in
/// the bench, and the HUD carries them like every other refusal.
///
/// The answer is the server's own JSON on a yes (`ok`, `recipe`, `outputs`,
/// `pack`), and `{ok: false, why}` on a no — whatever the refusal was, or
/// that the craft never reached the server.
#[wasm_bindgen]
pub async fn craft_grid(grid: &str) -> String {
    let Some(app) = APP.with(|slot| slot.borrow().clone()) else {
        return serde_json::json!({ "ok": false, "why": "the client is not running" }).to_string();
    };
    let body = {
        let app = app.borrow();
        // Garbage is the server's to refuse: a list that is not nine cells
        // answers "nine cells", which is truer than a client-side guess.
        let cells: Vec<Option<u16>> = serde_json::from_str(grid).unwrap_or_default();
        serde_json::json!({ "client": app.client, "grid": cells }).to_string()
    };
    match post_json("/craft", &body).await {
        Ok(Ok(answer)) => {
            app.borrow_mut().craft_refusal = String::new();
            String::from_utf8_lossy(&answer).into_owned()
        }
        Ok(Err(why)) => {
            app.borrow_mut().craft_refusal = why.clone();
            serde_json::json!({ "ok": false, "why": why }).to_string()
        }
        Err(e) => {
            let why = format!("the craft did not reach the server: {e:?}");
            app.borrow_mut().craft_refusal = why.clone();
            serde_json::json!({ "ok": false, "why": why }).to_string()
        }
    }
}

/// The UI spec every panel box is drawn from (UI-DESIGN.md § 3: the
/// implementation is specified in numbers). The numbers live in
/// `crate::ui` — the page keeps no second copy — so the geometry the proof
/// measures and the geometry the page draws cannot drift apart.
#[wasm_bindgen]
pub fn ui_spec() -> String {
    let spec = UiSpec::default();
    serde_json::json!({
        "panel_w": spec.panel_w,
        "panel_h": spec.panel_h,
        "ref_h": spec.ref_h,
        "slot": spec.slot,
        "gutter": spec.gutter,
        "pad": spec.pad,
        "body_px": spec.body_px,
        "body_lh": spec.body_lh,
        "heading_px": spec.heading_px,
        "cols": spec.cols(),
        "bench_pan_ms": spec.bench_pan_ms,
        "bench_pan_dx": spec.bench_pan_dx,
        "bench_swing_ms": spec.bench_swing_ms,
        "bench_impact_pct": spec.bench_impact_pct,
        "bench_shake_px": spec.bench_shake_px,
        "card_w": spec.card_w,
        "card_h": spec.card_h,
        "card_gap": spec.card_gap,
    })
    .to_string()
}

/// Open the panel named `pack`; anything else closes the modal. The page
/// releases the pointer lock around this call — the panel takes the mouse,
/// the world keeps running — and the next click on the canvas takes the
/// lock back.
#[wasm_bindgen]
pub fn set_panel(name: &str) {
    APP.with(|slot| {
        if let Some(app) = slot.borrow().clone() {
            let mut app = app.borrow_mut();
            if name == "pack" {
                app.ui.open(Panel::Pack);
            } else if name == "bench" {
                // The bench (Phase 1b, unit 2): the shaped grid the server
                // answers. Same modal rule as the pack — the panel takes the
                // mouse, the world keeps running — and the grid inside it is
                // a proposal, never a fact (D30).
                app.ui.open(Panel::Bench);
            } else if name == "board" {
                // The town board (Phase 1c, unit 1): the postings the server
                // owns. Same modal rule — the panel takes the mouse, the
                // world keeps running — and the postings inside it are the
                // server's records, never the client's guess (D30). The page
                // reaches this through `open_board`, which asks the server
                // first; a direct `set_panel("board")` opens the last answer
                // the server gave, which is empty until one is read.
                app.ui.open(Panel::Board);
            } else if name == "shop" {
                // The store (Phase 2, F1): the price list the server owns.
                // Same modal rule, same server-gated ask — the page reaches
                // this through `open_shop`, which reads the store first; a
                // direct `set_panel("shop")` opens the last answer the
                // server gave, which is empty until one is read (D30).
                app.ui.open(Panel::Shop);
            } else {
                app.ui.close();
            }
        }
    });
}

/// Open the text panel with server-owned strings. The client writes no
/// prose of its own here: a posting, a price, a deed, a refusal read in
/// full — whatever the server said (UI-DESIGN.md § 4).
#[wasm_bindgen]
pub fn open_text(title: &str, body: &str) {
    APP.with(|slot| {
        if let Some(app) = slot.borrow().clone() {
            app.borrow_mut().ui.open_text(title, body);
        }
    });
}

/// Ask the server to read the town board. **The server decides** (D32's
/// rule applied to the board): it measures the reach against where *it*
/// says this player is, and answers with the postings or a refusal. The
/// panel opens only on the yes — a player far from the board is told why
/// before the panel ever opens, and a country with no town is told that
/// too. The lock is the server's; the page only releases and takes it back.
#[wasm_bindgen]
pub fn open_board() {
    let Some(app) = APP.with(|slot| slot.borrow().clone()) else {
        return;
    };
    let client = app.borrow().client.clone();
    spawn_open_board(&app, client);
}

/// Ask the server to take a posting from the board. The server decides
/// (D30): the posting must exist, be open, and be within reach of where it
/// says this player is — and the file is saved before the answer, so a
/// posting the server cannot remember is never reported as taken (D35).
#[wasm_bindgen]
pub fn accept_posting(id: u32) {
    let Some(app) = APP.with(|slot| slot.borrow().clone()) else {
        return;
    };
    let body = {
        let borrowed = app.borrow();
        serde_json::json!({ "client": borrowed.client, "posting": id }).to_string()
    };
    spawn_accept_posting(&app, body);
}

/// The board's data: the last answer the server gave for `GET /board`. The
/// client keeps no board of its own (D30): between reads the last answer
/// holds, and the page draws what the server said — every field the server
/// owns, and no field the client decides. The things the page is handed
/// that the server did not say are the tiles: each posting's **seal**
/// (D137, roadmap F2) — a posting's kind names a material in the atlas the
/// server shipped (`seal_<kind>`) — its **wanted poster** when its kind has
/// one (D138, roadmap F3, `poster_<kind>`), and the board's own **badge**
/// (D138, `badge_sheriff`): the town's official notice wears the town's
/// star. Every tile is resolved through that manifest exactly like a block
/// item's icon through the block table (D18). The client decides no word of
/// the posting; it only knows which stamp the town's board wears for a
/// kind.
#[wasm_bindgen]
pub fn board_view() -> String {
    let Some(app) = APP.with(|slot| slot.borrow().clone()) else {
        return serde_json::json!({ "postings": [] }).to_string();
    };
    let app = app.borrow();
    let mut view: serde_json::Value = app
        .board_answer
        .clone()
        .unwrap_or_else(|| serde_json::json!({ "postings": [] }));
    // The town's badge (D138, roadmap F3): the board is the town's official
    // notice, and it wears the sheriff's star — resolved through the
    // manifest like every other tile, and absent when the manifest does not
    // know it. The page draws no badge the server's country did not name.
    if let Some(badge) = icon_tile(&app, "badge_sheriff") {
        view["badge"] = badge;
    }
    // The ladder of standing (D141, roadmap F5): F5's server will carry a
    // standing per town and a role axis, and the name it carries names a
    // material in the atlas the same way a posting's kind names its seal —
    // `rank_<standing>`. The manifest resolves it and the page draws it; until
    // the server carries one this branch simply never fires, and no panel
    // wears a badge the town's own country did not name. The town's standing
    // board on the boardwalk wears the same five tiles as blocks (D141).
    if let Some(standing) = view
        .get("standing")
        .and_then(|s| s.as_str())
        .map(str::to_string)
    {
        if let Some(rank) = icon_tile(&app, &format!("rank_{standing}")) {
            view["standing_icon"] = rank;
        }
    }
    if let Some(postings) = view.get_mut("postings").and_then(|p| p.as_array_mut()) {
        for posting in postings.iter_mut() {
            let kind = posting
                .get("kind")
                .and_then(|k| k.as_str())
                .unwrap_or_default()
                .to_string();
            if let Some(seal) = icon_tile(&app, &format!("seal_{kind}")) {
                posting["seal"] = seal;
            }
            // The wanted poster (D138, roadmap F3): a posting's kind names
            // its poster the same way it names its seal — `poster_<kind>` —
            // and the manifest resolves it. Today only the bounty wears one;
            // a kind with no poster material simply wears no picture, and
            // the page draws none it was not given.
            if let Some(poster) = icon_tile(&app, &format!("poster_{kind}")) {
                posting["poster"] = poster;
            }
            // The objective icon (D137): F2's server will carry an objective
            // on a taken posting; when it does, its kind names the icon the
            // same way the posting's kind names the seal. Until then this
            // branch simply never fires, and no card wears an icon it has no
            // objective for.
            if let Some(obj_kind) = posting
                .get("objective")
                .and_then(|o| o.get("kind"))
                .and_then(|k| k.as_str())
            {
                if let Some(icon) = icon_tile(&app, &format!("obj_{obj_kind}")) {
                    posting["objective_icon"] = icon;
                }
            }
        }
    }
    view.to_string()
}

/// One icon material's first tile, as the numbers the page crops the atlas
/// with (D18's resolution, for the icons that are not blocks): `None` when
/// the manifest does not know the material, and the page then draws no icon
/// rather than a wrong one.
fn icon_tile(app: &App, material: &str) -> Option<serde_json::Value> {
    app.game.atlas.material(material)?.tiles.first().map(|t| {
        serde_json::json!({
            "x": t.x, "y": t.y, "w": t.w, "h": t.h,
        })
    })
}

/// Ask the server to read the store (Phase 2, F1). **The server decides**
/// (D32's rule applied to the shop): it measures the reach against where
/// *it* says this player is, and answers with the price list, the purse and
/// the day — or a refusal. The panel opens only on the yes; a player far
/// from the counter is told why before the panel ever opens, and a country
/// with no town is told that too.
#[wasm_bindgen]
pub fn open_shop() {
    let Some(app) = APP.with(|slot| slot.borrow().clone()) else {
        return;
    };
    let client = app.borrow().client.clone();
    spawn_open_shop(&app, client);
}

fn spawn_open_shop(cell: &Rc<RefCell<App>>, client: String) {
    let app_for_shop = cell.clone();
    spawn_local(async move {
        match get_json(&format!("/shop?client={client}")).await {
            Ok(Ok(bytes)) => {
                let Ok(answer) = serde_json::from_slice::<serde_json::Value>(&bytes) else {
                    return;
                };
                let mut app = app_for_shop.borrow_mut();
                app.shop_answer = Some(answer);
                app.shop_refusal.clear();
                app.ui.open(Panel::Shop);
            }
            Ok(Err(why)) => app_for_shop.borrow_mut().shop_refusal = why,
            Err(e) => {
                app_for_shop.borrow_mut().shop_refusal =
                    format!("the store did not reach the server: {e:?}")
            }
        }
    });
}

/// The store's data: the last answer the server gave for `GET /shop`. The
/// client keeps no shop of its own (D30): between reads the last answer
/// holds, and the page draws what the server said — every price is the
/// server's, and the purse is the pack's own coin count.
#[wasm_bindgen]
pub fn shop_view() -> String {
    let Some(app) = APP.with(|slot| slot.borrow().clone()) else {
        return serde_json::json!({ "rows": [] }).to_string();
    };
    let app = app.borrow();
    match app.shop_answer.as_ref() {
        Some(answer) => answer.to_string(),
        None => serde_json::json!({ "rows": [] }).to_string(),
    }
}

/// Buy one of an item from the store (Phase 2, F1). The server decides
/// (D30/D32): the price is the list's, the stock is the store's, the purse
/// is the pack's, and the trade is written down before it is reported
/// (D35). The answer carries the new purse and the new list, so the panel
/// redraws from the server's word and never from the client's guess.
#[wasm_bindgen]
pub fn buy_item(item: u16) {
    trade_with_store(&item, 1, "buy");
}

/// Sell one of an item to the store (Phase 2, F1). The same server-decides
/// rule: the goods move out of the server's pack, the coins into it, and
/// the answer carries the new purse and the new list.
#[wasm_bindgen]
pub fn sell_item(item: u16) {
    trade_with_store(&item, 1, "sell");
}

fn trade_with_store(item: &u16, n: u32, kind: &str) {
    let Some(app) = APP.with(|slot| slot.borrow().clone()) else {
        return;
    };
    let body = {
        let borrowed = app.borrow();
        serde_json::json!({
            "client": borrowed.client,
            "item": item,
            "n": n,
        })
        .to_string()
    };
    let url = format!("/shop/{kind}");
    let app_for_trade = app.clone();
    spawn_local(async move {
        match post_json(&url, &body).await {
            Ok(Ok(bytes)) => {
                let Ok(answer) = serde_json::from_slice::<serde_json::Value>(&bytes) else {
                    return;
                };
                let mut app = app_for_trade.borrow_mut();
                app.shop_refusal.clear();
                // The trade's answer carries the purse and the list; fold
                // them into the shop's last answer so the panel redraws
                // from the server's word (D30). Without a last answer to
                // fold into — a trade asked before any read — the trade's
                // own answer stands in until the next read.
                match app.shop_answer.as_mut() {
                    Some(view) => {
                        if let (Some(obj), Some(purse)) =
                            (view.as_object_mut(), answer.get("purse"))
                        {
                            obj.insert("purse".to_string(), purse.clone());
                        }
                        if let (Some(obj), Some(rows)) = (view.as_object_mut(), answer.get("rows"))
                        {
                            obj.insert("rows".to_string(), rows.clone());
                        }
                    }
                    None => app.shop_answer = Some(answer),
                }
            }
            Ok(Err(why)) => app_for_trade.borrow_mut().shop_refusal = why,
            Err(e) => {
                app_for_trade.borrow_mut().shop_refusal =
                    format!("the trade did not reach the server: {e:?}")
            }
        }
    });
}

/// The pack screen's data: the server's own pack, with the atlas tile each
/// block item's icon is cropped from. The client counts nothing of its own
/// (D24): between polls the last answer holds, and the tile is resolved
/// through the block table and the manifest the server shipped (D18).
#[wasm_bindgen]
pub fn pack_view() -> String {
    let Some(app) = APP.with(|slot| slot.borrow().clone()) else {
        return serde_json::json!({ "items": [] }).to_string();
    };
    let app = app.borrow();
    let mut items: Vec<serde_json::Value> = Vec::new();
    if let Some(pack) = app
        .survival
        .as_ref()
        .and_then(|s| s.get("pack"))
        .and_then(|p| p.as_array())
    {
        for entry in pack {
            let id = entry.get("id").and_then(|v| v.as_u64()).unwrap_or(0) as u16;
            let name = entry.get("name").and_then(|v| v.as_str()).unwrap_or("?");
            let count = entry.get("count").and_then(|v| v.as_u64()).unwrap_or(0);
            let is_block = entry
                .get("block")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            // Whether the registry says this item is food: the pack screen's
            // slots ask through `eat_item` only for food, and the server still
            // decides (D32's rule). The registry is the server's table, the
            // same one the block table comes from.
            let is_food = westworld_core::items()
                .iter()
                .any(|i| i.id == id && i.is_food());
            let tile = if is_block { item_tile(&app, id) } else { None };
            items.push(serde_json::json!({
                "id": id,
                "name": name,
                "count": count,
                "block": is_block,
                "food": is_food,
                "tile": tile,
            }));
        }
    }
    serde_json::json!({
        "items": items,
        "panel": app.ui.panel.as_str(),
        "modal": app.ui.modal(),
        "text_title": app.ui.text_title,
        "text_body": app.ui.text_body,
    })
    .to_string()
}

/// The atlas tile an item's icon is cropped from (D18): the block table's
/// material, resolved through the manifest the server shipped. `None` for an
/// item that places no block — there is no face to crop. The pack screen's
/// slots and the bench's result slot draw from the same numbers, so one
/// resolution serves both.
fn item_tile(app: &App, id: u16) -> Option<serde_json::Value> {
    app.blocks
        .iter()
        .find(|b| b.id == id)
        .and_then(|b| app.game.atlas.material(&b.material))
        .and_then(|m| m.tiles.first())
        .map(|t| {
            serde_json::json!({
                "x": t.x, "y": t.y, "w": t.w, "h": t.h,
            })
        })
}

/// One item as the page draws it (Phase 1b, unit 2): the registry's name,
/// whether it places a block, whether it is food, and the atlas tile its
/// icon is cropped from (D18) — the same numbers the pack screen's slots are
/// drawn from. The bench's result slot asks for the item a shape would make
/// before anyone swings; the server owns the table, the client draws it.
#[wasm_bindgen]
pub fn item_view(item: u16) -> String {
    let Some(app) = APP.with(|slot| slot.borrow().clone()) else {
        return serde_json::json!({
            "id": item, "name": "?", "block": false, "food": false, "tile": null,
        })
        .to_string();
    };
    let app = app.borrow();
    let def = westworld_core::items().iter().find(|i| i.id == item);
    serde_json::json!({
        "id": item,
        "name": def.map(|d| d.name.clone()).unwrap_or_else(|| "?".to_string()),
        "block": def.map(|d| d.block.is_some()).unwrap_or(false),
        "food": def.map(|d| d.is_food()).unwrap_or(false),
        "tile": item_tile(&app, item),
    })
    .to_string()
}

/// Eat one of an item from the pack, by id. The server decides (D32's rule,
/// a seventh time): the food value is the registry's, and a body cannot eat
/// what it does not carry. The pack screen's food slots ask through this.
#[wasm_bindgen]
pub fn eat_item(item: u16) {
    let Some(app) = APP.with(|slot| slot.borrow().clone()) else {
        return;
    };
    let body = {
        let app = app.borrow();
        serde_json::json!({ "client": app.client, "item": item }).to_string()
    };
    spawn_eat(&app, body);
}

/// Turn the edits on or off. `?edit=0` in the page's address does this, so a
/// proof capture cannot change the world it measures (D38).
#[wasm_bindgen]
pub fn set_edits(enabled: bool) {
    EDITS_WANTED.store(enabled, std::sync::atomic::Ordering::Relaxed);
    APP.with(|slot| {
        if let Some(app) = slot.borrow().clone() {
            app.borrow_mut().edits_enabled = enabled;
        }
    });
}

/// Turn reconciliation on or off. `?reconcile=0` in the page's address does
/// this: the negative control for the proof that the client's correction is
/// what moves the body when the server's answer disagrees (D30).
#[wasm_bindgen]
pub fn set_reconcile(enabled: bool) {
    RECONCILE_WANTED.store(enabled, std::sync::atomic::Ordering::Relaxed);
    APP.with(|slot| {
        if let Some(app) = slot.borrow().clone() {
            app.borrow_mut().predictor.reconcile = enabled;
        }
    });
}

/// Turn the town's ease on or off (D148, roadmap F28). `?ease=0` in the
/// page's address does this: the negative control for the proof that the
/// town's bodies are carried between the server's publications — with the
/// ease off, every body is drawn **at** its publication, the way the client
/// drew the town before F28.
#[wasm_bindgen]
pub fn set_ease(enabled: bool) {
    EASE_WANTED.store(enabled, std::sync::atomic::Ordering::Relaxed);
    APP.with(|slot| {
        if let Some(app) = slot.borrow().clone() {
            app.borrow_mut().game.body_ease = enabled;
        }
    });
}

/// Break or place a block where the crosshair is. The page's own buttons and
/// the proofs use this; the answer arrives through the chunk the server sends
/// back, or in `refusal` on the HUD if the server said no.
#[wasm_bindgen]
pub fn edit_at_crosshair(place: bool) {
    let Some(app) = APP.with(|slot| slot.borrow().clone()) else {
        return;
    };
    let (x, y, z, block) = {
        let app = app.borrow();
        let Some(hit) = app.target else {
            return;
        };
        if place {
            let Some((id, _)) = app.hotbar.get(app.selected) else {
                return;
            };
            (hit.place[0], hit.place[1], hit.place[2], *id)
        } else {
            (hit.block[0], hit.block[1], hit.block[2], 0u16)
        }
    };
    let body = {
        let app = app.borrow();
        serde_json::json!({
            "client": app.client,
            "x": x,
            "y": y,
            "z": z,
            "block": block,
        })
        .to_string()
    };
    let sound = {
        let app = app.borrow();
        let id = if place {
            app.hotbar.get(app.selected).map(|(id, _)| *id).unwrap_or(0)
        } else {
            let hit = app.target.expect("there is a target");
            app.game
                .store
                .block(hit.block[0], hit.block[1], hit.block[2])
        };
        let family = family_at(&app.blocks, id);
        if place {
            format!("place_{family}")
        } else {
            format!("break_{family}")
        }
    };
    spawn_local(async move {
        match post_json("/edit", &body).await {
            Ok(Ok(bytes)) => match Chunk::decode(&bytes) {
                Ok(chunk) => {
                    let mut app = app.borrow_mut();
                    app.game.on_chunk_changed(chunk);
                    // The sound is made at the block it touched, so it is
                    // heard from there (D65).
                    play_at(
                        &app,
                        &sound,
                        0.6,
                        [x as f32 + 0.5, y as f32 + 0.5, z as f32 + 0.5],
                    );
                }
                Err(e) => {
                    app.borrow_mut().last_refusal =
                        format!("the changed chunk did not decode: {e}");
                }
            },
            Ok(Err(why)) => app.borrow_mut().last_refusal = why,
            Err(e) => {
                app.borrow_mut().last_refusal = format!("the edit did not reach the server: {e:?}")
            }
        }
    });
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
            "selected": app.selected,
            "panel": app.ui.panel.as_str(),
            "modal": app.ui.modal(),
            "target": app.target.map(|h| serde_json::json!({
                "block": h.block,
                "face": h.face,
                "place": h.place,
                "distance": h.distance,
            })),
            "refusal": app.last_refusal,
            "revision": app.revision,
            "client": app.client,
            "edits": app.edits_enabled,
            "reconcile": app.predictor.reconcile,
            "pending_inputs": app.predictor.pending_len(),
            "acked": app.predictor.acked,
            "error": app.predictor.error,
            "corrections": app.predictor.corrections,
            "input_batches": app.input_batches,
            "ease": app.predictor.ease,
            "mounted": app.game.mounted,
            "riding": app.game.sim.mounted(),
            "horses": app.game.entities.len(),
            "nearest_horse": app.game.nearest_horse().map(|(id, distance)| {
                serde_json::json!({ "id": id, "distance": distance })
            }),
            "entities": render.entities,
            "entity_triangles": render.entity_triangles,
            "mount_refusal": app.mount_refusal,
            "survival": app.survival,
            "craft_refusal": app.craft_refusal,
            "drink_refusal": app.drink_refusal,
            "eat_refusal": app.eat_refusal,
            "hit_refusal": app.hit_refusal,
            "animals": app.game.animals.len(),
            "nearest_animal": app.game.nearest_animal().map(|(id, distance)| {
                serde_json::json!({ "id": id, "distance": distance })
            }),
            "npcs": app.game.npcs.len(),
            "players": app.game.players.len(),
            "doors": app.game.doors.len(),
            "audio": app.audio.as_ref().map(|a| a.stats()),
            "town": app.town,
            "board_refusal": app.board_refusal,
            // Where the board stands and how far the body is from it, as
            // the server published it (Phase 1c). The client computes the
            // distance only to tell the player where to walk; the server
            // still measures the reach against where *it* says the player
            // is, and refuses if they are not at the board (D32).
            "board": app.board_pos.map(|b| {
                let (bx, bz) = (b[0], b[1]);
                let pos = state.position;
                let dx = pos[0] - bx;
                let dz = pos[2] - bz;
                serde_json::json!({
                    "x": bx,
                    "z": bz,
                    "distance": (dx * dx + dz * dz).sqrt(),
                })
            }),
            "shop_refusal": app.shop_refusal,
            // What E will do, from the server's own publications
            // (roadmap F29): the prompt's words and kind, so the page can
            // name the thing in reach. The client computes nothing the
            // server did not publish.
            "use_prompt": app.game.use_prompt().map(|(text, kind)| {
                serde_json::json!({ "text": text, "kind": kind })
            }),
            // The marks over the things in reach (roadmap F29's art half,
            // D152): every usable place in its own reach and every free
            // horse in the mount reach, projected with the frame's own
            // camera. The client owns the arithmetic — what is in reach is
            // the server's publication (D30), and where it lands on the
            // screen is the frame's own view-projection — and the page owns
            // the pixels: a mark is a shape, not a glyph (D82).
            "reach_marks": app
                .game
                .reach_marks(aspect_of(&app), app.predictor.ease)
                .iter()
                .map(|m| {
                    serde_json::json!({ "kind": m.kind, "x": m.ndc[0], "y": m.ndc[1] })
                })
                .collect::<Vec<_>>(),
            // Where the store stands and how far the body is from it, as
            // the server published it (Phase 2, F1) — the same shape and
            // the same rule as the board's: the distance is for the hint,
            // the reach is the server's (D32).
            "shop": app.shop_pos.map(|b| {
                let (sx, sz) = (b[0], b[1]);
                let pos = state.position;
                let dx = pos[0] - sx;
                let dz = pos[2] - sz;
                serde_json::json!({
                    "x": sx,
                    "z": sz,
                    "distance": (dx * dx + dz * dz).sqrt(),
                })
            }),
            "clock": {
                "hour": app.game.clock.hour,
                "label": app.game.clock.label,
                "night": app.game.clock.night,
                "light": app.game.clock.light,
            },
        })
        .to_string()
    })
}

/// Mount the nearest horse. The page's key handler and the proofs use this;
/// the server decides whether it happens.
#[wasm_bindgen]
pub fn mount_nearest() {
    if let Some(app) = APP.with(|slot| slot.borrow().clone()) {
        let body = {
            let borrowed = app.borrow();
            if borrowed.game.mounted.is_some() {
                None
            } else {
                mount_request(&borrowed)
            }
        };
        if let Some(body) = body {
            spawn_mount(&app, body);
        }
    }
}

/// Get off the horse this client is riding.
#[wasm_bindgen]
pub fn dismount() {
    if let Some(app) = APP.with(|slot| slot.borrow().clone()) {
        let body = {
            let borrowed = app.borrow();
            if borrowed.game.mounted.is_some() {
                Some(dismount_request(&borrowed))
            } else {
                None
            }
        };
        if let Some(body) = body {
            spawn_dismount(&app, body);
        }
    }
}

/// Every horse the client has been told about, for the proofs.
#[wasm_bindgen]
pub fn horses() -> String {
    APP.with(|slot| {
        let Some(app) = slot.borrow().clone() else {
            return "[]".to_string();
        };
        let app = app.borrow();
        serde_json::Value::Array(
            app.game
                .entities
                .iter()
                .map(|h| {
                    serde_json::json!({
                        "id": h.id,
                        "position": h.position,
                        "yaw": h.yaw,
                        "distance": h.distance,
                        "rider": h.rider,
                        // Where this client is drawing the horse (D148,
                        // roadmap F28): the proofs measure the smoothness of
                        // the drawn body, the way they measure the players'.
                        "drawn": h.drawn,
                        "age": h.age,
                    })
                })
                .collect(),
        )
        .to_string()
    })
}

/// The herd this client can see, as the server published it. The proofs read
/// it the way they read the horses (D39): the client's own numbers, and what
/// a proof quotes.
#[wasm_bindgen]
pub fn animals() -> String {
    APP.with(|slot| {
        let Some(app) = slot.borrow().clone() else {
            return "[]".to_string();
        };
        let app = app.borrow();
        serde_json::Value::Array(
            app.game
                .animals
                .iter()
                .map(|a| {
                    serde_json::json!({
                        "id": a.id,
                        "position": a.position,
                        "yaw": a.yaw,
                        "distance": a.distance,
                        "brand": a.brand,
                        // Where this client is drawing the animal (D148).
                        "drawn": a.drawn,
                        "age": a.age,
                    })
                })
                .collect(),
        )
        .to_string()
    })
}

/// The drive's dogs this client can see, as the server published them (D144,
/// roadmap F8). The proofs read them the way they read the herd (D39): the
/// client's own numbers, and what a proof quotes.
#[wasm_bindgen]
pub fn dogs() -> String {
    APP.with(|slot| {
        let Some(app) = slot.borrow().clone() else {
            return "[]".to_string();
        };
        let app = app.borrow();
        serde_json::Value::Array(
            app.game
                .dogs
                .iter()
                .map(|d| {
                    serde_json::json!({
                        "id": d.id,
                        "position": d.position,
                        "yaw": d.yaw,
                        "distance": d.distance,
                        // Where this client is drawing the dog (D148).
                        "drawn": d.drawn,
                        "age": d.age,
                    })
                })
                .collect(),
        )
        .to_string()
    })
}

/// Every NPC the client has been told about, for the proofs.
#[wasm_bindgen]
pub fn npcs() -> String {
    APP.with(|slot| {
        let Some(app) = slot.borrow().clone() else {
            return "[]".to_string();
        };
        let app = app.borrow();
        serde_json::Value::Array(
            app.game
                .npcs
                .iter()
                .map(|n| {
                    serde_json::json!({
                        "id": n.id,
                        "position": n.position,
                        "yaw": n.yaw,
                        "distance": n.distance,
                        "stop": n.stop,
                        "walking": n.walking,
                        "hour": n.hour,
                        // Where this client is drawing the townsman (D148).
                        "drawn": n.drawn,
                        "age": n.age,
                    })
                })
                .collect(),
        )
        .to_string()
    })
}

/// Every leaf of every swinging door the client has been told about, for
/// the proofs (D148, roadmap F28): the angle the server published, the
/// angle this client is drawing it at, and how old the publication is —
/// the door's slideshow is measured the way the bodies' are.
#[wasm_bindgen]
pub fn doors() -> String {
    APP.with(|slot| {
        let Some(app) = slot.borrow().clone() else {
            return "[]".to_string();
        };
        let app = app.borrow();
        serde_json::Value::Array(
            app.game
                .doors
                .iter()
                .map(|d| {
                    serde_json::json!({
                        "id": d.id,
                        "leaf": d.leaf,
                        "hinge": d.hinge,
                        "angle": d.angle,
                        "vel": d.vel,
                        "drawn_angle": d.drawn_angle,
                        "age": d.age,
                    })
                })
                .collect(),
        )
        .to_string()
    })
}

/// Every **other** player the client has been told about, for the proofs.
/// `drawn` is where this client is drawing the body this frame, which is
/// what a picture shows; `position` is what the server last published.
#[wasm_bindgen]
pub fn players() -> String {
    APP.with(|slot| {
        let Some(app) = slot.borrow().clone() else {
            return "[]".to_string();
        };
        let app = app.borrow();
        serde_json::Value::Array(
            app.game
                .players
                .iter()
                .map(|p| {
                    serde_json::json!({
                        "client": p.client,
                        "position": p.position,
                        "drawn": p.drawn,
                        "velocity": p.velocity,
                        "yaw": p.yaw,
                        "mounted": p.mounted,
                        "distance": p.distance,
                    })
                })
                .collect(),
        )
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

/// The click a button makes. The page calls this for its own controls, so
/// every button in the game answers with the same tick.
#[wasm_bindgen]
pub fn ui_click() {
    if let Some(app) = APP.with(|slot| slot.borrow().clone()) {
        let audio = app.borrow().audio.clone();
        if let Some(audio) = audio {
            audio.play("ui_click", 0.5);
        }
    }
}

/// Play a sound by name. The page's controls use it, and so does a proof
/// that needs to know a sound is really playable.
#[wasm_bindgen]
pub fn play_sound(name: &str) -> bool {
    let Some(app) = APP.with(|slot| slot.borrow().clone()) else {
        return false;
    };
    let audio = app.borrow().audio.clone();
    audio.map(|a| a.play(name, 0.6)).unwrap_or(false)
}

/// The master volume, 0 to 1.
#[wasm_bindgen]
pub fn set_volume(volume: f32) {
    if let Some(app) = APP.with(|slot| slot.borrow().clone()) {
        let audio = app.borrow().audio.clone();
        if let Some(audio) = audio {
            audio.set_volume(volume);
        }
    }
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

/// The block the client holds at a world position, for proofs that need to
/// know what the client thinks is there. Air when the client does not have
/// the chunk.
#[wasm_bindgen]
pub fn block_at(x: i32, y: i32, z: i32) -> u16 {
    APP.with(|slot| {
        let Some(app) = slot.borrow().clone() else {
            return 0;
        };
        let app = app.borrow();
        app.game.store.block(x, y, z)
    })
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
