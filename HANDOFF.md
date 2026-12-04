# HANDOFF.md — live state for the next session

Read this before `docs/SPEC.md`. The spec says what the game is; this says
where the build actually is.

---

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

**2026-12-03 — The foundation is in. The client draws the country.**

The `westworld` clean-room rebuild has a workspace that builds, a server that
serves, and a browser client that meshes and draws mesa country streamed from
the server. See the entry above for what was measured.

The Phase 0 checklist in `docs/SPEC.md` § 8 has two boxes ticked — the world
renders in a browser, and the world is bigger than one chunk with the seam
lit across it. Everything else is unticked.

| | |
|---|---|
| Repo | `github.com/klampatech/westworld` (public) |
| Local path | `~/Development/westworld` |
| Canonical spec | `docs/SPEC.md` |
| Phase | 0 — the proof |
| Crates | `westworld-core`, `-world`, `-sim`, `-server`, `-client`, `tools/asset-gen` |
| Tests | 174, all passing |
| Dev server | `./target/release/westworld-server --port 8099` |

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
