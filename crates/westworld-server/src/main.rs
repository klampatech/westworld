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
//! GET /                      the page
//! GET /client.js             the wasm glue
//! GET /client.wasm           the client module
//! GET /client_bg.wasm        the same module under the name the glue fetches
//! GET /atlas.png             the generated atlas
//! GET /atlas.json            the atlas manifest
//! GET /blocks.json           the block table
//! GET /chunk.bin?x=&z=       one chunk, in the wire format
//! GET /spawn.json            where a new player stands
//! ```

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use axum::extract::{Query, State};
use axum::http::{header, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::Router;
use serde::Deserialize;
use westworld_core::block_table_json;
use westworld_world::World;

/// The seed of the world this server serves. The world file records it too,
/// and a file whose seed is not this world's is refused rather than mixed in
/// (D35).
const WORLD_SEED: u64 = westworld_core::DEFAULT_SEED;

struct AppState {
    world: Mutex<World>,
    web: PathBuf,
    textures: PathBuf,
    client_dir: PathBuf,
}

#[derive(Debug, Deserialize)]
struct ChunkQuery {
    x: i32,
    z: i32,
}

#[tokio::main]
async fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let port: u16 = flag(&args, "--port")
        .and_then(|p| p.parse().ok())
        .unwrap_or(8080);
    let root = flag(&args, "--root").unwrap_or_else(|| ".".to_string());
    let release = !args.iter().any(|a| a == "--debug-client");

    let root = PathBuf::from(root);
    let state = Arc::new(AppState {
        world: Mutex::new(World::new(WORLD_SEED)),
        web: root.join("assets/web"),
        textures: root.join("assets/textures"),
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
        .route("/spawn.json", get(spawn_json))
        .with_state(state);

    let addr = format!("0.0.0.0:{port}");
    let listener = tokio::net::TcpListener::bind(&addr)
        .await
        .unwrap_or_else(|e| panic!("cannot listen on {addr}: {e}"));
    println!("westworld server on http://localhost:{port}");
    println!("  world seed   {WORLD_SEED}");
    println!(
        "  client       {}",
        if release { "release" } else { "debug" }
    );
    axum::serve(listener, app).await.expect("the server runs");
}

fn flag(args: &[String], name: &str) -> Option<String> {
    args.iter()
        .position(|a| a == name)
        .and_then(|i| args.get(i + 1))
        .cloned()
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

async fn spawn_json(State(state): State<Arc<AppState>>) -> Response {
    let spawn = state
        .world
        .lock()
        .expect("the world lock is not poisoned")
        .spawn();
    (
        [(header::CONTENT_TYPE, "application/json")],
        serde_json::json!({ "position": spawn }).to_string(),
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
