# HANDOFF.md — live state for the next session

Read this before `docs/SPEC.md`. The spec says what the game is; this says
where the build actually is.

---

## 2026-12-04 — Ride a horse (D47)

- **What landed.** `westworld_core::model` — a character is a tree of
  **tapered, pivoted boxes** posed by a gait whose phase is *distance over
  stride*, so a standing horse stands still and the legs do not speed up
  with the frame rate; `tools/asset-gen`'s `model.rs` generates the horse
  and the rider (D18), and the client draws them through the **same atlas
  and vertex format as the terrain**, so the renderer learned nothing new.
  `westworld_sim::horse` — a horse is not a faster player: it is **bigger**
  (2.4 tall, a 2.2 footprint, three capsules on one body so the head cannot
  pass through a wall the middle stops at), **faster** (trot 5.6, gallop
  9.0, both asserted at compile time to beat a person's walk and sprint) and
  it **does not strafe**. `westworld_server::horses` — the server owns the
  horse exactly as it owns the player (D30): it places the four at the
  town's hitching rails, decides who may mount by measuring reach against
  **its own** position for the player, moves it while ridden, and publishes
  it. The client predicts the ride with the same sim body and is corrected
  by the same reconciliation (D12).
- **What was verified, and how.** `cargo test --workspace` — **315 tests, 0
  failures** (was 249); `cargo clippy --workspace --all-targets -- -D
  warnings` — clean; `cargo fmt --all -- --check` — clean; `cargo build
  --release` — clean; `tools/build-wasm.sh` produces a **2,434,262-byte**
  module and a **36,017-byte** `client.js`. In a headless Chromium at
  1280x720 against a server started `--no-world --spawn 34,16`: **four
  horses** published and drawn at **1,056 entity triangles**; the proof
  walked to the nearest with the `W` key a person presses — **3.74 blocks**,
  arriving **2.35** from it — pressed `E`, and the server mounted the body
  (`riding: true`, at the horse's own position, `refusal: ""`); `W`+`Shift`
  then covered **26.21 blocks in 2.92 seconds = 8.97 blocks a second** over
  **15 samples**, still mounted; `E` again left the player on the ground
  (`grounded: true`) with the horse **38.58 blocks** behind and its `rider`
  null. The negative control (D38) is the same keys against `--no-horse`:
  `mounted` stays **null** and the frame draws **0 entity triangles**. The
  pictures are `docs/proofs/horse-*.png`; the harness is
  `tools/proofs/horse.sh` + `tools/proofs/horse.py`.
- **What is NOT verified.** Nothing here was done by a human with a mouse —
  the horse was **looked at in screenshots only**, so "rides like a horse"
  is a judgement from five still frames plus a speed number, not from
  someone in the saddle. The proof points the camera with `set_look`
  because a headless browser cannot lock a pointer, so the rider's view
  while turning was never exercised. The gait is **not** checked against
  anything: no test or measurement says the legs move correctly, only that
  the model poses and draws. A ridden horse's position is **not persisted**
  — it is back at its rail after a restart, which is a stated limit (an
  entity's position is a session fact; the world file is a log of block
  edits). The horse's jump was never ridden in a browser. There is still
  **no NPC**, no sound, no inventory, no pause menu, and no second client
  drawing the first one's body.
- **Not done on purpose.** No `.github/workflows/` — the pushing identity
  cannot write workflow files, so CI is Kyle's to wire.

## 2026-12-03 — The western town (D46)

- **What landed.** `crates/westworld-world/src/town.rs` — the town, hand-
  authored on a street axis: one street running north, **nine buildings** on
  two rows with every street-facing wall on a shared front line
  (`WEST_FRONT`/`EAST_FRONT`), boardwalks both sides, **four hitching
  rails** at the kerb, a water tower closing the north end, a **nine-pole,
  sixteen-wire** telegraph line that leaves town at both ends, a church
  steeple, a corral, a wagon, barrels, crates and street lamps. It is
  **4,254 block placements over 4,035 cells and 190 detail boxes**. The
  generator levels a **29x101 pad** at y=63 and eases the country into it
  over six blocks, so the town is part of the generator and not an edit the
  log has to remember (D35); a test asserts the ground never steps by more
  than one block across the whole margin. The server gained `--no-town`
  (the negative control) and `--spawn x,z` (the server places the proof's
  camera, because the server owns the player — a client that teleports
  itself is corrected straight back).
- **What was verified, and how.** `cargo test --workspace` — **249 tests, 0
  failures** (was 229); `cargo clippy --workspace --all-targets -- -D
  warnings` — clean; `cargo fmt --all -- --check` — clean; `cargo build
  --release` — clean; `tools/build-wasm.sh` produces a **2,392,954-byte**
  module and a 35,322-byte `client.js`. In a headless Chromium at 1280x720,
  **four cameras**, each photographed twice — with the town and with
  `--no-town`: the approach at the street's south mouth, the middle of the
  road, the north end looking back south, and the world's own spawn point.
  With the town the frame is **10,978 to 14,156 triangles** at **30 to 46
  fps** under software rendering; the controls are **9,362 to 9,884
  triangles** and show the same camera with no street, no buildings and no
  tower. The pictures are `docs/proofs/town-*.png`; the harness is
  `tools/proofs/town.sh` and `tools/proofs/town.py`.
- **Four real defects the tests caught, all of them silent.** `Town::new`
  built every building and **never recorded it in the plan**, so all six
  building tests had been passing against an empty list; the seam test
  compared a chunk against **each placement in turn** rather than the
  plan's effective block, so a door (a hole cut in a wall laid first) read
  as a missing block; the "nothing floats" test demanded something
  directly under every block, which a roof over a hollow room cannot
  satisfy — it is now a flood fill from the ground, with the water tank's
  legs counted as support; and the porch and hitching-rail tests picked
  their box by z alone, so the **east row's porch answered for the west
  row's** and the saloon's rail answered for the general store's.
- **What is NOT verified.** Nothing here was done by a human with a mouse.
  The town was **looked at in screenshots only** — no one has walked it, so
  "reads as a western town" is a judgement from four still frames and not
  from a person standing in the street. The control cameras are **not at
  the same height** as the town cameras: the pad levels the ground to 63
  where the natural ground is 62 or 64, so the control eye is up to two
  blocks off (the approach control is 2 higher, the north-end control 1
  lower, the middle-of-the-road control identical). The town is **one
  hand-authored town**: it does not vary with the seed, which is D31's own
  order. It is **invisible from more than about 24 blocks away** — the
  client keeps a square of chunks of radius 2 (D28), so from thirty blocks
  out the town is not streamed at all; that is the streaming radius's
  business, not the town's. There is still no horse, no NPC, no sound, no
  inventory, and no second client drawing the first one's body.
- **Not done on purpose.** No `.github/workflows/` — the pushing identity
  cannot write workflow files, so CI is Kyle's to wire.

## 2026-12-03 — The server owns the player (D30, D44)

- **What landed.** Each client has a `Session` on the server holding the
  same `westworld-sim` capsule the client predicts with, advanced on the
  server's own **60 Hz** clock, one queued input per tick. `POST /input`
  carries a client's ordered inputs and **waits for the server's clock to
  consume them** before answering with the authoritative position, the
  velocity, and **the number of the last input consumed** — so the client
  compares the server's answer for input *n* with **its own answer for input
  *n***, rewinds, replays what the server has not seen, re-records the new
  answers, and eases the camera over the difference (a correction over two
  blocks snaps instead). `GET /players` publishes every player. D44 adds the
  two rules that make it not snap at startup: the server publishes a body
  that has already landed (120 ticks), and the client does not tick a body
  with no ground under it.
- **What was verified, and how.** `cargo test --workspace` — **229 tests, 0
  failures**; `cargo clippy --workspace --all-targets -- -D warnings` —
  clean; `cargo fmt --all -- --check` — clean; `cargo build --release` —
  clean; `tools/build-wasm.sh` produces a **2,392,954-byte** module and a
  35,322-byte `client.js`. In a headless Chromium against a server started
  with **`--desync 3`** (it publishes a position three blocks east of what it
  simulates, and does not touch the simulation): with reconciliation on, the
  client ends **exactly 3.000 blocks** from the server's own truth, measured
  error **0.0000**, after **34 corrections** over **573 inputs in 35
  batches**, having walked **14.17 blocks**; with **`?reconcile=0`**, the same
  lie leaves the client at its own simulation's answer — **0 corrections**,
  error still measured at **2.9983**, and the client within **0.002 blocks**
  of the server's simulation, which is D12's "same code both sides" measured.
  The harness is `tools/proofs/predict.py`; the pictures are
  `docs/proofs/predict-reconciled.png` and
  `docs/proofs/predict-not-reconciled.png`.
- **Two bugs the negative control caught.** The switches (`?edit=0`,
  `?reconcile=0`) were applied by the page **before the client existed** —
  `start()` boots asynchronously — so they were silent no-ops and `?edit=0`
  had never actually turned the edits off. They are now applied once the
  client reports ready. And a server left running from an earlier session
  (18:48, port 8124) answered the proof instead of the one it started: the
  harness now refuses to run against a server that does not answer
  `/players`.
- **What is NOT verified.** Nothing here was done by a human with a mouse.
  Mouse look still cannot be proved headless (the proofs point the camera
  with `set_look`); sprint and jump are covered by `westworld-sim`'s tests and
  were not exercised in a browser. A second client **drawing** the first
  one's body is not built — `/players` publishes them and the client ignores
  them, so the § 8 architecture check stays unticked. WebTransport is still
  not the transport (D29); this is HTTP. There is no town, horse, NPC, sound
  or inventory.
- **Not done on purpose.** No `.github/workflows/` — the pushing identity
  cannot write workflow files, so CI is Kyle's to wire.

## 2026-12-03 — The foundation: a workspace that builds, a server that serves, a world that renders

- **What landed.** The five crates and the asset generator are in the tree
  and build; the server serves the page, the glue, the client module, the
  atlas, the block table, the chunks and the spawn point; the client meshes
  what it is sent and draws it with WebGL2. The mesher does greedy merging
  with per-corner ambient occlusion and one low sun in the west whose
  shadows reach across chunk borders; a software renderer beside the WebGL2
  one renders the same frame on the CPU so the pipeline is testable natively
  (`cargo run --release -p westworld-client --example mesa -- out.png`).
- **What was verified, and how.** `cargo test --workspace` — **174 tests,
  0 failures**. `cargo clippy --workspace --all-targets -- -D warnings` —
  clean. `cargo fmt --all` — clean. `cargo build --release` — clean, and
  `tools/build-wasm.sh` produces a 2,334,421-byte `client_bg.wasm` and a
  31,748-byte `client.js`. In a headless Chromium at 1280x720 against the
  dev server: **25 chunks held and meshed, 11,898 triangles, 39 fps** under
  software rendering, and holding `W` for two seconds moved the body
  **6.85 blocks (3.43 blocks a second, against the simulation's 3.4)**,
  walking down a step on the way. The picture is
  `docs/proofs/foundation-mesa.png`; the harness is
  `tools/proofs/foundation.py`.
- **What is NOT verified.** Mouse look: the proof cannot lock a pointer in a
  headless browser, so the camera was pointed with `set_look`. Sprint, jump
  and stopping at the foot of a step are covered by `westworld-sim`'s own
  tests but were not exercised in the browser. The client is **not**
  server-authoritative yet: it predicts the player and nothing corrects it,
  there are no edits, no persistence, no town, no horse, no NPC, no sound and
  no inventory. `docs/SPEC.md` § 8's other boxes are unticked and that is the
  truth.
- **Not done on purpose.** No `.github/workflows/` — the pushing identity
  cannot write workflow files, so CI is Kyle's to wire. The dev server
  serves the release client by default (D33).

## 2026-12-03 — Break and place blocks, with the server owning the edits

- **What landed.** A voxel ray in the client (Amanatides and Woo, ten native
  tests) finds the block and the face under the crosshair; a click asks the
  server to break it or to place the selected hotbar block against that face;
  **the server** decides, writes the edit to `.world/edits.wed` before it
  answers, and sends the changed chunk back. The client re-meshes the chunk
  and its neighbours over the following frames, and polls `/edits?since=` so
  another client's edit reaches it. A hotbar of eight blocks — chosen by
  number keys, the wheel, or a click — is built from the server's block
  table, and `?edit=0` turns the edits off for proof captures (D38).
- **What was verified, and how.** `cargo test --workspace` — **202 tests, 0
  failures**; clippy `-D warnings` clean; `cargo fmt --all` clean; release
  build clean; `tools/build-wasm.sh` produces a 2,377,368-byte module. In a
  headless Chromium: the crosshair found block **(7,63,7)** and its east
  face, the client held block 6 there, asked for a break, and afterwards held
  **air**; the server's chunk changed too. The server was then killed and
  started again: the chunk came back **byte-identical** and a fresh page
  still held air at (7,63,7). Every refusal path was exercised against a live
  server — placing into a solid block, breaking air, an unknown client, an
  unknown block id, a height outside the world — and each answered **HTTP
  400** with its reason. Pictures: `docs/proofs/edits-hole.png`,
  `docs/proofs/edits-hole-after-restart.png`; harness:
  `tools/proofs/edits.py`.
- **What is NOT verified.** A **second client** seeing the first one's edit
  was not exercised in two browsers — the revision poll is implemented and
  the endpoint answers, but only one session was run. Placing a block was
  exercised against the server's API, not through the browser's right click.
  There is still no server-owned player: the client predicts the body and
  nothing corrects it (D30), so the architecture check stays unticked.
- **Left in the world file.** `.world/edits.wed` holds the proof's own edits
  (it is gitignored). Delete it for a pristine country.

## THE ONE NEXT TASK

**Phase 0, item 8: one NPC walks a daily schedule.**

Concretely: a townsman the **server** owns (D30's rule again — the horse is
the pattern to copy, `crates/westworld-server/src/horses.rs`), with a
schedule keyed to the world's clock: a place to be at each hour of the day,
and a walk between them along the street the town already generates (D46).
It needs a model from `tools/asset-gen` (D18, D47 — a tree of tapered,
pivoted boxes; the horse and the rider are the worked examples), a gait
posed by distance over stride so it stands still when it stops, a path that
goes along the boardwalk and through doorways without walking through
walls, and a way for the client to draw it from what the server publishes.
Prove it the way the town and the horse were proved: a picture of the NPC
at each stop of its day, a measurement that it actually moved between them,
and a negative control with the NPC taken away (`--no-npc`, D38).

Two things to decide and write down as the next D-number: whether the
schedule is a **fixed list of stops** or something the NPC chooses, and
whether the world's clock is a **real day/night** (which Tier B's day/night
and Tier C's heat both want) or only a number the schedule reads. Pick one
and say what was rejected.

## THE ONE NEXT TASK (superseded)

**Phase 0, item 3 and the architecture check: the server owns the player
(D30).**

Concretely: `POST /input` carrying this client's ordered inputs and the
number of the last one the server consumed; a `PlayerSession` per client on
the server advancing the same `westworld-sim` body at 60 Hz; the answer
carrying the authoritative position and that input number; the client
comparing the answer with **its own answer for that same input**, rewinding,
replaying what the server has not seen, and easing the camera over the
difference — with a `?desync=3` switch on the server and a `?reconcile=0`
switch on the client, so the reconciliation can be proved by a server that
lies.

## THE ONE NEXT TASK (superseded)

**Phase 0, item 4: break and place blocks, with the server owning the
edits (D32).**

Concretely: a voxel ray in the client (Amanatides and Woo, tested natively)
that finds the block and the face under the crosshair; a request to the
server to break or place; the **server** applying the edit to the chunk it
owns and answering with the changed chunk; the client re-meshing the chunk
and its neighbours over the following frames; and a `?edit=0` diagnostic
switch so a proof capture cannot change the world it measures (D38). The
edit log (D35) comes with it, so the holes survive a restart.

## CURRENT STATE

**2026-12-03 — The server owns the world, the player and the town. The
client draws the country and follows the server's answer for its own body.**

The `westworld` clean-room rebuild has a workspace that builds, a server that
serves, and a browser client that meshes and draws mesa country streamed from
the server, breaks and places blocks through it, and reconciles its predicted
body against the server's authoritative one. On the country stands a
hand-authored western town — a street, two rows of buildings fronting it,
hitching rails, a water tower and a telegraph line — placed by the generator
and not remembered by the edit log. See the entries above for what was
measured.

The Phase 0 checklist in `docs/SPEC.md` § 8 has **four** boxes ticked — the
world renders in a browser, the world is bigger than one chunk with the seam
lit across it, break/place with persistence, and the town. Still unticked:
walk/sprint/jump/mouse look (proved in pieces, but not by a human with a
mouse), the horse, the NPC, and the headless full loop. The architecture
check is **half** measured: the server owns the player, and a second tab
does not yet draw the first one's body.

| | |
|---|---|
| Repo | `github.com/klampatech/westworld` (public) |
| Local path | `~/Development/westworld` |
| Canonical spec | `docs/SPEC.md` |
| Phase | 0 — the proof |
| Crates | `westworld-core`, `-world`, `-sim`, `-server`, `-client`, `tools/asset-gen` |
| Tests | 249, all passing |
| Dev server | `./target/release/westworld-server --port 8099` |
| Proofs | `tools/proofs/*.sh` — each starts its own server on its own port |

### What the previous session left behind

**2026-12-03 — The repo exists. Nothing is built yet.**

`westworld` is a clean-room rebuild of the western survival crafting game.
The plan was ported from the sibling repo `klampatech/western`: the spec
(`docs/SPEC.md`), the art direction (`docs/ART-DIRECTION.md`) and the asset
pipeline (`docs/ASSET-PIPELINE.md`). **No code came across.** The crate
namespace was renamed `western-*` → `westworld-*`; nothing else was renamed.

## How the build is running

Codex (MiniMax-M4, medium reasoning effort) is driving the implementation in
this repo, one session per task, committing to a branch and updating this file
at the end of each session. So:

- **The branch is the history.** Read `git log --oneline -20` to see what has
  actually landed, in order, with its verification notes.
- **This file is the state.** If it disagrees with `git log`, `git log` wins.
- **Commits are the unit of progress.** A session that ends without a commit
  that builds has not landed anything.

## The rules that keep this honest

- Never push to `main`. Branch → PR → review → merge. Kyle merges.
- Every PR lands with `docs/SPEC.md` and `HANDOFF.md` updated.
- "Compiles" is not "works". "Tests pass" is not "fun". Say which one you did.
- No Mojang assets, ever. Everything is generated by `tools/asset-gen` and
  checked against the art-direction rules.
- The world lives on the server. A single-player session is a server session
  with one client. There is no offline path (D13).
