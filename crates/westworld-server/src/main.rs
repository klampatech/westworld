//! The westworld server: it serves the client and it owns the world.
//!
//! There is **no offline path** (D13): a single-player session is a server
//! session with one connected client. The client fetches the atlas manifest,
//! the block table, the atlas pixels and the chunks (D24); it decides nothing
//! about what a block is or what the country looks like.
//!
//! Endpoints:
//!
//! ```text
//! GET  /                      the page
//! GET  /client.js             the wasm glue
//! GET  /client.wasm           the client module
//! GET  /client_bg.wasm        the same module under the name the glue fetches
//! GET  /atlas.png             the generated atlas
//! GET  /atlas.json            the atlas manifest
//! GET  /blocks.json           the block table
//! GET  /chunk.bin?x=&z=       one chunk, in the wire format
//! POST /join                  a client joins: its id and where it stands
//! POST /edit                  break or place one block; the changed chunk comes back.
//!                            Breaking earns the block's item; placing spends one (D60).
//! GET  /edits?since=&client=  what has changed since a revision
//! GET  /crafts                the recipe table (shape and derived counts)
//! POST /craft                 answer a bench grid, or run one recipe; the
//!                             server owns the pack and the answer
//! GET  /board?client=         the town's board: its postings, read at the
//!                             board — the server measures the reach and
//!                             refuses if the player is not at it
//! POST /board/accept          take a posting; the server decides, the file
//!                             is saved before the answer, and the world
//!                             changes because the server changed it
//! POST /mount                 get on a horse; the server decides
//! POST /dismount              get off it
//! GET  /survival?client=      this client's hunger, thirst, stamina, deaths, pack
//! POST /drink                 drink; the server measures the water in reach
//! POST /eat                   eat one of an item from the pack; the server decides
//! GET  /animals               every animal the server owns
//! POST /hit                   swing at the nearest animal; the server decides
//! GET  /entities              every horse, and who is riding it
//! GET  /models/horse.json     the generated horse model
//! GET  /models/rider.json     the generated rider model
//! GET  /models/rider/rider-rigged.glb   the rigged rider (D126)
//! GET  /models/townsman.json  the generated townsman model
//! GET  /models/townsman/townsman-rigged.glb   the rigged townsman (D128)
//! GET  /models/animal/animal-rigged.glb       the rigged herd ox (D130)
//! GET  /models/revolver/revolver-rigged.glb   the single-action revolver (D140)
//! GET  /models/branding-iron/branding-iron-rigged.glb   the ranch hand's iron (D143)
//! GET  /models/cattleman-hat/cattleman-hat-rigged.glb   the cattleman's hat (D143)
//! GET  /models/brand-<symbol>/brand-<symbol>-rigged.glb   the herd's four brands (D143)
//! GET  /models/player.json    the generated standing player model
//! GET  /models/animal.json    the generated animal model
//! GET  /sounds.json           the sound manifest
//! GET  /sounds/<name>.wav     one synthesised sound
//! ```
//!
//! **The server owns the edits** (D32): the client says what it wants and the
//! server decides. The edit is written to the world's edit log *before* it is
//! reported as done (D35), so a hole the server cannot remember is never
//! reported as a hole.

mod animals;
mod board;
mod claims;
mod climate;
mod clock;
mod doors;
mod drive;
mod horses;
mod inventory;
mod npc;
mod player_file;
mod session;
mod shop;
mod telegraph;
mod wire;
mod world_file;

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use axum::body::Bytes;
use axum::extract::{Path, Query, State};
use axum::http::{header, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::Router;
use serde::Deserialize;
use westworld_core::{
    block_def, block_table_json, item_for_block, recipe_table_json, EditRecord, ItemId, CHUNK_H,
    CHUNK_W,
};
use westworld_world::World;

use animals::Herd;
use board::{Board, BoardFile};
use climate::Climate;
use clock::Clock;
use doors::Doors;
use horses::Horses;
use inventory::Inventory;
use npc::Npc;
use player_file::{PlayerBook, PlayerFile};
use session::{InputMessage, Published, Session, CONSUME_TIMEOUT};
use shop::{Shop, ShopFile};
use wire::{Wire, WireFile};
use world_file::WorldFile;

/// The seed of the world this server serves. The world file records it too,
/// and a file whose seed is not this world's is refused rather than mixed in
/// (D35).
const WORLD_SEED: u64 = westworld_core::DEFAULT_SEED;

/// A client that has sent nothing for this long has gone (D43). A browser
/// tab that closes does not say goodbye, so the server notices by itself.
const CLIENT_TIMEOUT: Duration = Duration::from_secs(5);

/// How many ticks a new session is advanced before its position is published
/// to the client that joined: two seconds, enough for a body dropped at the
/// spawn point to land.
const SETTLE_TICKS: usize = 120;

struct AppState {
    world: Mutex<World>,
    /// Whether this country has a town — and therefore a board.
    town: bool,
    /// Where a joining player starts, when `--spawn` said so.
    spawn: Option<(i32, i32)>,
    /// `None` when the server was started with `--no-world`.
    file: Mutex<Option<WorldFile>>,
    edits: Mutex<EditLog>,
    clients: Mutex<HashMap<String, Instant>>,
    /// One session per client: the server owns the player (D30).
    sessions: Mutex<HashMap<String, Session>>,
    /// The horses: placed by the generator, owned by the server (D30).
    horses: Mutex<Horses>,
    /// The world's clock: the server owns the time of day.
    clock: Mutex<Clock>,
    /// The townsman who walks a daily schedule, if this country has one.
    npc: Mutex<Option<Npc>>,
    /// The saloon's swinging doors (D112's mechanism, roadmap F6): the
    /// server owns the angle, the spring and the flap, the way it owns the
    /// clock and the board. `None` when the country has no town or no
    /// saloon — the negative control like everything else the server owns.
    doors: Mutex<Option<Doors>>,
    /// The town's board: server-owned postings (Phase 1c, unit 1). A client
    /// reads it at the board and asks to take a posting; it decides nothing
    /// (D30/D32).
    board: Mutex<Board>,
    /// The board's file, when the world persists. `--no-world` takes it
    /// away, the way it takes the edit log.
    board_file: Mutex<Option<BoardFile>>,
    /// The wire (Phase 1c, unit 2): server-owned traffic between the town
    /// and the railhead. A message lands on the board when the server's
    /// clock says its time has come; the client decides nothing (D30).
    wire: Mutex<Wire>,
    /// The wire's file, when the world persists. `--no-world` takes it
    /// away, the way it takes the board's.
    wire_file: Mutex<Option<WireFile>>,
    /// The town's store (Phase 2, F1): server-owned prices and stock. A
    /// client reads the list at the counter and asks to trade; it decides
    /// nothing (D30/D32). `--no-town` takes the store with the town.
    shop: Mutex<Shop>,
    /// The store's file, when the world persists. `--no-world` and
    /// `--no-town` take it away, the way they take the board's.
    shop_file: Mutex<Option<ShopFile>>,
    /// The player book (Phase 2, F1): purses and goods that outlive the
    /// session that earned them. The server owns the book; a client is
    /// known by the id its browser keeps, and the book says what that id
    /// carries.
    players: Mutex<PlayerBook>,
    /// The player book's file, when the world persists. `--no-world` takes
    /// it away, the way it takes the edit log's.
    players_file: Mutex<Option<PlayerFile>>,
    /// The herd: the first animals to hunt, owned by the server (D30).
    /// A country feature — `--no-town` takes them with the town, the way
    /// every proof that counts entity triangles exactly stays exact.
    herd: Mutex<Herd>,
    /// The town's claim stakes (D145, roadmap F9): static bodies the server
    /// placed at startup on the plat's corners and publishes the way the herd
    /// and the dogs are published (D30). Empty when the country has no town —
    /// the negative control, not a missing feature.
    stakes: Vec<claims::Stake>,
    /// The surveyor's station (D146, roadmap F9): the theodolite he left
    /// standing where he laid the plat out. A static body placed at startup
    /// and published the way the stakes are (D30); empty with no town.
    stations: Vec<claims::Station>,
    /// The town's telegraph sounder (D147, roadmap F11): the instrument the
    /// wire lands on, standing at the foot of the town's own line. A static
    /// body placed at startup and published the same way (D30); empty with no
    /// town — a country with no town has no boardwalk and no line.
    sounders: Vec<telegraph::Sounder>,
    /// Where the generated models are on disk.
    models: PathBuf,
    /// Where the synthesised sounds are on disk.
    sounds: PathBuf,
    /// How far the server lies about where a player is, in blocks. `?desync=3`
    /// publishes a position three blocks from the truth; the simulation is
    /// not touched, so the client's correction is what moves it.
    desync: f32,
    /// Multiplies every survival drain. 0.0 is `--no-survival`: the stats
    /// stay full forever, which is the negative control (D38).
    survival_scale: f32,
    web: PathBuf,
    textures: PathBuf,
    client_dir: PathBuf,
}

/// The edits the server has applied, with the revision each one got. A client
/// asks what has changed since the revision it has seen; the usual answer is
/// an empty list, so asking on a timer costs nothing (D32).
#[derive(Default)]
struct EditLog {
    revision: u64,
    records: Vec<(u64, EditRecord)>,
}

#[derive(Debug, Deserialize)]
struct ChunkQuery {
    x: i32,
    z: i32,
}

#[derive(Debug, Deserialize)]
struct EditsQuery {
    #[serde(default)]
    since: u64,
    #[serde(default)]
    client: String,
}

#[derive(Debug, Deserialize)]
struct BoardQuery {
    #[serde(default)]
    client: String,
}

/// The store read's query: which client is at the counter (Phase 2, F1).
#[derive(Deserialize)]
struct ShopQuery {
    client: String,
}

#[derive(Debug, Deserialize)]
struct EditRequest {
    client: String,
    x: i32,
    y: i32,
    z: i32,
    /// `0` breaks the block; anything else places that block.
    block: u16,
}

#[tokio::main]
async fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let port: u16 = flag(&args, "--port")
        .and_then(|p| p.parse().ok())
        .unwrap_or(8080);
    let root = flag(&args, "--root").unwrap_or_else(|| ".".to_string());
    let release = !args.iter().any(|a| a == "--debug-client");
    let persist = !args.iter().any(|a| a == "--no-world");
    // `--no-town` takes the town off the country: the negative control for
    // every picture of the town (D38). The same seed, the same camera, and no
    // street — so a picture that still shows a street proves nothing.
    let town = !args.iter().any(|a| a == "--no-town");
    // `--spawn x,z` puts every joining player on one column instead of the
    // world's own spawn point. The server owns the player (D30), so a proof
    // that needs a camera somewhere cannot move the client and hope it
    // stays: it asks the server to start the body there. The y is the
    // ground's own, so the body is placed standing rather than dropped.
    let spawn_override = flag(&args, "--spawn").and_then(|s| parse_spawn(&s));
    let desync: f32 = flag(&args, "--desync")
        .and_then(|d| d.parse().ok())
        .unwrap_or(0.0);
    // `--no-survival` takes the hunger, thirst and stamina away: the stats
    // stay full forever, which is the negative control for every proof that
    // measures them (D38). `--survival-scale` runs the curves faster or
    // slower; a proof that wants to watch a body die of neglect does not
    // want to wait twenty minutes for it.
    let no_survival = args.iter().any(|a| a == "--no-survival");
    // `--no-animals` takes the herd away from a country that has its town:
    // the negative control for every proof that counts the herd (D38). The
    // herd is a country feature, so `--no-town` takes it away too — the
    // proofs that count entity triangles exactly run on `--no-town` worlds.
    let animals_on = !args.iter().any(|a| a == "--no-animals") && town;
    let survival_scale = if no_survival {
        0.0
    } else {
        flag(&args, "--survival-scale")
            .and_then(|s| s.parse().ok())
            .unwrap_or(1.0)
    };
    // `--no-horse` takes the horses away: the negative control for every
    // picture of a horse (D38). The same seed, the same camera, no horse.
    let horses_on = !args.iter().any(|a| a == "--no-horse");
    // `--no-npc` takes the townsman away: the negative control for every
    // picture of him (D38). The same seed, the same camera, no NPC.
    let npc_on = !args.iter().any(|a| a == "--no-npc");
    // `--hour` is the time of day the world starts at, and `--day-length` is
    // how many real seconds a whole day takes. A proof that wants to watch
    // the schedule change needs to start just before a stop and know how
    // long an hour is; a player wants the afternoon.
    let start_hour: f32 = flag(&args, "--hour")
        .and_then(|h| h.parse().ok())
        .unwrap_or(9.0);
    let day_length: f32 = flag(&args, "--day-length")
        .and_then(|d| d.parse().ok())
        .unwrap_or(1440.0);

    let root = PathBuf::from(root);
    let mut world = if town {
        World::new(WORLD_SEED)
    } else {
        World::without_town(WORLD_SEED)
    };

    // The world is a file, not a memory (D35): the generator brings the
    // country back and the log brings the holes back.
    let file = if persist {
        let path = root.join(".world/edits.wed");
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).expect("create the world directory");
        }
        match WorldFile::open(&path, WORLD_SEED) {
            Ok((file, opened)) => {
                world.apply_edits(&opened.records);
                println!(
                    "  world file   {} ({} edits{})",
                    path.display(),
                    opened.records.len(),
                    if opened.skipped_tail > 0 {
                        format!(", {} bytes of torn tail dropped", opened.skipped_tail)
                    } else {
                        String::new()
                    }
                );
                Some(file)
            }
            Err(e) => panic!("the world file cannot be opened: {e}"),
        }
    } else {
        println!("  world file   none (--no-world): edits will not survive a restart");
        None
    };

    // The horses are placed from the town's hitching rails, so they are
    // spawned while the world is still in hand.
    let horses = Horses::spawn(&mut world, horses_on);
    // The townsman is placed on the doorstep his schedule says he is at when
    // the world starts, which is also why he is spawned here: the generator's
    // town is in hand and nothing else will be able to see it.
    let clock = Clock::new(start_hour, day_length);
    // The board (Phase 1c): server-owned postings, seeded once and then the
    // file is the truth — the same rule the edit log lives by (D35), for the
    // board's own state. `--no-town` takes the board with the town;
    // `--no-world` keeps it in memory, the way it keeps the edits.
    let (board, board_file) = if !town {
        println!("  board        none (--no-town): the negative control");
        (Board::default(), None)
    } else if persist {
        let path = root.join(".world/board.json");
        match BoardFile::open(&path, WORLD_SEED) {
            Ok((file, Some(loaded))) => {
                let (open, taken) = loaded.counts();
                println!(
                    "  board        {} ({} postings: {} open, {} taken)",
                    path.display(),
                    loaded.postings().len(),
                    open,
                    taken
                );
                (loaded, Some(file))
            }
            Ok((file, None)) => {
                let seeded = Board::seeded(clock.day());
                file.save(&seeded)
                    .expect("the board is written down before it is reported");
                println!(
                    "  board        {} (seeded, {} postings)",
                    path.display(),
                    seeded.postings().len()
                );
                (seeded, Some(file))
            }
            Err(e) => panic!("the board file cannot be opened: {e}"),
        }
    } else {
        let seeded = Board::seeded(clock.day());
        println!(
            "  board        seeded in memory (--no-world): postings will not survive a restart"
        );
        (seeded, None)
    };
    // The wire (Phase 1c, unit 2): server-owned traffic between the town
    // and the railhead — the far end of the line that runs out of the
    // town's west boardwalk. Messages land on the board when the clock says
    // their time has come; `--no-town` takes the wire with the town, and
    // `--no-world` keeps it in memory, the way it keeps the board's.
    let (wire, wire_file) = if !town {
        println!("  wire         none (--no-town): the negative control");
        (Wire::default(), None)
    } else if persist {
        let path = root.join(".world/wire.json");
        match WireFile::open(&path, WORLD_SEED) {
            Ok((file, Some(loaded))) => {
                let mut w = Wire::default();
                w.restore(loaded);
                println!(
                    "  wire         {} ({} messages, {} in flight)",
                    path.display(),
                    w.messages().len(),
                    w.in_flight()
                );
                (w, Some(file))
            }
            Ok((file, None)) => {
                let seeded = Wire::seeded(clock.abs_hours());
                file.save(&seeded)
                    .expect("the wire is written down before it is reported");
                println!(
                    "  wire         {} (seeded, {} messages in flight, landing in {} h)",
                    path.display(),
                    seeded.in_flight(),
                    wire::WIRE_TRAVEL_HOURS
                );
                (seeded, Some(file))
            }
            Err(e) => panic!("the wire file cannot be opened: {e}"),
        }
    } else {
        let seeded = Wire::seeded(clock.abs_hours());
        println!(
            "  wire         seeded in memory (--no-world): traffic will not survive a restart"
        );
        (seeded, None)
    };
    // The store (Phase 2, F1): server-owned prices and stock, the counter
    // at the general store's door. `--no-town` takes the store with the
    // town — the same negative control the board and the wire use;
    // `--no-world` keeps it in memory, the way it keeps theirs.
    let (shop, shop_file) = if !town {
        println!("  shop         none (--no-town): the negative control");
        (Shop::default(), None)
    } else if persist {
        let path = root.join(".world/shop.json");
        match ShopFile::open(&path, WORLD_SEED) {
            Ok((file, Some(loaded))) => {
                println!(
                    "  shop         {} ({} rows, shelves delivered day {})",
                    path.display(),
                    loaded.rows().len(),
                    loaded.restocked_day()
                );
                (loaded, Some(file))
            }
            Ok((file, None)) => {
                let seeded = Shop::seeded();
                file.save(&seeded)
                    .expect("the store is written down before it is reported");
                println!(
                    "  shop         {} (seeded, {} rows)",
                    path.display(),
                    seeded.rows().len()
                );
                (seeded, Some(file))
            }
            Err(e) => panic!("the store file cannot be opened: {e}"),
        }
    } else {
        let seeded = Shop::seeded();
        println!("  shop         seeded in memory (--no-world): stock will not survive a restart");
        (seeded, None)
    };
    // The player book (Phase 2, F1): purses and goods that outlive the
    // session that earned them. The book belongs to the world, not to the
    // town — a purse is a fact about a player, wherever they stand — so
    // only `--no-world` takes it away.
    let (player_book, players_file) = if persist {
        let path = root.join(".world/players.json");
        match PlayerFile::open(&path, WORLD_SEED) {
            Ok((file, Some(book))) => {
                println!(
                    "  players      {} ({} purses on the book)",
                    path.display(),
                    book.len()
                );
                (book, Some(file))
            }
            Ok((file, None)) => {
                println!(
                    "  players      {} (empty — the first join mints a purse)",
                    path.display()
                );
                (PlayerBook::new(), Some(file))
            }
            Err(e) => panic!("the player file cannot be opened: {e}"),
        }
    } else {
        println!("  players      in memory (--no-world): purses will not survive a restart");
        (PlayerBook::new(), None)
    };
    // He is told where the horses are, so his first route is planned round
    // them exactly as every later one is.
    let horse_positions: Vec<[f32; 3]> = horses.all().iter().map(|h| h.position).collect();
    let npc = Npc::spawn(&mut world, npc_on, &clock, &horse_positions);
    // The saloon's swinging doors (D112's mechanism, roadmap F6): built
    // from the town's own plan while the world is still in hand — the
    // saloon's door opening is the plan's, and the jambs are the opening's
    // edges. `--no-town` takes the doors with the town, the way it takes the
    // board and the shop: the negative control like everything else the
    // server owns.
    let doors = if town {
        Doors::from_town(&world.town().expect("the town is in hand").buildings)
    } else {
        None
    };
    // The herd is placed from the world's own seed, around the country's
    // spawn point, while the world is still in hand.
    let herd = Herd::spawn(&mut world, animals_on);
    // The drive's trail (D144, roadmap F8): the town's west edge marked
    // through the spawn into the open country. The trail is the country's
    // own — it goes down with `--no-town`, the way the herd does, because a
    // drive from a town that is not there is a drive to nowhere.
    let trail = if town {
        drive::place_trail(&mut world)
    } else {
        0
    };
    // The town's claim stakes (D145, roadmap F9): the plat, staked at the
    // pad's own corners. The stakes are the country's own — they go down with
    // `--no-town`, the way the herd and the trail do.
    let stakes = if town {
        claims::place(&mut world)
    } else {
        Vec::new()
    };
    // The surveyor's station (D146, roadmap F9): the instrument he left
    // standing off the plat's corner. It goes down with `--no-town` the same
    // way the stakes do.
    let stations = if town {
        claims::place_station(&mut world)
    } else {
        Vec::new()
    };
    // The town's telegraph sounder (D147, roadmap F11): the instrument the
    // wire lands on, at the foot of the town's own line. It goes down with
    // `--no-town` the same way the stakes and the station do.
    let sounders = if town {
        telegraph::place(&mut world)
    } else {
        Vec::new()
    };

    let state = Arc::new(AppState {
        world: Mutex::new(world),
        town,
        spawn: spawn_override,
        file: Mutex::new(file),
        edits: Mutex::new(EditLog::default()),
        clients: Mutex::new(HashMap::new()),
        sessions: Mutex::new(HashMap::new()),
        horses: Mutex::new(horses),
        clock: Mutex::new(clock),
        npc: Mutex::new(npc),
        doors: Mutex::new(doors),
        board: Mutex::new(board),
        board_file: Mutex::new(board_file),
        wire: Mutex::new(wire),
        wire_file: Mutex::new(wire_file),
        shop: Mutex::new(shop),
        shop_file: Mutex::new(shop_file),
        players: Mutex::new(player_book),
        players_file: Mutex::new(players_file),
        herd: Mutex::new(herd),
        stakes,
        stations,
        sounders,
        models: root.join("assets/models"),
        sounds: root.join("assets/sounds"),
        desync,
        web: root.join("assets/web"),
        textures: root.join("assets/textures"),
        survival_scale,
        // The dev server serves the **release** client by default: a debug
        // wasm is eight times the size and seven times the work, and the
        // mesher runs on the browser's main thread (D33).
        client_dir: root.join(if release {
            "target/wasm-release"
        } else {
            "target/wasm-debug"
        }),
    });

    let app = Router::new()
        .route("/", get(index))
        .route("/client.js", get(client_js))
        .route("/client.wasm", get(client_wasm))
        .route("/client_bg.wasm", get(client_wasm))
        .route("/atlas.png", get(atlas_png))
        .route("/atlas.json", get(atlas_json))
        .route("/blocks.json", get(blocks_json))
        .route("/chunk.bin", get(chunk_bin))
        .route("/join", post(join))
        .route("/edit", post(edit))
        .route("/edits", get(edits))
        .route("/crafts", get(crafts))
        .route("/craft", post(craft))
        .route("/board", get(board_read))
        .route("/board/accept", post(board_accept))
        .route("/shop", get(shop_read))
        .route("/shop/buy", post(shop_buy))
        .route("/shop/sell", post(shop_sell))
        .route("/input", post(input))
        .route("/players", get(players))
        .route("/entities", get(entities))
        .route("/mount", post(mount))
        .route("/dismount", post(dismount))
        .route("/survival", get(survival))
        .route("/drink", post(drink))
        .route("/eat", post(eat))
        .route("/animals", get(animals))
        .route("/dogs", get(dogs))
        .route("/hit", post(hit))
        .route("/models/horse.json", get(model_horse))
        .route("/models/rider.json", get(model_rider))
        .route("/models/townsman.json", get(model_townsman))
        .route(
            "/models/townsman/townsman-rigged.glb",
            get(model_townsman_glb),
        )
        .route("/models/player.json", get(model_player))
        .route("/models/animal.json", get(model_animal))
        .route("/models/horse/horse-rigged.glb", get(model_horse_glb))
        .route("/models/rider/rider-rigged.glb", get(model_rider_glb))
        .route("/models/animal/animal-rigged.glb", get(model_animal_glb))
        .route(
            "/models/revolver/revolver-rigged.glb",
            get(model_revolver_glb),
        )
        .route(
            "/models/saloon-door/saloon-door-rigged.glb",
            get(model_saloon_door_glb),
        )
        .route(
            "/models/branding-iron/branding-iron-rigged.glb",
            get(model_branding_iron_glb),
        )
        .route(
            "/models/cattleman-hat/cattleman-hat-rigged.glb",
            get(model_cattleman_hat_glb),
        )
        .route(
            "/models/brand-ring/brand-ring-rigged.glb",
            get(model_brand_ring_glb),
        )
        .route(
            "/models/brand-bar/brand-bar-rigged.glb",
            get(model_brand_bar_glb),
        )
        .route(
            "/models/brand-star/brand-star-rigged.glb",
            get(model_brand_star_glb),
        )
        .route(
            "/models/brand-cross/brand-cross-rigged.glb",
            get(model_brand_cross_glb),
        )
        .route(
            "/models/cattle-dog/cattle-dog-rigged.glb",
            get(model_cattle_dog_glb),
        )
        .route(
            "/models/claim-stake/claim-stake-rigged.glb",
            get(model_claim_stake_glb),
        )
        .route(
            "/models/survey-theodolite/survey-theodolite-rigged.glb",
            get(model_survey_theodolite_glb),
        )
        .route(
            "/models/telegraph-sounder/telegraph-sounder-rigged.glb",
            get(model_telegraph_sounder_glb),
        )
        .route("/sounds.json", get(sounds_json))
        .route("/sounds/{name}", get(sound_file))
        .with_state(state.clone());

    // The server's own clock: sixty ticks a second, one input per tick, for
    // every session (D30).
    //
    // **Lock order.** The locks in `AppState` are always taken in one
    // order — `sessions`, `world`, `horses`, `clock`, `npc`, `doors` — by
    // every holder, including this task. Two tasks that take two locks in
    // different orders deadlock the moment they interleave, and that is
    // exactly what happened when blocks were placed quickly: the ticker
    // held `sessions` and waited for `world`, while `/edit` held `world`
    // and waited for `sessions`. Nothing timed out; the server simply
    // stopped.
    let ticker = state.clone();
    tokio::spawn(async move {
        let mut interval = tokio::time::interval(Duration::from_micros(16_667));
        loop {
            interval.tick().await;
            let mut sessions = ticker
                .sessions
                .lock()
                .expect("the sessions lock is not poisoned");
            let mut world = ticker.world.lock().expect("the world lock is not poisoned");
            // The west's climate, read off the clock (D59): the sun's share
            // of the hour, the storm's share of the day. The server owns
            // both, and every body in the country feels the same sky.
            let climate = Climate::new(
                ticker
                    .clock
                    .lock()
                    .expect("the clock lock is not poisoned")
                    .hour(),
            );
            let sun = climate.sun();
            let storm = climate.storm_exposure();
            let weather_thirst = climate.thirst_multiplier();
            for session in sessions.values_mut() {
                session.set_weather_thirst(weather_thirst);
                session.tick(&mut world, sun, storm);
            }
            // A ridden horse goes where its rider is: the horse *is* the
            // rider's body, published for everybody else to draw.
            let mut horses = ticker
                .horses
                .lock()
                .expect("the horses lock is not poisoned");
            for session in sessions.values() {
                if let Some(id) = session.mounted() {
                    let state = session.sim.state();
                    horses.follow(id, state.position, state.velocity, session.yaw());
                }
            }
            // The herd wanders on the same sixty-hertz clock as everyone
            // else (D30): an animal is a body the server owns.
            let mut herd = ticker.herd.lock().expect("the herd lock is not poisoned");
            herd.tick(&mut world);
            // The world's clock, and the townsman who schedules against it.
            // He is ticked on the same clock as the sessions, so his walk is
            // the same sixty ticks a second a player's is.
            let mut clock = ticker.clock.lock().expect("the clock lock is not poisoned");
            clock.advance(westworld_sim::TICK);
            // The townsman plans round the horses, and the horses are in
            // hand: a horse is a body the server owns, not a block, so
            // nothing else can tell him where they are.
            let horse_positions: Vec<[f32; 3]> = horses.all().iter().map(|h| h.position).collect();
            let mut npc = ticker.npc.lock().expect("the npc lock is not poisoned");
            if let Some(npc) = npc.as_mut() {
                npc.tick(&mut world, &clock, &horse_positions);
            }
            // The jobs settle on the same sixty-hertz clock (Phase 2, F2):
            // a reach measured against where the *server* says the body is
            // (D32), and a job whose count is met paid into the purse —
            // both books written down before the next answer reports them
            // (D35's rule). The locks ride the canonical order: the board
            // after the clock, the players last. A job whose pay does not
            // fit the purse waits for room — the next tick retries, and a
            // spend makes room; the settle never pays into a full purse.
            if ticker.town {
                let mut board = ticker.board.lock().expect("the board lock is not poisoned");
                let mut changed = false;
                // The reach: every body measured against its own job's
                // place — the objective's own point and radius.
                for (cid, session) in sessions.iter() {
                    let who = session.player().unwrap_or(cid.as_str());
                    if let Some((x, z, radius)) = board.reach_target(who) {
                        let pos = session.sim.state().position;
                        let dx = pos[0] - x;
                        let dz = pos[2] - z;
                        if (dx * dx + dz * dz).sqrt() <= radius && board.note_reached(who) {
                            changed = true;
                        }
                    }
                }
                // The settle: a job whose count is met pays.
                let mut dues: Vec<(String, u32, u32)> = Vec::new();
                for (cid, session) in sessions.iter() {
                    let who = session.player().unwrap_or(cid.as_str());
                    if let Some((pid, pay)) = board.due(who) {
                        dues.push((who.to_string(), pid, pay));
                    }
                }
                let mut paid: Vec<String> = Vec::new();
                for (who, pid, pay) in dues {
                    let fits = sessions.iter_mut().any(|(cid, s)| {
                        let k = s.player().unwrap_or(cid.as_str());
                        k == who && s.inventory_mut().add(westworld_core::COIN, pay).is_some()
                    });
                    if fits {
                        board.mark_paid(pid);
                        changed = true;
                        paid.push(who);
                    }
                }
                if changed {
                    if let Some(file) = ticker
                        .board_file
                        .lock()
                        .expect("the board file lock is not poisoned")
                        .as_ref()
                    {
                        if let Err(e) = file.save(&board) {
                            eprintln!("the board could not be written down: {e}");
                        }
                    }
                }
                if !paid.is_empty() {
                    // The purse changed: the book is written down before the
                    // next answer reports it (D35's rule).
                    let mut book = ticker
                        .players
                        .lock()
                        .expect("the players lock is not poisoned");
                    for who in &paid {
                        if let Some((_, s)) = sessions
                            .iter()
                            .find(|(cid, s)| s.player().unwrap_or(cid.as_str()) == who.as_str())
                        {
                            book.put(who.clone(), s.inventory().clone());
                        }
                    }
                    if let Some(file) = ticker
                        .players_file
                        .lock()
                        .expect("the players file lock is not poisoned")
                        .as_ref()
                    {
                        if let Err(e) = file.save(&book) {
                            eprintln!("the purse could not be written down: {e}");
                        }
                    }
                }
            }
            // The saloon's doors (D112's mechanism, roadmap F6): the bodies
            // that can walk — the players and the townsman — are the doors'
            // pushers, and the doors are ticked last of all, the way the
            // lock order says. The spring and the flap run on the same
            // sixty-hertz clock as everything else the server owns.
            let mut doors = ticker.doors.lock().expect("the doors lock is not poisoned");
            if let Some(doors) = doors.as_mut() {
                let mut bodies: Vec<([f32; 3], [f32; 3])> = sessions
                    .values()
                    .map(|s| {
                        let st = s.sim.state();
                        (st.position, st.velocity)
                    })
                    .collect();
                if let Some(npc) = npc.as_ref() {
                    let p = npc.published();
                    bodies.push((p.position, p.velocity));
                }
                doors.tick(westworld_sim::TICK, &bodies);
            }
        }
    });

    let addr = format!("0.0.0.0:{port}");
    let listener = tokio::net::TcpListener::bind(&addr)
        .await
        .unwrap_or_else(|e| panic!("cannot listen on {addr}: {e}"));
    println!("westworld server on http://localhost:{port}");
    println!("  world seed   {WORLD_SEED}");
    println!(
        "  town         {}",
        if town {
            "on"
        } else {
            "off (--no-town): the negative control"
        }
    );
    println!(
        "  client       {}",
        if release { "release" } else { "debug" }
    );
    println!("  horses       {}", {
        let horses = state.horses.lock().expect("the horses lock");
        if !horses_on {
            "off (--no-horse): the negative control".to_string()
        } else if horses.is_empty() {
            "none: this country has no hitching rail to stand at".to_string()
        } else {
            format!("{} at the hitching rails", horses.len())
        }
    });
    if let Some((x, z)) = spawn_override {
        println!("  spawn        {x},{z} (--spawn): every player starts on that column");
    }
    println!("  survival     {}", {
        if no_survival {
            "off (--no-survival): the negative control".to_string()
        } else if survival_scale != 1.0 {
            format!("scale {survival_scale} (--survival-scale)")
        } else {
            "on: hunger, thirst, stamina and heat run on the server's clock".to_string()
        }
    });
    println!(
        "  climate      sun {:.2} of the hour, dust storm {}",
        Climate::new(start_hour).sun(),
        if Climate::new(start_hour).storming() {
            "blowing"
        } else {
            "not blowing"
        }
    );
    println!(
        "  clock        {} now, a day is {:.0} real seconds",
        clock_label(&state),
        day_length
    );
    println!("  npc          {}", {
        let npc = state.npc.lock().expect("the npc lock");
        match npc.as_ref() {
            None if !npc_on => "off (--no-npc): the negative control".to_string(),
            None => "none: this country has no town to walk about in".to_string(),
            Some(n) => format!("the townsman, at the {}", n.published().stop),
        }
    });
    println!("  doors        {}", {
        let doors = state.doors.lock().expect("the doors lock");
        match doors.as_ref() {
            None => "none: no town, no saloon — the negative control".to_string(),
            Some(d) => format!("the saloon's {} leaves, pushed not clicked", d.leaf_count()),
        }
    });
    println!("  animals      {}", {
        let herd = state.herd.lock().expect("the herd lock");
        if !animals_on {
            "off (--no-animals, or --no-town): the negative control".to_string()
        } else if herd.published().is_empty() {
            "none: this country has no herd".to_string()
        } else {
            format!("{} wandering the country", herd.published().len())
        }
    });
    println!("  stakes       {}", {
        match state.stakes.is_empty() {
            true => "none: no town, no plat — the negative control".to_string(),
            false => format!("the plat is staked — {} corner stakes", state.stakes.len()),
        }
    });
    println!("  station      {}", {
        match state.stations.is_empty() {
            true => "none: no town, no surveyor — the negative control".to_string(),
            false => "the surveyor's theodolite stands off the plat's corner".to_string(),
        }
    });
    println!("  sounder      {}", {
        match state.sounders.is_empty() {
            true => "none: no town, no line — the negative control".to_string(),
            false => "the town's wire lands on a sounder at the foot of the line".to_string(),
        }
    });
    println!("  dogs         {}", {
        let herd = state.herd.lock().expect("the herd lock");
        match herd.published_dogs().is_empty() {
            true => "none: no herd, no drive — the negative control".to_string(),
            false => format!(
                "{} working the herd, on a trail of {} markers",
                herd.published_dogs().len(),
                trail
            ),
        }
    });
    axum::serve(listener, app).await.expect("the server runs");
}

fn flag(args: &[String], name: &str) -> Option<String> {
    args.iter()
        .position(|a| a == name)
        .and_then(|i| args.get(i + 1))
        .cloned()
}

/// `--spawn x,z` parses as a point and lands on the **cell that contains
/// it**: the body starts at that cell's centre, the column semantics the
/// override has always had. Decimals used to fail the parse silently and
/// the server fell back to its own spawn point — a proof that asked for a
/// camera on the boardwalk got one in the country, and measured the wrong
/// picture without a word of error (D116's first pass did exactly that).
/// The parse is total over what a camera argument can be, and a value that
/// is not two numbers is `None`, which the startup banner says is the
/// world's own spawn.
fn parse_spawn(s: &str) -> Option<(i32, i32)> {
    let (x, z) = s.split_once(',')?;
    let x = x.trim().parse::<f32>().ok()?.floor();
    let z = z.trim().parse::<f32>().ok()?.floor();
    Some((x as i32, z as i32))
}

#[cfg(test)]
mod spawn_tests {
    use super::parse_spawn;

    #[test]
    fn integers_keep_their_column() {
        assert_eq!(parse_spawn("37,38"), Some((37, 38)));
        assert_eq!(parse_spawn("-4, 9"), Some((-4, 9)));
    }

    #[test]
    fn decimals_land_on_the_cell_that_contains_them() {
        // The D116 trap: a decimal spawn used to parse as None and the
        // server quietly started every player at its own spawn point.
        assert_eq!(parse_spawn("40.5,56"), Some((40, 56)));
        assert_eq!(parse_spawn("29.3,45.6"), Some((29, 45)));
        assert_eq!(parse_spawn("-0.5,-0.5"), Some((-1, -1)));
    }

    #[test]
    fn garbage_is_none_and_the_banner_says_so() {
        assert_eq!(parse_spawn("thirty-seven"), None);
        assert_eq!(parse_spawn("37"), None);
        assert_eq!(parse_spawn("37,38,39"), None);
    }
}

/// The time of day, as the HUD shows it.
fn clock_label(state: &AppState) -> String {
    state
        .clock
        .lock()
        .expect("the clock lock is not poisoned")
        .label()
}

async fn index(State(state): State<Arc<AppState>>) -> Response {
    file(&state.web.join("index.html"), "text/html; charset=utf-8").await
}

async fn client_js(State(state): State<Arc<AppState>>) -> Response {
    file(
        &state.client_dir.join("client.js"),
        "application/javascript; charset=utf-8",
    )
    .await
}

async fn client_wasm(State(state): State<Arc<AppState>>) -> Response {
    file(&state.client_dir.join("client_bg.wasm"), "application/wasm").await
}

async fn atlas_png(State(state): State<Arc<AppState>>) -> Response {
    file(&state.textures.join("atlas.png"), "image/png").await
}

async fn atlas_json(State(state): State<Arc<AppState>>) -> Response {
    file(&state.textures.join("atlas.json"), "application/json").await
}

async fn blocks_json() -> Response {
    (
        [(header::CONTENT_TYPE, "application/json")],
        block_table_json(),
    )
        .into_response()
}

async fn chunk_bin(State(state): State<Arc<AppState>>, Query(q): Query<ChunkQuery>) -> Response {
    // The world is generated on demand and cached, so the cost of the country
    // is paid once (D26).
    let chunk = state
        .world
        .lock()
        .expect("the world lock is not poisoned")
        .chunk(q.x, q.z);
    (
        [(header::CONTENT_TYPE, "application/octet-stream")],
        chunk.encode(),
    )
        .into_response()
}

/// A client joins. It is given an id and told where it stands; the id is what
/// every later request has to carry, so a client the server has never seen
/// cannot change the world. A session is created for it: the server owns the
/// player from the first tick (D30).
///
/// The join may carry a **player id** (Phase 2, F1): the token the browser
/// keeps between visits. A known id is met with the pack the server's book
/// says it carries — the purse and the goods survive the restart — and a new
/// one is minted a starting purse, written down before the join is reported
/// (D35's rule). The mint is the server's (D30): a client never writes the
/// book, and no join ever mints a coin on the client's say-so. An empty or
/// id-less join is the ephemeral case every proof before F1 used: a session
/// with a pack that dies with it.
async fn join(State(state): State<Arc<AppState>>, body: Bytes) -> Response {
    // The player id, if the join carries one. A malformed body is the
    // ephemeral join, not an error: every client before F1 posted `{}`, and
    // a join that cannot be read is a join with no name on it.
    let player: Option<String> = serde_json::from_slice::<serde_json::Value>(&body)
        .ok()
        .and_then(|v| {
            v.get("player")
                .and_then(|p| p.as_str())
                .filter(|s| player_file::valid_player_id(s))
                .map(String::from)
        });
    // The purse (Phase 2, F1): worked out **before** the session exists, so
    // the book is the server's first word about who this player is. A known
    // id carries its pack back; a new one is minted a starting purse and
    // written down before the join answers.
    let known_pack = if let Some(pid) = &player {
        let known = {
            let book = state
                .players
                .lock()
                .expect("the players lock is not poisoned");
            book.get(pid).cloned()
        };
        match known {
            Some(pack) => Some(pack),
            None => {
                let mut pack = Inventory::new();
                pack.add(westworld_core::COIN, shop::STARTING_PURSE)
                    .expect("the starting purse fits the cap");
                let mut book = state
                    .players
                    .lock()
                    .expect("the players lock is not poisoned");
                book.put(pid.clone(), pack.clone());
                if let Some(file) = state
                    .players_file
                    .lock()
                    .expect("the players file lock is not poisoned")
                    .as_ref()
                {
                    if let Err(e) = file.save(&book) {
                        return refuse(&format!("the purse could not be written down: {e}"));
                    }
                }
                Some(pack)
            }
        }
    } else {
        None
    };
    let id = new_client_id(&state);
    // `sessions` before `world`: the canonical lock order (see the ticker).
    let position = {
        let mut sessions = state
            .sessions
            .lock()
            .expect("the sessions lock is not poisoned");
        let mut world = state.world.lock().expect("the world lock is not poisoned");
        let spawn = match state.spawn {
            Some((x, z)) => {
                let ground = world.ground_height(x, z);
                [x as f64 + 0.5, ground as f64 + 1.0, z as f64 + 0.5]
            }
            None => world.spawn(),
        };
        let spawn = [spawn[0] as f32, spawn[1] as f32, spawn[2] as f32];
        let mut session = Session::new(&mut world, spawn, state.survival_scale);
        // The player's name on the session, and the pack the book gave it.
        if let Some(pid) = &player {
            session.set_player(pid.clone());
        }
        if let Some(pack) = known_pack {
            *session.inventory_mut() = pack;
        }
        // The server owns the player, so the position it publishes is one the
        // client can start from: the body is allowed to land on the ground
        // before it is announced. A client told to start in mid-air would
        // spend its first second being corrected for a fall the server had
        // already finished (D30).
        for _ in 0..SETTLE_TICKS {
            // The settle ticks run the body's needs with the sky the server
            // owns: a body that settles into the ground should not also
            // settle into a thirst curve it never felt (D59).
            session.tick(&mut world, 0.0, 1.0);
        }
        let position = session.published(0.0).position;
        sessions.insert(id.clone(), session);
        position
    };
    state
        .clients
        .lock()
        .expect("the clients lock is not poisoned")
        .insert(id.clone(), Instant::now());
    (
        [(header::CONTENT_TYPE, "application/json")],
        serde_json::json!({ "client": id, "position": position }).to_string(),
    )
        .into_response()
}

/// The client's inputs. The server consumes them on its own clock and
/// answers with where the player actually is, and **the number of the last
/// input it consumed** — so the client can compare its own answer for that
/// same input with the server's (D30).
async fn input(State(state): State<Arc<AppState>>, body: Bytes) -> Response {
    #[derive(Deserialize)]
    struct InputRequest {
        client: String,
        inputs: Vec<InputMessage>,
    }
    let request: InputRequest = match serde_json::from_slice(&body) {
        Ok(r) => r,
        Err(e) => return refuse(&format!("the inputs are not JSON: {e}")),
    };
    if !touch_client(&state, &request.client) {
        return refuse("a client that never joined cannot move a player");
    }
    let wanted = request.inputs.iter().map(|i| i.seq).max();
    {
        let mut sessions = state
            .sessions
            .lock()
            .expect("the sessions lock is not poisoned");
        let Some(session) = sessions.get_mut(&request.client) else {
            return refuse("this client has no player");
        };
        session.enqueue(&request.inputs);
    }

    // Wait for the server's own clock to consume the batch. The wait is what
    // makes the answer an authority rather than an echo.
    if let Some(wanted) = wanted {
        let deadline = Instant::now() + CONSUME_TIMEOUT;
        loop {
            {
                let sessions = state
                    .sessions
                    .lock()
                    .expect("the sessions lock is not poisoned");
                if let Some(session) = sessions.get(&request.client) {
                    if session.last_seq().unwrap_or(0) >= wanted {
                        break;
                    }
                }
            }
            if Instant::now() >= deadline {
                break;
            }
            tokio::time::sleep(Duration::from_millis(2)).await;
        }
    }

    let published: Option<Published> = {
        let sessions = state
            .sessions
            .lock()
            .expect("the sessions lock is not poisoned");
        sessions
            .get(&request.client)
            .map(|session| session.published(state.desync))
    };
    match published {
        Some(published) => (
            [(header::CONTENT_TYPE, "application/json")],
            serde_json::to_string(&published).unwrap_or_else(|_| "{}".to_string()),
        )
            .into_response(),
        None => refuse("this client has no player"),
    }
}

/// Where every player the server knows about is. A second client draws the
/// first one's body from this.
async fn players(State(state): State<Arc<AppState>>) -> Response {
    let sessions = state
        .sessions
        .lock()
        .expect("the sessions lock is not poisoned");
    let list: Vec<serde_json::Value> = sessions
        .iter()
        .map(|(id, session)| {
            let published = session.published(0.0);
            serde_json::json!({
                "client": id,
                "position": published.position,
                "velocity": published.velocity,
                "grounded": published.grounded,
                // The heading and the horse: a body drawn without them is a
                // statue that always faces north, and a rider drawn twice —
                // once here and once on the horse — is two men on one horse.
                "yaw": session.yaw(),
                "mounted": published.mounted,
            })
        })
        .collect();
    (
        [(header::CONTENT_TYPE, "application/json")],
        serde_json::json!({ "players": list }).to_string(),
    )
        .into_response()
}

fn new_client_id(state: &AppState) -> String {
    let mut clients = state
        .clients
        .lock()
        .expect("the clients lock is not poisoned");
    // Clients that have gone are forgotten (D43).
    let now = Instant::now();
    clients.retain(|_, seen| now.duration_since(*seen) < CLIENT_TIMEOUT);
    let n = clients.len() as u64;
    format!("c{:x}-{:x}", now.elapsed().as_nanos() as u64, n)
}

/// Every horse the server owns, and who is riding it. A second client draws
/// the first one's horse from this.
async fn entities(State(state): State<Arc<AppState>>) -> Response {
    // `world`, then `horses`, then `herd`, then `clock`, then `npc`: the
    // canonical lock order. This handler used to take `npc` before `clock`,
    // which is the inversion that deadlocked it against the ticker whenever
    // a client polled while the townsman was being ticked.
    //
    // Where the town is, so the client can turn the town's ambience up as
    // the player walks into it. The client decides nothing about where a
    // town stands (D24); `--no-town` publishes nothing at all, which is the
    // same negative control the town's pictures use.
    let town = {
        let world = state.world.lock().expect("the world lock is not poisoned");
        world.town().map(|_| {
            serde_json::json!({
                "x": (westworld_world::town::STREET_X0 + westworld_world::town::STREET_X1) as f32 / 2.0 + 0.5,
                "z": (westworld_world::town::STREET_Z0 + westworld_world::town::STREET_Z1) as f32 / 2.0 + 0.5,
            })
        })
    };
    // Where the board stands, so the client can tell the player where to
    // walk to read it (Phase 1c). The server still decides whether they may
    // read it — `GET /board` measures the reach against where *it* says the
    // player is (D32) — and `--no-town` publishes no board, the same
    // negative control the town's ambience uses.
    let board = town.as_ref().map(|_| {
        let (bx, bz) = board_face();
        serde_json::json!({ "x": bx, "z": bz })
    });
    // Where the store stands (Phase 2, F1), published the same way: the
    // client tells the player where to walk, and the server still measures
    // the reach against where *it* says the player is (D32). `--no-town`
    // publishes no store, the negative control the board uses.
    let shop = town.as_ref().map(|_| {
        let (sx, sz) = shop_face();
        serde_json::json!({ "x": sx, "z": sz, "name": westworld_world::town::SHOP_NAME })
    });
    // What E can open and how far it reaches (roadmap F29): the usable
    // places the server publishes, each with the reach its own endpoint
    // measures, so the client's prompt can never promise what a
    // validation would refuse. The mount reach goes with them: it is the
    // constant the mount handler measures with, and the horses move, so
    // they stay in their own list. `--no-town` publishes no usable
    // places, the negative control the board and the shop use.
    let usable = town.as_ref().map(|_| usable_places());
    let horses = state
        .horses
        .lock()
        .expect("the horses lock is not poisoned");
    let herd = state.herd.lock().expect("the herd lock is not poisoned");
    let clock = state.clock.lock().expect("the clock lock is not poisoned");
    let npc = state.npc.lock().expect("the npc lock is not poisoned");
    // The saloon's doors (D112's mechanism, roadmap F6): the server owns the
    // angle, the spring and the flap, and the client draws the angle it is
    // told (D24). `--no-town` publishes no doors: the negative control like
    // the board's and the shop's.
    let doors = state.doors.lock().expect("the doors lock is not poisoned");
    let door_list: Vec<serde_json::Value> = doors
        .as_ref()
        .map(|d| d.published())
        .unwrap_or_default()
        .iter()
        .map(|l| {
            serde_json::json!({
                "id": l.id,
                "leaf": l.leaf,
                "hinge": l.hinge,
                "angle": l.angle,
                "vel": l.vel,
            })
        })
        .collect();
    let list: Vec<serde_json::Value> = horses
        .all()
        .iter()
        .map(|h| {
            let p = h.published();
            serde_json::json!({
                "id": p.id,
                "position": p.position,
                "yaw": p.yaw,
                "velocity": p.velocity,
                "distance": p.distance,
                "rider": p.rider,
            })
        })
        .collect();
    // The townsman, and the clock his day is scheduled against. The client
    // draws what it is told (D24) and decides neither where he is nor what
    // time it is.
    let npcs: Vec<serde_json::Value> = npc
        .as_ref()
        .map(|n| {
            let p = n.published();
            vec![serde_json::json!({
                "id": p.id,
                "position": p.position,
                "yaw": p.yaw,
                "velocity": p.velocity,
                "distance": p.distance,
                "stop": p.stop,
                "walking": p.walking,
                "hour": p.hour,
            })]
        })
        .unwrap_or_default();
    // The herd: the first animals to hunt, owned by the server (D30). A
    // country with no herd publishes an empty list, which is the negative
    // control (D38), not a missing feature.
    let animals: Vec<serde_json::Value> = herd
        .published()
        .iter()
        .map(|a| {
            serde_json::json!({
                "id": a.id,
                "position": a.position,
                "yaw": a.yaw,
                "velocity": a.velocity,
                "distance": a.distance,
                "brand": a.brand,
            })
        })
        .collect();
    // The drive's dogs (D144, roadmap F8): bodies that work the herd, owned
    // by the server exactly as the herd is (D30). A country with no herd
    // publishes no dogs — the same negative control the herd uses.
    let dogs: Vec<serde_json::Value> = herd
        .published_dogs()
        .iter()
        .map(|d| {
            serde_json::json!({
                "id": d.id,
                "position": d.position,
                "yaw": d.yaw,
                "velocity": d.velocity,
                "distance": d.distance,
            })
        })
        .collect();
    // The town's claim stakes (D145, roadmap F9): static bodies the server
    // placed at startup, published the way the herd and the dogs are (D30).
    // A country with no town publishes no stakes — the negative control.
    let stake_list: Vec<serde_json::Value> = state
        .stakes
        .iter()
        .map(|s| {
            serde_json::json!({
                "position": s.position,
                "yaw": s.yaw,
            })
        })
        .collect();
    // The surveyor's station (D146, roadmap F9): a static body the server
    // set up at startup, published beside the stakes. No town, no station.
    let station_list: Vec<serde_json::Value> = state
        .stations
        .iter()
        .map(|s| {
            serde_json::json!({
                "position": s.position,
                "yaw": s.yaw,
            })
        })
        .collect();
    // The town's telegraph sounder (D147, roadmap F11): a static body the
    // server set up at the foot of its own line. No town, no wire, no
    // instrument — the same negative control as the stakes.
    let sounder_list: Vec<serde_json::Value> = state
        .sounders
        .iter()
        .map(|s| {
            serde_json::json!({
                "position": s.position,
                "yaw": s.yaw,
            })
        })
        .collect();
    (
        [(header::CONTENT_TYPE, "application/json")],
        serde_json::json!({
            "horses": list,
            "npcs": npcs,
            "animals": animals,
            "dogs": dogs,
            "stakes": stake_list,
            "stations": station_list,
            "sounders": sounder_list,
            "town": town,
            "board": board,
            "shop": shop,
            "usable": usable,
            "mount_reach": horses::MOUNT_REACH,
            "doors": door_list,
            "clock": {
                "hour": clock.hour(),
                "label": clock.label(),
                "day_length": clock.day_length(),
                "night": clock.is_night(),
                // The day of the world: the board's deadlines are counted
                // in these, and the page says "by day 4" only because
                // something counts the days.
                "day": clock.day(),
                // The sky's own curve, read off the server's clock (D61):
                // how much of the hour is light. The client draws it; it
                // computes nothing.
                "light": westworld_sim::daylight(clock.hour()),
            },
        })
        .to_string(),
    )
        .into_response()
}

/// Get on a horse. **The server decides** (D32's rule, applied to an
/// entity): the horse must exist, must be free, and must be within reach of
/// where the server says this player is.
async fn mount(State(state): State<Arc<AppState>>, body: Bytes) -> Response {
    #[derive(Deserialize)]
    struct MountRequest {
        client: String,
        horse: u32,
    }
    let request: MountRequest = match serde_json::from_slice(&body) {
        Ok(r) => r,
        Err(e) => return refuse(&format!("the mount is not JSON: {e}")),
    };
    if !touch_client(&state, &request.client) {
        return refuse("a client that never joined cannot mount a horse");
    }
    let mut sessions = state
        .sessions
        .lock()
        .expect("the sessions lock is not poisoned");
    let Some(session) = sessions.get_mut(&request.client) else {
        return refuse("this client has no player");
    };
    let mut horses = state
        .horses
        .lock()
        .expect("the horses lock is not poisoned");
    let player = session.sim.state().position;
    if let Err(why) = horses.check_mount(&request.client, request.horse, player) {
        return refuse(&why);
    }
    let horse = match horses.mount(&request.client, request.horse) {
        Ok(horse) => horse,
        Err(why) => return refuse(&why),
    };
    // The rider's body becomes the horse's body, standing where the horse
    // stands and facing where the horse faces.
    session.set_mounted(Some(horse.id));
    session.place(horse.position);
    session.set_yaw(horse.yaw);
    (
        [(header::CONTENT_TYPE, "application/json")],
        serde_json::json!({
            "mounted": horse.id,
            "position": horse.position,
            "yaw": horse.yaw,
        })
        .to_string(),
    )
        .into_response()
}

/// Get off. The rider is put beside the horse on a free block — never inside
/// one — and the horse stays where it was left.
async fn dismount(State(state): State<Arc<AppState>>, body: Bytes) -> Response {
    #[derive(Deserialize)]
    struct DismountRequest {
        client: String,
    }
    let request: DismountRequest = match serde_json::from_slice(&body) {
        Ok(r) => r,
        Err(e) => return refuse(&format!("the dismount is not JSON: {e}")),
    };
    if !touch_client(&state, &request.client) {
        return refuse("a client that never joined cannot dismount");
    }
    let mut sessions = state
        .sessions
        .lock()
        .expect("the sessions lock is not poisoned");
    let Some(session) = sessions.get_mut(&request.client) else {
        return refuse("this client has no player");
    };
    let mut horses = state
        .horses
        .lock()
        .expect("the horses lock is not poisoned");
    let horse = match horses.dismount(&request.client) {
        Ok(horse) => horse,
        Err(why) => return refuse(&why),
    };
    let spot = {
        let mut world = state.world.lock().expect("the world lock is not poisoned");
        Horses::dismount_spot(&mut world, &horse)
    };
    session.set_mounted(None);
    session.place(spot);
    (
        [(header::CONTENT_TYPE, "application/json")],
        serde_json::json!({ "mounted": serde_json::Value::Null, "position": spot }).to_string(),
    )
        .into_response()
}

/// This client's hunger, thirst, stamina and deaths. The server owns the
/// numbers (D30's rule applied to a body's needs); the client draws them.
async fn survival(State(state): State<Arc<AppState>>, Query(q): Query<SurvivalQuery>) -> Response {
    if !touch_client(&state, &q.client) {
        return refuse("a client that never joined has no body to feed");
    }
    let sessions = state
        .sessions
        .lock()
        .expect("the sessions lock is not poisoned");
    let Some(session) = sessions.get(&q.client) else {
        return refuse("this client has no player");
    };
    let s = session.survival();
    let pack = session.inventory().published();
    // The west's climate, read off the clock (D59): the sun's share of the
    // hour, whether the dust storm is blowing, and the thirst multiplier the
    // weather pays. The server owns all of it; the client draws it.
    let climate = Climate::new(
        state
            .clock
            .lock()
            .expect("the clock lock is not poisoned")
            .hour(),
    );
    (
        [(header::CONTENT_TYPE, "application/json")],
        serde_json::json!({
            "hunger": s.hunger,
            "thirst": s.thirst,
            "stamina": s.stamina,
            "heat": s.heat,
            "deaths": s.deaths,
            "scale": state.survival_scale,
            "pack": pack,
            "sun": climate.sun(),
            "storm": climate.storming(),
            "thirst_multiplier": climate.thirst_multiplier(),
        })
        .to_string(),
    )
        .into_response()
}

#[derive(Deserialize)]
struct SurvivalQuery {
    #[serde(default)]
    client: String,
}

/// Drink. **The server decides** (D32's rule, a fifth time): it measures the
/// water in reach of where *it* says this player is — the same voxel lookup
/// the world keeps — and refuses if there is none. A client cannot drink from
/// a pond across the country by asking politely.
async fn drink(State(state): State<Arc<AppState>>, body: Bytes) -> Response {
    #[derive(Deserialize)]
    struct DrinkRequest {
        client: String,
    }
    let request: DrinkRequest = match serde_json::from_slice(&body) {
        Ok(r) => r,
        Err(e) => return refuse(&format!("the drink is not JSON: {e}")),
    };
    if !touch_client(&state, &request.client) {
        return refuse("a client that never joined cannot drink");
    }
    // `sessions` before `world`: the canonical lock order.
    let mut sessions = state
        .sessions
        .lock()
        .expect("the sessions lock is not poisoned");
    let Some(session) = sessions.get_mut(&request.client) else {
        return refuse("this client has no player");
    };
    let reach = session.sim.state().position;
    let mut world = state.world.lock().expect("the world lock is not poisoned");
    if !water_within_reach(&mut world, reach) {
        return refuse("there is no water within reach");
    }
    session.drink();
    let s = session.survival();
    (
        [(header::CONTENT_TYPE, "application/json")],
        serde_json::json!({ "thirst": s.thirst, "deaths": s.deaths }).to_string(),
    )
        .into_response()
}

/// Eat one of an item from the pack. **The server decides** (D32's rule, a
/// sixth time): the pack is a server-owned fact, the food value is the
/// registry's, and a body cannot eat what it does not carry.
async fn eat(State(state): State<Arc<AppState>>, body: Bytes) -> Response {
    #[derive(Deserialize)]
    struct EatRequest {
        client: String,
        /// The item id to eat. Omitted means "whatever food is in the
        /// pack" — the first food the registry offers, by id.
        #[serde(default)]
        item: Option<u16>,
    }
    let request: EatRequest = match serde_json::from_slice(&body) {
        Ok(r) => r,
        Err(e) => return refuse(&format!("the meal is not JSON: {e}")),
    };
    if !touch_client(&state, &request.client) {
        return refuse("a client that never joined cannot eat");
    }
    let mut sessions = state
        .sessions
        .lock()
        .expect("the sessions lock is not poisoned");
    let Some(session) = sessions.get_mut(&request.client) else {
        return refuse("this client has no player");
    };
    // Which item: the one asked for, if the pack holds it and it is food;
    // otherwise the first food the pack holds.
    let wanted = request.item.unwrap_or_else(|| {
        westworld_core::items()
            .iter()
            .find(|i| i.is_food() && session.inventory().count(i.id) > 0)
            .map(|i| i.id)
            .unwrap_or(0)
    });
    let def = match westworld_core::items().iter().find(|i| i.id == wanted) {
        Some(def) if def.is_food() => def,
        _ => return refuse("that is not food"),
    };
    if session.inventory().count(def.id) == 0 {
        return refuse("there is no food to eat");
    }
    session.eat(def.id).expect("the meal was just checked");
    // Write the pack down before the meal is reported (D35's rule, for the
    // purse): a meal the server cannot remember is a meal it did not grant.
    if let Some(pid) = session.player() {
        if let Err(why) = write_player_pack(&state, pid, session.inventory()) {
            return refuse(&why);
        }
    }
    let s = session.survival();
    (
        [(header::CONTENT_TYPE, "application/json")],
        serde_json::json!({
            "ate": def.name,
            "hunger": s.hunger,
            "pack": session.inventory().published(),
        })
        .to_string(),
    )
        .into_response()
}

/// Every animal the server owns, and where it is. A second client draws the
/// herd from this, exactly as it draws the horses (D30).
async fn animals(State(state): State<Arc<AppState>>) -> Response {
    let herd = state.herd.lock().expect("the herd lock is not poisoned");
    let list: Vec<serde_json::Value> = herd
        .published()
        .iter()
        .map(|a| {
            serde_json::json!({
                "id": a.id,
                "position": a.position,
                "yaw": a.yaw,
                "velocity": a.velocity,
                "distance": a.distance,
                "brand": a.brand,
            })
        })
        .collect();
    (
        [(header::CONTENT_TYPE, "application/json")],
        serde_json::json!({ "animals": list }).to_string(),
    )
        .into_response()
}

/// The drive's cattle dogs, where they are and how far they have worked
/// (D144, roadmap F8). A second client draws the drive from this, exactly as
/// it draws the herd (D30).
async fn dogs(State(state): State<Arc<AppState>>) -> Response {
    let herd = state.herd.lock().expect("the herd lock is not poisoned");
    let list: Vec<serde_json::Value> = herd
        .published_dogs()
        .iter()
        .map(|d| {
            serde_json::json!({
                "id": d.id,
                "position": d.position,
                "yaw": d.yaw,
                "velocity": d.velocity,
                "distance": d.distance,
            })
        })
        .collect();
    (
        [(header::CONTENT_TYPE, "application/json")],
        serde_json::json!({ "dogs": list }).to_string(),
    )
        .into_response()
}

/// The drive's cattle dog (D144, roadmap F8): the first real prop-grade
/// quadruped through the general 3D pipeline since the cast. Optional the
/// same way the cast's are — a server without the file 404s and the client
/// draws the drive without its dog.
async fn model_cattle_dog_glb(State(state): State<Arc<AppState>>) -> Response {
    file(
        &state.models.join("cattle-dog/cattle-dog-rigged.glb"),
        "model/gltf-binary",
    )
    .await
}

/// The town's claim stake (D145, roadmap F9): the surveyor's post through
/// the general 3D pipeline, drawn at every stake the server published.
/// Optional the same way the cast's are — a server without the file 404s and
/// the client draws the plat unstaked.
async fn model_claim_stake_glb(State(state): State<Arc<AppState>>) -> Response {
    file(
        &state.models.join("claim-stake/claim-stake-rigged.glb"),
        "model/gltf-binary",
    )
    .await
}

/// The surveyor's station (D146, roadmap F9): the theodolite on its tripod,
/// served from the general 3D pipeline's export. Optional the same way the
/// cast's are — a server without the file 404s and the client draws no
/// station.
async fn model_survey_theodolite_glb(State(state): State<Arc<AppState>>) -> Response {
    file(
        &state
            .models
            .join("survey-theodolite/survey-theodolite-rigged.glb"),
        "model/gltf-binary",
    )
    .await
}

/// The town's telegraph sounder (D147, roadmap F11): the instrument the wire
/// lands on, through the general 3D pipeline, drawn wherever the server put
/// it. A client that cannot fetch it draws no sounder — the country simply
/// has no instrument at the foot of its line.
async fn model_telegraph_sounder_glb(State(state): State<Arc<AppState>>) -> Response {
    file(
        &state
            .models
            .join("telegraph-sounder/telegraph-sounder-rigged.glb"),
        "model/gltf-binary",
    )
    .await
}

/// How far from the body the server lets a swing reach, in blocks: the
/// hand's own reach, measured against where the **server** says the player
/// is (D30).
const HIT_REACH: f32 = 3.5;

/// Swing at the nearest animal. **The server decides** (D32's rule, a
/// seventh time): the reach is measured against the server's position for
/// the player, the animal must exist, and the kill puts the meat in the
/// hitter's pack — a client cannot hunt an animal across the country by
/// asking politely, and cannot eat what the swing did not leave.
async fn hit(State(state): State<Arc<AppState>>, body: Bytes) -> Response {
    #[derive(Deserialize)]
    struct HitRequest {
        client: String,
    }
    let request: HitRequest = match serde_json::from_slice(&body) {
        Ok(r) => r,
        Err(e) => return refuse(&format!("the swing is not JSON: {e}")),
    };
    if !touch_client(&state, &request.client) {
        return refuse("a client that never joined cannot swing");
    }
    // `sessions` before `world`: the canonical lock order.
    let mut sessions = state
        .sessions
        .lock()
        .expect("the sessions lock is not poisoned");
    let Some(session) = sessions.get_mut(&request.client) else {
        return refuse("this client has no player");
    };
    let position = session.sim.state().position;
    let mut herd = state.herd.lock().expect("the herd lock is not poisoned");
    let Some((id, distance)) = herd.nearest_within(position, HIT_REACH) else {
        return refuse("there is no animal within reach");
    };
    herd.kill(
        &mut state.world.lock().expect("the world lock is not poisoned"),
        id,
    );
    let meat = crate::inventory::hunted_meat();
    let carried = session.inventory_mut().add(meat, 1);
    // The kill the server just witnessed notes the taker's job (Phase 2,
    // F2): the herd's ox for a kill objective, matched on the animal's own
    // kind — and the board file is written down before the answer is
    // reported (D35's rule). The board rides after the world, the canonical
    // order holding.
    let who = session
        .player()
        .unwrap_or(request.client.as_str())
        .to_string();
    if let Some(kind) = herd.kind(id) {
        let mut board = state.board.lock().expect("the board lock is not poisoned");
        if board.note_kill(&who, kind, 1) {
            if let Some(file) = state
                .board_file
                .lock()
                .expect("the board file lock is not poisoned")
                .as_ref()
            {
                if let Err(e) = file.save(&board) {
                    return refuse(&format!("the board could not be written down: {e}"));
                }
            }
        }
    }
    // Write the pack down before the kill is reported (D35's rule, for the
    // purse): the meat a hunt leaves is earned, and earned things are
    // remembered across the restart.
    if let Some(pid) = session.player() {
        if let Err(why) = write_player_pack(&state, pid, session.inventory()) {
            return refuse(&why);
        }
    }
    (
        [(header::CONTENT_TYPE, "application/json")],
        serde_json::json!({
            "killed": id,
            "distance": distance,
            "meat": carried,
            "pack": session.inventory().published(),
        })
        .to_string(),
    )
        .into_response()
}

/// How far from the body the server looks for water, in blocks: a little
/// further than the hand's reach, so bending over a pond works and a pond a
/// chunk away does not.
const DRINK_REACH: f32 = 4.0;

/// Is there a water block within [`DRINK_REACH`] of the body? The server's
/// own block table is the authority on what water is (D24).
fn water_within_reach(world: &mut World, position: [f32; 3]) -> bool {
    let water = westworld_core::block_id("water");
    let cx = position[0].floor() as i32;
    let cz = position[2].floor() as i32;
    let cy = position[1].floor() as i32;
    let r = DRINK_REACH as i32;
    for dz in -r..=r {
        for dx in -r..=r {
            for y in (cy - 1)..(cy + 2) {
                if world.block_at(cx + dx, y, cz + dz) == water {
                    // The body's own column included: a body standing in
                    // water is the plainest case of all.
                    let _ = (dx, dz);
                    return true;
                }
            }
        }
    }
    false
}

async fn model_horse(State(state): State<Arc<AppState>>) -> Response {
    file(
        &state.models.join("horse.json"),
        "application/json; charset=utf-8",
    )
    .await
}

async fn model_horse_glb(State(state): State<Arc<AppState>>) -> Response {
    file(
        &state.models.join("horse/horse-rigged.glb"),
        "model/gltf-binary",
    )
    .await
}

async fn model_rider_glb(State(state): State<Arc<AppState>>) -> Response {
    file(
        &state.models.join("rider/rider-rigged.glb"),
        "model/gltf-binary",
    )
    .await
}

async fn model_rider(State(state): State<Arc<AppState>>) -> Response {
    file(
        &state.models.join("rider.json"),
        "application/json; charset=utf-8",
    )
    .await
}

async fn model_townsman_glb(State(state): State<Arc<AppState>>) -> Response {
    file(
        &state.models.join("townsman/townsman-rigged.glb"),
        "model/gltf-binary",
    )
    .await
}

/// The herd's body (D130): the longhorn ox through the pipeline, optional
/// exactly as the horse's and the townsman's are. A server without the file
/// 404s and the client draws the box animal instead.
async fn model_animal_glb(State(state): State<Arc<AppState>>) -> Response {
    file(
        &state.models.join("animal/animal-rigged.glb"),
        "model/gltf-binary",
    )
    .await
}

/// The revolver (D140): F4's art half, built in holstered orientation so the
/// client can composite it onto a hip at the figure's own yaw. Optional the
/// same way the cast's are — a server without the file 404s and the client
/// draws its figures unarmed.
async fn model_revolver_glb(State(state): State<Arc<AppState>>) -> Response {
    file(
        &state.models.join("revolver/revolver-rigged.glb"),
        "model/gltf-binary",
    )
    .await
}

/// The saloon door leaf's model, served the way every GLB is served: the
/// file is the asset, the route is its name (D142, roadmap F6).
async fn model_saloon_door_glb(State(state): State<Arc<AppState>>) -> Response {
    file(
        &state.models.join("saloon-door/saloon-door-rigged.glb"),
        "model/gltf-binary",
    )
    .await
}

/// The branding iron (D143, roadmap F7): the ranch hand's iron, served the
/// way every GLB is served. A server without the file 404s and the client
/// draws its figures without one.
async fn model_branding_iron_glb(State(state): State<Arc<AppState>>) -> Response {
    file(
        &state.models.join("branding-iron/branding-iron-rigged.glb"),
        "model/gltf-binary",
    )
    .await
}

/// The cattleman's hat (D143, roadmap F7): the town's working man's hat,
/// composited onto the townsman's head. Optional the same way the cast's are.
async fn model_cattleman_hat_glb(State(state): State<Arc<AppState>>) -> Response {
    file(
        &state.models.join("cattleman-hat/cattleman-hat-rigged.glb"),
        "model/gltf-binary",
    )
    .await
}

/// The herd's four brand decals (D143, roadmap F7): one per brand, composited
/// onto the ox's flanks at the server's published brand. Optional the same
/// way the cast's are — a server without them leaves its herd unbranded.
async fn model_brand_ring_glb(State(state): State<Arc<AppState>>) -> Response {
    file(
        &state.models.join("brand-ring/brand-ring-rigged.glb"),
        "model/gltf-binary",
    )
    .await
}

async fn model_brand_bar_glb(State(state): State<Arc<AppState>>) -> Response {
    file(
        &state.models.join("brand-bar/brand-bar-rigged.glb"),
        "model/gltf-binary",
    )
    .await
}

async fn model_brand_star_glb(State(state): State<Arc<AppState>>) -> Response {
    file(
        &state.models.join("brand-star/brand-star-rigged.glb"),
        "model/gltf-binary",
    )
    .await
}

async fn model_brand_cross_glb(State(state): State<Arc<AppState>>) -> Response {
    file(
        &state.models.join("brand-cross/brand-cross-rigged.glb"),
        "model/gltf-binary",
    )
    .await
}

async fn model_townsman(State(state): State<Arc<AppState>>) -> Response {
    file(
        &state.models.join("townsman.json"),
        "application/json; charset=utf-8",
    )
    .await
}

/// The standing player: what a second client draws the first one's body
/// with. It is the rider's clothes on the townsman's standing skeleton
/// (`tools/asset-gen`), so a second player in the street is not mistaken for
/// the townsman.
async fn model_player(State(state): State<Arc<AppState>>) -> Response {
    file(
        &state.models.join("player.json"),
        "application/json; charset=utf-8",
    )
    .await
}

/// The animal: the first thing to hunt. A four-footed body in the atlas's
/// own browns and tawny (`tools/asset-gen`), drawn through the same
/// model-and-atlas path as every other body (D30).
async fn model_animal(State(state): State<Arc<AppState>>) -> Response {
    file(
        &state.models.join("animal.json"),
        "application/json; charset=utf-8",
    )
    .await
}

/// The sound manifest: what every sound is called and what it is for. The
/// client reads it rather than guessing names (D24).
async fn sounds_json(State(state): State<Arc<AppState>>) -> Response {
    file(
        &state.sounds.join("sounds.json"),
        "application/json; charset=utf-8",
    )
    .await
}

/// One synthesised sound. The name comes from the address and is checked
/// against the manifest's own names before anything is read off disk: a path
/// with a `..` in it, or a name that is not a sound, is refused rather than
/// served.
async fn sound_file(State(state): State<Arc<AppState>>, Path(name): Path<String>) -> Response {
    let Ok(manifest) = std::fs::read_to_string(state.sounds.join("sounds.json")) else {
        return refuse("the sound manifest is not on disk");
    };
    let Ok(manifest) = serde_json::from_str::<serde_json::Value>(&manifest) else {
        return refuse("the sound manifest is not JSON");
    };
    let known = manifest
        .get("sounds")
        .and_then(|s| s.as_array())
        .map(|list| {
            list.iter()
                .any(|s| s.get("file").and_then(|f| f.as_str()) == Some(name.as_str()))
        })
        .unwrap_or(false);
    if !known {
        return refuse(&format!("there is no sound called {name}"));
    }
    file(&state.sounds.join(&name), "audio/wav").await
}

/// Is this a client the server knows, and has it been heard from recently?
fn touch_client(state: &AppState, id: &str) -> bool {
    let mut clients = state
        .clients
        .lock()
        .expect("the clients lock is not poisoned");
    let now = Instant::now();
    let gone: Vec<String> = clients
        .iter()
        .filter(|(_, seen)| now.duration_since(**seen) >= CLIENT_TIMEOUT)
        .map(|(id, _)| id.clone())
        .collect();
    clients.retain(|_, seen| now.duration_since(*seen) < CLIENT_TIMEOUT);
    if !gone.is_empty() {
        // A client that has gone is forgotten: its player stood in the street
        // for ever until this existed (D43).
        let mut sessions = state
            .sessions
            .lock()
            .expect("the sessions lock is not poisoned");
        for id in gone {
            sessions.remove(&id);
        }
    }
    match clients.get_mut(id) {
        Some(seen) => {
            *seen = now;
            true
        }
        None => false,
    }
}

/// Break or place one block. **The server decides** (D32).
async fn edit(State(state): State<Arc<AppState>>, body: Bytes) -> Response {
    let request: EditRequest = match serde_json::from_slice(&body) {
        Ok(r) => r,
        Err(e) => return refuse(&format!("the edit is not JSON: {e}")),
    };
    if !touch_client(&state, &request.client) {
        return refuse("a client that never joined cannot change the world");
    }
    if request.y < 0 || request.y >= CHUNK_H as i32 {
        return refuse("that height is not in the world");
    }
    if request.block != 0 && block_def(request.block).name == "air" {
        return refuse("that is not a block this world has");
    }

    // `sessions` before `world`: the canonical lock order. This handler used
    // to take `world` first and `sessions` second, which is the exact
    // inversion that deadlocked the server against the sixty-hertz ticker
    // the moment a player placed or broke blocks quickly.
    let mut sessions = state
        .sessions
        .lock()
        .expect("the sessions lock is not poisoned");
    let mut world = state.world.lock().expect("the world lock is not poisoned");
    let current = world.block_at(request.x, request.y, request.z);
    let placing = request.block != 0;
    if placing && current != 0 {
        // Replacing a solid block with another solid block is not an edit —
        // it is a way to erase a wall without breaking it.
        return refuse("there is already a block there");
    }
    if !placing && current == 0 {
        return refuse("there is nothing there to break");
    }

    // The economy (D60): breaking a block puts what it was into the
    // breaker's pack; placing one takes one out. The check happens **before**
    // anything is written, so a refused edit leaves the world untouched. Water
    // is a place, not a thing (the item registry's own rule): it is neither
    // dropped nor carried, and placing it costs nothing.
    let pack_change: Option<u16> = if placing {
        if block_def(request.block).name == "water" {
            None
        } else {
            let item = item_for_block(request.block).expect("every non-water block places an item");
            let held = sessions
                .get(&request.client)
                .map(|s| s.inventory().count(item))
                .unwrap_or(0);
            if held == 0 {
                return refuse(&format!(
                    "you are not carrying a {} — break a block to gather one",
                    block_def(request.block).name
                ));
            }
            Some(item)
        }
    } else {
        // Breaking: what the block was, if it is a thing a body can carry.
        let item = item_for_block(current);
        if let Some(item) = item {
            let full = sessions
                .get(&request.client)
                .map(|s| s.inventory().count(item) >= inventory::STACK_CAP)
                .unwrap_or(false);
            if full {
                return refuse("the pack is full — something must be spent or eaten");
            }
        }
        item
    };

    let record = EditRecord {
        x: request.x,
        y: request.y as u16,
        z: request.z,
        block: request.block,
    };

    // The edit is written down **before** it is reported as done (D35): a
    // hole the server cannot remember is not a hole.
    {
        let file = state.file.lock().expect("the file lock is not poisoned");
        if let Some(file) = file.as_ref() {
            if let Err(e) = file.append(&record) {
                return refuse(&format!("the edit could not be saved: {e}"));
            }
        }
    }

    world.apply_edit(record.x, record.y as i32, record.z, record.block);
    // An edit rebuilds the ground of the chunk it touched, for every
    // player standing on it (D32). `sessions` is already held, in the
    // canonical order.
    for session in sessions.values_mut() {
        session.on_edit(
            &mut world,
            request.x.div_euclid(CHUNK_W as i32),
            request.z.div_euclid(CHUNK_W as i32),
        );
    }
    // The economy is committed only once the edit itself has succeeded: a
    // refused or lost edit spends nothing and earns nothing (D60).
    if let Some(item) = pack_change {
        if let Some(session) = sessions.get_mut(&request.client) {
            if placing {
                session.inventory_mut().take(item);
            } else {
                session.inventory_mut().add(item, 1);
            }
        }
        // Write the pack down before the edit is reported (D35's rule, for
        // the purse): what a break earns and a place spends is remembered.
        if let Some(session) = sessions.get(&request.client) {
            if let Some(pid) = session.player() {
                if let Err(why) = write_player_pack(&state, pid, session.inventory()) {
                    return refuse(&why);
                }
            }
        }
    }
    let revision = {
        let mut edits = state.edits.lock().expect("the edits lock is not poisoned");
        edits.revision += 1;
        let revision = edits.revision;
        edits.records.push((revision, record));
        revision
    };

    // The changed chunk comes back, so what the client draws is what the
    // server decided and not what it hoped for.
    let chunk = world.chunk(
        request.x.div_euclid(CHUNK_W as i32),
        request.z.div_euclid(CHUNK_W as i32),
    );
    let revision = revision.to_string();
    (
        [
            (header::CONTENT_TYPE, "application/octet-stream".to_string()),
            (header::HeaderName::from_static("x-revision"), revision),
        ],
        chunk.encode(),
    )
        .into_response()
}

fn refuse(why: &str) -> Response {
    (StatusCode::BAD_REQUEST, why.to_string()).into_response()
}

/// The recipe table. The client draws what it can make from what the pack
/// holds; the server still decides (D30, D60).
async fn crafts() -> Response {
    (
        [(header::CONTENT_TYPE, "application/json")],
        recipe_table_json(),
    )
        .into_response()
}

#[derive(Deserialize)]
struct CraftRequest {
    client: String,
    /// The recipe to run, by id — the craft bar's path: the server runs the
    /// recipe's shape against the pack.
    recipe: Option<String>,
    /// The bench grid (Phase 1b, unit 2): nine cells, row-major, each an
    /// item id or null. When present the grid **is** the question and
    /// `recipe` is ignored: the server matches the shape the grid lays out
    /// against its own table and answers. The grid is a proposal the server
    /// has not seen; the pack is spent only when the answer is yes (D30).
    grid: Option<Vec<Option<ItemId>>>,
}

/// Run one recipe against this client's pack. **The server decides** (D30):
/// the pack is a server-owned fact, the graph is the server's table, and a
/// craft is refused — not half-run — when the pack is short or the outputs
/// would not fit. The shape has already been answered by the time this is
/// called: the grid path matched it, the recipe path named it.
fn run_recipe(state: &Arc<AppState>, client: &str, recipe: &westworld_core::RecipeDef) -> Response {
    // `sessions` is the only lock this handler takes on the world's side:
    // the pack is a session fact, and the graph is static. No world lock, no
    // inversion (D51). The player book is taken after the pack changes
    // (Phase 2, F1), the canonical order holding (D35).
    let mut sessions = state
        .sessions
        .lock()
        .expect("the sessions lock is not poisoned");
    let Some(session) = sessions.get_mut(client) else {
        return refuse("this client has no player");
    };
    let inv = session.inventory_mut();
    let inputs = recipe.inputs();
    if !recipe.satisfiable(|id| inv.count(id)) {
        let missing: Vec<String> = recipe
            .inputs()
            .iter()
            .filter(|(id, n)| inv.count(*id) < *n)
            .map(|(id, n)| {
                format!(
                    "{} {}",
                    n - inv.count(*id),
                    westworld_core::item_def(*id)
                        .map(|d| d.name.as_str())
                        .unwrap_or("?")
                )
            })
            .collect();
        return refuse(&format!(
            "the pack does not hold what {} takes: {}",
            recipe.name,
            missing.join(", ")
        ));
    }
    // The outputs must fit the pack before anything is spent: a craft that
    // cannot be completed is refused, not half-run.
    for (id, n) in &recipe.outputs {
        if inv.count(*id) + n > inventory::STACK_CAP {
            return refuse("the pack cannot hold what this recipe makes");
        }
    }
    for (id, n) in &inputs {
        for _ in 0..*n {
            inv.take(*id);
        }
    }
    for (id, n) in &recipe.outputs {
        inv.add(*id, *n);
    }
    // Write the pack down before the craft is reported (D35's rule, for the
    // purse): what the bench spends and makes is remembered.
    let pid = session.player().map(String::from);
    if let Some(pid) = &pid {
        if let Err(why) = write_player_pack(state, pid, session.inventory()) {
            return refuse(&why);
        }
    }
    (
        [(header::CONTENT_TYPE, "application/json")],
        serde_json::json!({
            "ok": true,
            "recipe": recipe.id,
            "outputs": recipe.outputs,
            "pack": session.inventory().published(),
        })
        .to_string(),
    )
        .into_response()
}

/// Answer a craft request: the bench grid the client laid out, or one recipe
/// by id. **The server decides** (D30, Phase 1b unit 2): the grid is a
/// proposal the server has not seen, the shape match is the server's, the
/// refusal names the shape the nearest recipe wanted in the server's own
/// words, and the pack is spent only when the answer is yes.
async fn craft(State(state): State<Arc<AppState>>, body: Bytes) -> Response {
    let request: CraftRequest = match serde_json::from_slice(&body) {
        Ok(r) => r,
        Err(e) => return refuse(&format!("the craft request is not JSON: {e}")),
    };
    if !touch_client(&state, &request.client) {
        return refuse("a client that never joined cannot craft");
    }
    // The grid path (Phase 1b, unit 2): the bench lays a shape out and the
    // server answers it. The grid is the question; `recipe` is ignored.
    if let Some(cells) = request.grid {
        let Some(grid) = westworld_core::Grid::from_cells(cells) else {
            return refuse("the bench's grid is nine cells, row-major — this one is not");
        };
        let Some(recipe) = westworld_core::match_grid(&grid) else {
            // The refusal is part of the feature: it names the shape the
            // nearest recipe wanted, so a nearly-right grid is told why.
            return refuse(&westworld_core::refusal(&grid));
        };
        return run_recipe(&state, &request.client, recipe);
    }
    let Some(id) = request.recipe else {
        return refuse("a craft asks for a grid or a recipe");
    };
    let Some(recipe) = westworld_core::recipe_by_id(&id) else {
        return refuse(&format!("there is no recipe called {id}"));
    };
    run_recipe(&state, &request.client, recipe)
}

/// The town's board: its postings, read **at the board**. The server owns
/// the answer (D32's rule applied to the board): it measures the reach
/// against where *it* says this player is, and refuses if there is no town
/// or the player is not at the board. The lock order is the canonical one —
/// `sessions`, then `clock`, then `board`, which is only ever taken here.
async fn board_read(State(state): State<Arc<AppState>>, Query(q): Query<BoardQuery>) -> Response {
    if !state.town {
        return refuse("this country has no town board");
    }
    let (position, reader) = {
        let sessions = state
            .sessions
            .lock()
            .expect("the sessions lock is not poisoned");
        match sessions.get(&q.client) {
            Some(session) => (
                session.published(0.0).position,
                // Phase 2, F2: the read tells the reader whose hand the
                // taken postings name — the taker is the player's name on
                // the server's book when the join carried one, and the
                // client id for an ephemeral join. The server owns the
                // comparison (D32's rule); the page only draws what the
                // read said.
                session.player().unwrap_or(q.client.as_str()).to_string(),
            ),
            None => return refuse("a client that never joined cannot read the board"),
        }
    };
    let (day, now_abs) = {
        let clock = state.clock.lock().expect("the clock lock is not poisoned");
        (clock.day(), clock.abs_hours())
    };
    let mut board = state.board.lock().expect("the board lock is not poisoned");
    // The wire's own delivery: a message whose time has come lands on the
    // board before anyone reads it — the board's reading, the way an
    // expired posting expires on a read — and both files are written down
    // before the answer is reported (D35's rule).
    {
        let mut wire = state.wire.lock().expect("the wire lock is not poisoned");
        if wire.deliver(now_abs, &mut board) > 0 {
            if let Some(file) = state
                .wire_file
                .lock()
                .expect("the wire file lock is not poisoned")
                .as_ref()
            {
                if let Err(e) = file.save(&wire) {
                    return refuse(&format!("the wire could not be written down: {e}"));
                }
            }
            if let Some(file) = state
                .board_file
                .lock()
                .expect("the board file lock is not poisoned")
                .as_ref()
            {
                if let Err(e) = file.save(&board) {
                    return refuse(&format!("the board could not be written down: {e}"));
                }
            }
        }
    }
    // The board's own reading: a posting past its deadline is expired
    // before anyone reads it, so the page never offers a hand that cannot
    // take it.
    board.expire(day);
    let (bx, bz) = board_face();
    let distance = distance_to_board(&position, bx, bz);
    if distance > board::BOARD_REACH {
        return refuse(&format!(
            "the board is {distance:.0} blocks away — walk to it"
        ));
    }
    (
        [(header::CONTENT_TYPE, "application/json")],
        serde_json::json!({
            "board": { "x": bx, "z": bz },
            "day": day,
            "reader": reader,
            "postings": board.published(),
        })
        .to_string(),
    )
        .into_response()
}

/// Take a posting from the board. **The server decides** (D32's rule): the
/// posting must exist, be open, and be within reach of where the server says
/// this player is — and the file is saved *before* the answer, so a posting
/// the server cannot remember is never reported as taken (D35's rule).
async fn board_accept(State(state): State<Arc<AppState>>, body: Bytes) -> Response {
    #[derive(Deserialize)]
    struct AcceptRequest {
        client: String,
        posting: u32,
    }
    let request: AcceptRequest = match serde_json::from_slice(&body) {
        Ok(r) => r,
        Err(e) => return refuse(&format!("the request is not JSON: {e}")),
    };
    if !touch_client(&state, &request.client) {
        return refuse("a client that never joined cannot take a posting");
    }
    if !state.town {
        return refuse("this country has no town board");
    }
    let (position, who) = {
        let sessions = state
            .sessions
            .lock()
            .expect("the sessions lock is not poisoned");
        match sessions.get(&request.client) {
            Some(session) => (
                session.published(0.0).position,
                // Phase 2, F2: the taker is the player's name on the
                // server's book when the join carried one — the job and its
                // progress must outlive the session, the way the purse does
                // (D35). An ephemeral join takes with its client id.
                session
                    .player()
                    .unwrap_or(request.client.as_str())
                    .to_string(),
            ),
            None => return refuse("this client has no player"),
        }
    };
    let day = state
        .clock
        .lock()
        .expect("the clock lock is not poisoned")
        .day();
    let mut board = state.board.lock().expect("the board lock is not poisoned");
    board.expire(day);
    let (bx, bz) = board_face();
    let distance = distance_to_board(&position, bx, bz);
    if distance > board::BOARD_REACH {
        return refuse(&format!(
            "the board is {distance:.0} blocks away — walk to it"
        ));
    }
    let taken = match board.take(request.posting, &who, day) {
        Ok(p) => p,
        Err(why) => return refuse(&why),
    };
    // The world changed because the server changed it — and it is written
    // down before it is reported (D35's rule).
    if let Some(file) = state
        .board_file
        .lock()
        .expect("the board file lock is not poisoned")
        .as_ref()
    {
        if let Err(e) = file.save(&board) {
            return refuse(&format!("the board could not be written down: {e}"));
        }
    }
    (
        [(header::CONTENT_TYPE, "application/json")],
        serde_json::json!({ "accepted": true, "posting": taken.json() }).to_string(),
    )
        .into_response()
}

/// Where the board stands: its face, published so the client can tell the
/// player where to walk. The server still decides whether they may read it.
fn board_face() -> (f32, f32) {
    (
        westworld_world::town::BOARD_FACE[0],
        westworld_world::town::BOARD_FACE[1],
    )
}

/// How far a position is from the board's face, horizontally.
fn distance_to_board(position: &[f32; 3], bx: f32, bz: f32) -> f32 {
    let dx = position[0] - bx;
    let dz = position[2] - bz;
    (dx * dx + dz * dz).sqrt()
}

/// Where the store stands (Phase 2, F1): the general store's door — the
/// counter, published so the client can tell the player where to walk. The
/// server still decides whether they may trade (D32).
fn shop_face() -> (f32, f32) {
    (
        westworld_world::town::SHOP_FACE[0],
        westworld_world::town::SHOP_FACE[1],
    )
}

/// The usable places (roadmap F29): every place a panel is bound to the
/// ground, with the reach its own endpoint measures. Built from the same
/// constants the validations use — `BOARD_REACH` for `GET /board`,
/// `SHOP_REACH` for `GET /shop` — so a prompt the client draws can never
/// promise a panel this server would refuse. `--no-town` publishes none,
/// the negative control the board and the shop use.
fn usable_places() -> Vec<serde_json::Value> {
    let (bx, bz) = board_face();
    let (sx, sz) = shop_face();
    vec![
        serde_json::json!({
            "kind": "board",
            "x": bx,
            "z": bz,
            "radius": board::BOARD_REACH,
        }),
        serde_json::json!({
            "kind": "shop",
            "x": sx,
            "z": sz,
            "radius": shop::SHOP_REACH,
            "name": westworld_world::town::SHOP_NAME,
        }),
    ]
}

#[cfg(test)]
mod usable_tests {
    use super::usable_places;

    #[test]
    fn every_usable_place_carries_the_reach_its_endpoint_measures() {
        let places = usable_places();
        assert_eq!(places.len(), 2, "the town has two place-bound panels");
        let board = &places[0];
        assert_eq!(board["kind"], "board");
        assert_eq!(
            board["x"].as_f64(),
            Some(westworld_world::town::BOARD_FACE[0] as f64)
        );
        assert_eq!(
            board["z"].as_f64(),
            Some(westworld_world::town::BOARD_FACE[1] as f64)
        );
        assert_eq!(
            board["radius"].as_f64(),
            Some(super::board::BOARD_REACH as f64)
        );
        let shop = &places[1];
        assert_eq!(shop["kind"], "shop");
        assert_eq!(
            shop["x"].as_f64(),
            Some(westworld_world::town::SHOP_FACE[0] as f64)
        );
        assert_eq!(
            shop["z"].as_f64(),
            Some(westworld_world::town::SHOP_FACE[1] as f64)
        );
        assert_eq!(
            shop["radius"].as_f64(),
            Some(super::shop::SHOP_REACH as f64)
        );
        assert_eq!(shop["name"], westworld_world::town::SHOP_NAME);
    }
}

/// How far a position is from the store's counter, horizontally.
fn distance_to_shop(position: &[f32; 3], sx: f32, sz: f32) -> f32 {
    let dx = position[0] - sx;
    let dz = position[2] - sz;
    (dx * dx + dz * dz).sqrt()
}

/// Write a session's pack down in the player book before the answer is
/// reported (D35's rule, for the purse): a trade the server cannot remember
/// is not a trade it granted. The sessions lock is already held by the
/// caller; the book and its file are taken after it, the canonical order.
fn write_player_pack(state: &AppState, pid: &str, pack: &Inventory) -> Result<(), String> {
    let mut book = state
        .players
        .lock()
        .expect("the players lock is not poisoned");
    book.put(pid.to_string(), pack.clone());
    if let Some(file) = state
        .players_file
        .lock()
        .expect("the players file lock is not poisoned")
        .as_ref()
    {
        file.save(&book)
            .map_err(|e| format!("the purse could not be written down: {e}"))?;
    }
    Ok(())
}

/// Read the store (Phase 2, F1): the price list at the counter, the purse,
/// and the day. **The server decides** (D32's rule applied to the shop): it
/// measures the reach against where *it* says the player is, the shelves are
/// delivered on the read the way an expired posting expires on a read, and
/// the money reported is the pack's own coin count — the client never
/// computes a price or invents a purse.
async fn shop_read(State(state): State<Arc<AppState>>, Query(q): Query<ShopQuery>) -> Response {
    if !state.town {
        return refuse("this country has no town store");
    }
    let position = {
        let sessions = state
            .sessions
            .lock()
            .expect("the sessions lock is not poisoned");
        match sessions.get(&q.client) {
            Some(session) => session.published(0.0).position,
            None => return refuse("a client that never joined cannot read the store"),
        }
    };
    let (sx, sz) = shop_face();
    let distance = distance_to_shop(&position, sx, sz);
    if distance > shop::SHOP_REACH {
        return refuse(&format!(
            "the store is {distance:.0} blocks away — walk to it"
        ));
    }
    let day = {
        let clock = state.clock.lock().expect("the clock lock is not poisoned");
        clock.day()
    };
    let mut shop = state.shop.lock().expect("the shop lock is not poisoned");
    // The morning delivery: the read is the delivery point, the way the
    // board's read expires postings — and the file is written down before
    // the answer is reported (D35's rule).
    if shop.restock(day) {
        if let Some(file) = state
            .shop_file
            .lock()
            .expect("the shop file lock is not poisoned")
            .as_ref()
        {
            if let Err(e) = file.save(&shop) {
                return refuse(&format!("the store could not be written down: {e}"));
            }
        }
    }
    let purse = {
        let sessions = state
            .sessions
            .lock()
            .expect("the sessions lock is not poisoned");
        sessions
            .get(&q.client)
            .map(|s| s.inventory().count(westworld_core::COIN))
            .unwrap_or(0)
    };
    let rows = shop.published(day);
    (
        [(header::CONTENT_TYPE, "application/json")],
        serde_json::json!({
            "shop": {
                "name": westworld_world::town::SHOP_NAME,
                "x": sx,
                "z": sz,
            },
            "day": day,
            "purse": purse,
            "rows": rows,
        })
        .to_string(),
    )
        .into_response()
}

/// Buy from the store (Phase 2, F1). **The server decides** (D30/D32): the
/// reach is measured against where it says the player is, the price is the
/// list's own, the stock is the store's own, and the money moves in the
/// server's pack — coins out, goods in — with both books written down
/// before the answer is reported (D35's rule). A trade that cannot be
/// completed is refused whole: nothing is half-traded, and a file that
/// cannot be written rolls the trade back.
async fn shop_buy(State(state): State<Arc<AppState>>, body: Bytes) -> Response {
    #[derive(Deserialize)]
    struct BuyRequest {
        client: String,
        item: u16,
        /// How many. Omitted means one; the trade is always whole.
        #[serde(default)]
        n: Option<u32>,
    }
    let request: BuyRequest = match serde_json::from_slice(&body) {
        Ok(r) => r,
        Err(e) => return refuse(&format!("the trade is not JSON: {e}")),
    };
    if !touch_client(&state, &request.client) {
        return refuse("a client that never joined cannot trade");
    }
    if !state.town {
        return refuse("this country has no town store");
    }
    let n = request.n.unwrap_or(1);
    if n == 0 {
        return refuse("a trade of nothing is not a trade");
    }
    let name = westworld_core::item_def(request.item)
        .map(|d| d.name.clone())
        .unwrap_or_else(|| format!("item {}", request.item));
    // `sessions` first: the reach is measured against where the server says
    // the player is (D32), and the pack is the session's own.
    let mut sessions = state
        .sessions
        .lock()
        .expect("the sessions lock is not poisoned");
    let Some(session) = sessions.get_mut(&request.client) else {
        return refuse("this client has no player");
    };
    let position = session.published(0.0).position;
    let (sx, sz) = shop_face();
    let distance = distance_to_shop(&position, sx, sz);
    if distance > shop::SHOP_REACH {
        return refuse(&format!(
            "the store is {distance:.0} blocks away — walk to it"
        ));
    }
    let day = {
        let clock = state.clock.lock().expect("the clock lock is not poisoned");
        clock.day()
    };
    let mut shop = state.shop.lock().expect("the shop lock is not poisoned");
    if shop.restock(day) {
        if let Some(file) = state
            .shop_file
            .lock()
            .expect("the shop file lock is not poisoned")
            .as_ref()
        {
            if let Err(e) = file.save(&shop) {
                return refuse(&format!("the store could not be written down: {e}"));
            }
        }
    }
    // Every check before every change: the price is the list's, the stock
    // is the store's, the purse is the pack's, and the pack must hold the
    // goods.
    let Some(price) = shop.sell_price(day, request.item) else {
        return refuse(&format!("the store does not sell {name}"));
    };
    if shop.stock_of(request.item) < n {
        return refuse(&format!(
            "the store holds only {} of that",
            shop.stock_of(request.item)
        ));
    }
    let cost = match price.checked_mul(n) {
        Some(c) => c,
        None => return refuse("that trade is beyond any purse"),
    };
    // The player's name, taken before the pack is borrowed: the book is
    // written through the same borrow the trade runs on.
    let pid = session.player().map(String::from);
    let inv = session.inventory_mut();
    if inv.count(westworld_core::COIN) < cost {
        return refuse(&format!(
            "you cannot afford that — it costs {cost} and your purse holds {}",
            inv.count(westworld_core::COIN)
        ));
    }
    if inv.add(request.item, n).is_none() {
        return refuse("your pack cannot hold that many");
    }
    // The trade: coins out of the pack, goods in, stock off the shelf —
    // then both books written down before the answer (D35). A file that
    // cannot be written rolls the trade back whole: the refusal is real,
    // and the pack and the shelf keep what they held.
    inv.take_n(westworld_core::COIN, cost)
        .expect("the purse was just counted");
    shop.take_stock(request.item, n);
    let mut rolled_back = false;
    if let Some(file) = state
        .shop_file
        .lock()
        .expect("the shop file lock is not poisoned")
        .as_ref()
    {
        if let Err(e) = file.save(&shop) {
            shop.add_stock(request.item, n);
            rolled_back = true;
            eprintln!("the store could not be written down: {e}");
        }
    }
    if let Some(pid) = &pid {
        if let Err(why) = write_player_pack(&state, pid, inv) {
            if !rolled_back {
                shop.add_stock(request.item, n);
            }
            inv.take_n(request.item, n).expect("the rollback fits");
            inv.add(westworld_core::COIN, cost)
                .expect("the rollback fits");
            return refuse(&why);
        }
    }
    let purse = inv.count(westworld_core::COIN);
    let rows = shop.published(day);
    (
        [(header::CONTENT_TYPE, "application/json")],
        serde_json::json!({
            "ok": true,
            "bought": { "item": request.item, "name": name, "count": n, "cost": cost },
            "purse": purse,
            "rows": rows,
        })
        .to_string(),
    )
        .into_response()
}

/// Sell to the store (Phase 2, F1). **The server decides** (D30/D32): the
/// reach, the price and the refusal are the store's own, the goods move out
/// of the server's pack and the coins into it, and both books are written
/// down before the answer is reported (D35's rule). The store buys what a
/// body brings in — meat from the hunt, wood, ore — and the purse can never
/// be filled past its cap by a sale.
async fn shop_sell(State(state): State<Arc<AppState>>, body: Bytes) -> Response {
    #[derive(Deserialize)]
    struct SellRequest {
        client: String,
        item: u16,
        /// How many. Omitted means one; the sale is always whole.
        #[serde(default)]
        n: Option<u32>,
    }
    let request: SellRequest = match serde_json::from_slice(&body) {
        Ok(r) => r,
        Err(e) => return refuse(&format!("the sale is not JSON: {e}")),
    };
    if !touch_client(&state, &request.client) {
        return refuse("a client that never joined cannot trade");
    }
    if !state.town {
        return refuse("this country has no town store");
    }
    let n = request.n.unwrap_or(1);
    if n == 0 {
        return refuse("a sale of nothing is not a sale");
    }
    let name = westworld_core::item_def(request.item)
        .map(|d| d.name.clone())
        .unwrap_or_else(|| format!("item {}", request.item));
    let mut sessions = state
        .sessions
        .lock()
        .expect("the sessions lock is not poisoned");
    let Some(session) = sessions.get_mut(&request.client) else {
        return refuse("this client has no player");
    };
    let position = session.published(0.0).position;
    let (sx, sz) = shop_face();
    let distance = distance_to_shop(&position, sx, sz);
    if distance > shop::SHOP_REACH {
        return refuse(&format!(
            "the store is {distance:.0} blocks away — walk to it"
        ));
    }
    let day = {
        let clock = state.clock.lock().expect("the clock lock is not poisoned");
        clock.day()
    };
    let mut shop = state.shop.lock().expect("the shop lock is not poisoned");
    if shop.restock(day) {
        if let Some(file) = state
            .shop_file
            .lock()
            .expect("the shop file lock is not poisoned")
            .as_ref()
        {
            if let Err(e) = file.save(&shop) {
                return refuse(&format!("the store could not be written down: {e}"));
            }
        }
    }
    let Some(price) = shop.buy_price(day, request.item) else {
        return refuse(&format!("the store does not buy {name}"));
    };
    // The player's name, taken before the pack is borrowed: the book is
    // written through the same borrow the sale runs on.
    let pid = session.player().map(String::from);
    let inv = session.inventory_mut();
    if inv.count(request.item) < n {
        return refuse(&format!("you do not carry {n} {name} to sell"));
    }
    let gain = match price.checked_mul(n) {
        Some(g) => g,
        None => return refuse("that sale is beyond any purse"),
    };
    if inv.count(westworld_core::COIN) + gain > inventory::STACK_CAP {
        return refuse("your purse cannot hold that much coin");
    }
    // The sale: goods out, coins in, stock onto the shelf — then both books
    // written down before the answer (D35). A file that cannot be written
    // rolls the sale back whole.
    inv.take_n(request.item, n)
        .expect("the goods were just counted");
    inv.add(westworld_core::COIN, gain)
        .expect("the purse was just measured");
    shop.add_stock(request.item, n);
    if let Some(pid) = &pid {
        if let Err(why) = write_player_pack(&state, pid, inv) {
            eprintln!("the purse could not be written down: {why}");
            inv.add(request.item, n).expect("the rollback fits");
            inv.take_n(westworld_core::COIN, gain)
                .expect("the rollback fits");
            let _ = shop.take_stock(request.item, n);
            return refuse(&why);
        }
    }
    if let Some(file) = state
        .shop_file
        .lock()
        .expect("the shop file lock is not poisoned")
        .as_ref()
    {
        if let Err(e) = file.save(&shop) {
            // The purse was written; the shelf was not. Roll the sale back
            // whole, so the refusal is real and nothing is half-traded.
            inv.add(request.item, n).expect("the rollback fits");
            inv.take_n(westworld_core::COIN, gain)
                .expect("the rollback fits");
            let _ = shop.take_stock(request.item, n);
            return refuse(&format!("the store could not be written down: {e}"));
        }
    }
    // The sale the server just witnessed notes the taker's job (Phase 2,
    // F2): a delivery is a hand-in at the town's counter — the store is the
    // town's trade — and the note rides after the shop's own book. A sale
    // that cannot be noted is logged, not unmade: the sale is the primary
    // transaction, written down twice above, and the job answers the next
    // sale the taker makes.
    let who = pid.clone().unwrap_or_else(|| request.client.clone());
    {
        let mut board = state.board.lock().expect("the board lock is not poisoned");
        if board.note_deliver(&who, request.item, n) {
            if let Some(file) = state
                .board_file
                .lock()
                .expect("the board file lock is not poisoned")
                .as_ref()
            {
                if let Err(e) = file.save(&board) {
                    eprintln!("the board could not be written down: {e}");
                }
            }
        }
    }
    let purse = inv.count(westworld_core::COIN);
    let rows = shop.published(day);
    (
        [(header::CONTENT_TYPE, "application/json")],
        serde_json::json!({
            "ok": true,
            "sold": { "item": request.item, "name": name, "count": n, "gain": gain },
            "purse": purse,
            "rows": rows,
        })
        .to_string(),
    )
        .into_response()
}

/// What has changed since a revision. The usual answer is an empty list.
async fn edits(State(state): State<Arc<AppState>>, Query(q): Query<EditsQuery>) -> Response {
    if !q.client.is_empty() && !touch_client(&state, &q.client) {
        return refuse("a client that never joined cannot ask what changed");
    }
    let edits = state.edits.lock().expect("the edits lock is not poisoned");
    let list: Vec<serde_json::Value> = edits
        .records
        .iter()
        .filter(|(revision, _)| *revision > q.since)
        .map(|(revision, r)| {
            serde_json::json!({
                "revision": revision,
                "x": r.x,
                "y": r.y,
                "z": r.z,
                "block": r.block,
            })
        })
        .collect();
    (
        [(header::CONTENT_TYPE, "application/json")],
        serde_json::json!({ "revision": edits.revision, "edits": list }).to_string(),
    )
        .into_response()
}

async fn file(path: &PathBuf, content_type: &'static str) -> Response {
    match tokio::fs::read(path).await {
        Ok(bytes) => ([(header::CONTENT_TYPE, content_type)], bytes).into_response(),
        Err(e) => (
            StatusCode::NOT_FOUND,
            format!("{} is not on disk: {e}", path.display()),
        )
            .into_response(),
    }
}
