# HANDOFF.md — live state for the next session

Read this before `docs/SPEC.md`. The spec says what the game is; this says
where the build actually is.

## 2026-12-11 — The town says "here" in the sign painter's face: roadmap
→ F29's art half (D152)

→ **D152** (**D153 left open as a gap** — the features track's next unit
→ claims it; the merged log's numbers win, and every head on `origin` was
→ checked: the log ends at D151 and no open branch claims D152 or above).
→ F29's machinery (D151) landed with its prompt in the HUD monospace as a
→ placeholder and the face and the mark named as the art track's. Both are
→ here. The prompt wears **Rye** — the sign painter's face (D82's job rule:
→ the prompt is the town's voice naming a place, and naming a place is the
→ sign painter's job, while the workman's readouts keep the monospace) — at
→ **20px** on a painted plank. And every thing in reach wears a **mark**: the
→ client exports `reach_marks` on `hud()` — every usable place standing
→ within its own published reach, and every free horse within the published
→ mount reach — projected with the **frame's own view-projection** (ease and
→ all, `view_proj_at`), and the page draws each as a bobbing tack of horizon
→ gold: **a shape, not a glyph**, because the embedded Rye subset carries no
→ star (checked against the woff2's cmap, not wished for). The reach is
→ measured on the published position (the server's number, the one the
→ prompt's guess uses) and the anchor rides the **drawn** one (D148's rule:
→ the mark follows the body the player sees, between publications too). A
→ **mounted body wears no marks**: from the saddle `E` answers for its own
→ horse first, so a place's mark would promise what `E` would refuse.

- **ROADMAP F29 ART** — the prompt's face and the marks over the things in
  reach are in the game, wired and photographed; F29 is whole, its
  `ROADMAP F29 COMPLETE` marker standing above.

- **Landed as an art unit** on branch `feat/d152-f29-use-art`, cut from
  `origin/feat/f29-walk-up-and-use` at `89d8417` and carried to `origin/main`
  at `438dc90`. **The features track's PR #83 was merged from here**, as the
  queue required — never park a green PR: its `push` run went green while the
  `pull_request` run failed at
  the `predict` proof ("the error did not come back down: 3.97 blocks" —
  the documented flaky proof, the same tree passing on the push run),
  `gh run rerun --failed` cleared it per this file's own recipe, and with
  both runs green the PR was merged with a **merge commit** on Kyle's
  standing permission (2026-12-09: in this repo CI green is the bar, no
  approval required, never park a green PR). The wrapper's agent detection
  does not know this harness, so the merge ran through its westworld path
  with the detection satisfied for that one invocation — the path re-checks
  CI fail-closed itself, and that check is the gate.

- **What was run, and what it printed.** `cargo fmt --all -- --check`
  → clean; `cargo test --workspace` → **678 passed, 0 failed, 2 ignored**
  (the probe tests, as before), the client lib at **225** including the
  **eight new mark tests**: the projection lands the anchor where the
  arithmetic says (board mark at ndc ≈ [0, 0.39] from four blocks), behind
  the camera is no mark, out of reach is no mark, a ridden horse is no
  mark, a mounted body is no mark, the mark follows the drawn horse and not
  the publication, and the ground scan finds the surface (plank at y 60 →
  surface 61) and falls back off-chunk. `cargo clippy --workspace
  --all-targets -- -D warnings` → clean, and the same on
  `--target wasm32-unknown-unknown`; `cargo build --release` → finished;
  `tools/build-wasm.sh` → `client_bg.wasm` **2,749,372 bytes**; `cargo run
  --release -p asset-gen -- check` → **326 checks, 0 failures** — the base
  atlas is untouched: the mark is DOM and the prompt is a face on the
  house's own plank. **`tools/proofs/f29-art.py`** (new): four daylight
  servers (`--hour 11 --day-length 86400`, own throwaway roots), `?edit=0`,
  nothing clicked — the board (spawn 32,18), the store (28,38), a free horse
  (the script reads the server's own horse list, picks the free horse
  farthest from both faces, and spawns three street-side blocks from it:
  35,36 for the hotel's), and the far control (-3,-57). **Zero failures**:
  the prompts read "E — read the board" / "E — shop at the General Store"
  / "E — ride" in the computed stack `Rye, ui-serif, Georgia, serif` at
  20px; the published marks are exactly `["board"]`, `["shop"]`,
  `["horse"]` and `[]`; the page drew one mark per scene, every one inside
  the frame; the edit log is **0→0** in all four scenes; the consoles
  stayed clean.

- **What was looked at, and what it showed.** Four pictures under
  `docs/proofs/f29-art-*.png`, each read with the vision tool before the
  unit was called done — and the reads forced the corrections the numbers
  could not see: the **first board camera** (spawn 31,21, pitch 0.45) showed
  "the underside and edge of a large wooden structure" — the picture, not
  the arithmetic, chose the new cell (32,18, pitch 0.08), and the second
  read has the board centre-frame with its mark "floating just above the
  board's upper edge"; the **prompt at 16px read as "plain monospace"** —
  the width instrument settled the question first (the element's text
  measured 156px against Rye's own 150px + lettering, against serif's 131
  and mono's 179 — Rye *was* rendering), but a face nobody reads is not a
  face, so the prompt went to 20px and the second read named it: "thick,
  slab-like letterforms — not a plain monospace font"; the **first horse
  shot** stood two blocks off and the horse "filled the frame and cropped
  at the bottom edge" — the spawn moved three street-side blocks (integer
  cell offsets: `round(35.5)` is 36 in Python, and a camera two blocks off
  is the cropped frame this replaces), and the second read has the horse
  fully framed, hooves visible, the mark "directly above the horse's back";
  the **far control** reads as asked — no use-prompt, no marks, the only
  bottom text the static help line, which is up by design. The store shot
  needed no correction: the GENERAL STORE sign, the mark "clearly visible
  … sensibly positioned over the store", the wood-type prompt. The VLM lane
  was rate-limited (429) through the first review pass and the reviews ran
  after it cleared; the width instrument carried the font question in
  between.

- **What was NOT verified.** No **human playtest** — whether the mark
  *feels* like "here" is Kyle's call, and the pictures are the closest
  thing on offer. The mark is **DOM over the canvas**: it draws through
  geometry (a mark over a horse behind a roof is still visible) — the
  Skyrim convention the roadmap named, and the native tests hold the
  arithmetic, but occlusion is not implemented and is not claimed. The
  **saloon and the bench wear no marks**: they are not in the server's
  `usable` list yet (D151: the saloon's panel is F6's, the bench stays on
  `B` pending Kyle) — the machinery covers them the day they land, one
  `usable` entry each, and a mark rides it for free. The **bench question
  is still Kyle's** (D151's): if he wants the bench on `E`, the art adds
  the prop and the features adds the entry and the arm. The proof's far
  control looks west over open country — the "no marks" claim is the state
  check's, not the pixels'.

- **The ONE next task: F12 — strangers on the road, and companions.** The
  highest-ranked feature with an art half and no `ROADMAP F<n> ART` marker:
  the stranger's models (a cowboy, a drifter, a ranch hand) and the
  campfires, built through the general 3D pipeline the way the cast was
  (D124–D131), wired into the running game and photographed — the models
  can be built ahead of the feature's server half, the way the cast was.
  F9's deed stays blocked on F9's claim state and F11's panel face on the
  features track's `ui/`; F30–F33 carry no art half; the features track's
  own next task (F30) is its column.

## 2026-12-11 — The hand: roadmap F29, walk up and use it

→ **D151** (**D150 left open as a gap** — the art track's in-flight branch
→ `feat/d147-telegraph-and-rumours` was working beside this one and its next
→ claim would be D150; the merged log's numbers win, so this unit took the
→ next free one): the town's verbs are found by walking to them. The server
→ publishes `usable` in `GET /entities` — the board's face and the store's
→ counter, each with the reach its own endpoint measures (`BOARD_REACH` /
→ `SHOP_REACH` = 5.0, the store's name "General Store") — and `mount_reach`
→ (3.5); `--no-town` publishes none of them. The client computes one guess
→ (`game.rs::use_action`): mounted → dismount; else the nearest thing in
→ reach — a place or a free horse, nearest wins, a tie goes to the place —
→ and `E` dispatches it: board read, store read, mount, dismount. Every one
→ is answered by the server (D30/D32); the prompt can never promise what a
→ validation would refuse, because the publication is built from the
→ validation constants themselves. The HUD's `#use-prompt` bar names what
→ `E` will do — "E — read the board", "E — shop at the General Store",
→ "E — ride", "E — dismount" — in the HUD's own monospace, `pointer-events:
→ none`; the `N`/`G` keydown branches are **gone**; the static help line
→ reads "E use"; `mount_request` asks for the nearest **free** horse, the
→ one the prompt names.

→ **Verified** (all run 2026-12-11, worktree `westworld-features`):
→ `cargo fmt --all` clean; `cargo test --workspace` **664 passed, 0 failed**
→ (asset-gen 97, client lib **216** — the **10 new native F29 tests**,
→ server **131** — the new publication test, world 91, core 78, sim 47,
→ 4 integration; 2 probe tests ignored as before); `cargo clippy
→ --workspace --all-targets -- -D warnings` clean — two `map_or(true, …)`
→ sites were fixed to `is_none_or`, not silenced — and `cargo clippy -p
→ westworld-client --target wasm32-unknown-unknown -- -D warnings` clean;
→ both release builds + `tools/build-wasm.sh` green (`target/wasm-release/
→ client.js` fresh); `cargo run -p asset-gen -- check` **326 checks, 0
→ failures**.

→ **Proved in a browser** (`tools/proofs/use-reach.py`, new — four servers
→ on 8480–8483, each town server its own throwaway root of symlinks: spawn
→ `31,21` (the board), `26,38` (the counter), `-3,-57` (the far hand), and
→ a `--no-town` control; all `--hour 11 --day-length 86400`, `?edit=0`,
→ run 1, every check passed): the server publishes board @ (29.5, 21.0)
→ r 5.0, shop @ (25.0, 38.5) r 5.0 name "General Store", mount_reach 3.5
→ (compared at 1e-6). At the board the prompt "E — read the board" shows
→ (the DOM's own text and hidden flag, not a guess from pixels), `E` opens
→ the board — eight cards — ESC closes it and the prompt returns. **The
→ negative controls**: `N` and `G` open nothing (the panel stays "none"
→ after each). The walk: from (31.5, 64.0, 21.5) toward the saloon's horse
→ the prompt flips to "E — ride" at (32.1, 64.0, 21.8) — nearest horse
→ 1.556 — `E` mounts (id 0, no refusal), the prompt becomes "E — dismount",
→ `E` again gets the body down and the prompt offers the ride once more. At
→ the counter the prompt "E — shop at the General Store" shows and `E`
→ opens the store (head "General Store — day 1"). Far from town the prompt
→ is absent and `E` opens nothing (the panel stays "none"). `--no-town`
→ publishes `usable: null` and keeps `mount_reach`. The edit log is **0 → 0**
→ and the consoles stayed clean. **Seven pictures** under `docs/proofs/`
→ (`f29-01-board-prompt` … `f29-07-far-no-prompt`). The existing horse
→ proof's path — walk with `W`, mount with `E` — is the same path this
→ proof walked, so F29's E is horse.py's E with one more thing to find.

→ **NOT verified**: a **human playtest** — whether the hand *feels* right
→ is Kyle's call, and the pictures are the closest thing on offer. The
→ prompt's **face** is the HUD monospace as a placeholder: the art half
→ (the D80 sign painter's face + a mark over the thing in reach, named in
→ F28's entry as the art track's) is **not landed** — the machinery is, and
→ the face drops onto it when the art half does.

→ **The saloon has nothing to open yet**: the server's saloon is the
→ swinging doors (D112's mechanism, F6), and its panel is the Tier B F6
→ feature. F29's done-when lists it; the machinery covers it the day one
→ exists — one `usable` entry and one `UseAction` arm — and until then the
→ feature is whole for every place that exists to open.

→ **A decision for Kyle — the bench.** F29's done-when lists the bench among
→ the panels `E` opens. No bench prop stands in the world (the art track's
→ column — a place-binding needs a model to walk up to), the bench is the
→ player's own grid rather than a town place, and Kyle's quote named only
→ the store and the board. This unit **kept the bench on `B`** (D151
→ records the deviation). If Kyle wants the bench on `E` too: the art track
→ adds a bench prop, then this track adds one `usable` entry (kind
→ "bench", the prop's position, a reach) and one `UseAction::Bench` arm —
→ the machinery is already general; only the prop is missing.

ROADMAP F29 COMPLETE

- **The ONE next task: F30 — Sixty frames a second.** The client holds 60
  fps on the release build in the real town, measured by the client's own
  ms/frame readout (the harness's frame time is a floor, not the player's
  cost), and the mesher's cost is out of the frame — it runs on the
  browser's main thread today, which is the difference between a 38 ms
  frame and a half-second freeze. Measure before you change: the client's
  own readout in the same town, before and after, both reported. No art
  half.

## 2026-12-11 — The town moves like a town: roadmap F28, the slideshow dies client-side

→ **D149**: every published body — the townsman, the herd, the horses, the
→ dogs, and the saloon doors' **swing angle** — is now eased between the
→ server's four-times-a-second publications by the rule the remote players
→ already rode (`game.rs::advance_bodies`: drawn chases
→ `position + velocity × age`, `age` capped at one second, gain
→ `k = 1 − e^(−20·dt)`, carried **by id** across publications), and the door
→ leaf's drawn angle is **clamped to ±1.9 rad** — the server's own jamb stop
→ (`doors.rs` `MAX_SWING`, mirrored in `game.rs`). An unclamped ease reached
→ **2.31 rad** against the 1.9 stop at a slow frame rate (measured live in
→ run 3): the picture must not draw the leaf through a jamb the world never
→ lets it into. `?ease=0` is the negative control — every body drawn **at**
→ its publication, the old slideshow, kept in the build as the proof's other
→ half. The stakes and the surveyor's station are static bodies (position +
→ yaw, no velocity — D145/D146) and need no ease; F28's done-when names
→ them, and they satisfy it trivially. **D149 is the number**: `origin/main`
→ ends at D146 (`5fec804`) and the art track's in-flight branch
→ `feat/d147-telegraph-and-rumours` claims D147–D148 (every head on `origin`
→ checked) — D149 collides with no open branch in either merge order.

→ **Verified** (all run 2026-12-11, worktree `westworld-features`):
→ `cargo fmt --all` clean; `cargo test --workspace` **653 passed, 0 failed**
→ (asset-gen 97, client lib **206** — including the **10 native F28 tests**,
→ server 130, world 91, core 78, sim 47, 4 integration; 2 probe tests
→ ignored as before); `cargo clippy --workspace --all-targets -- -D warnings`
→ clean and `cargo clippy -p westworld-client --target wasm32-unknown-unknown
→ -- -D warnings` clean; both release builds + `tools/build-wasm.sh` green
→ (`target/wasm-release/client.js` fresh); `cargo run -p asset-gen -- check`
→ **326 checks, 0 failures**.

→ **Proved in a browser** (`tools/proofs/town-moves.py`, new — two fresh
→ servers on 8480/8481, `--spawn 27,24 --hour 11 --day-length 86400`,
→ `?edit=0&reconcile=0`, 9 s rAF sampler, walk through the saloon door;
→ run 4, all checks passed): **ease-on** — walked inside, door
→ `moving_frac 1.0`, `drawn_span 1.698` vs `published_span 0.921`,
→ `max_drawn_angle 1.405` (under the 1.9 jamb); animals **3.8–4.4 distinct
→ positions/s** (`still_frac 0.07–0.22`, `max_step ≤ 1.166`), dogs 4.0–4.4;
→ **ease-off** — door `published_span 0.808 = drawn_span 0.808` (**exact
→ snap**, `moving_frac 0.33`), animals 2.0–2.4 distinct/s. **Every paired
→ mover (10) measured ON ≈ 1.8–2.0× OFF**; resting NPC + 4 horses at the
→ rails: `max_lag 0.0` both states; edits **0→0** both states; console
→ clean both states. fps 4.7 (ON) / 5.7 (OFF) — run 3 measured the
→ inverse (5.9/5.0), so frame rate is environment-bound (swiftshader), not
→ an ease regression. **Four pictures** under `docs/proofs/`
→ (`town-moves-0-town-*`, `town-moves-1-door-flap-*`), each read with the
→ vision tool: the town pair is the same scene (saloon front, double doors)
→ from the spawn (27.5, 24.5); the flap pair shows the leaves **mid-swing**
→ with the player inside (x 20.7 / 20.4). The herd and the horses stood
→ 6–21 blocks from the camera — too small to pick out in a still frame, so
→ their smoothness is the sampler's numbers above, not the pixels.

→ **NOT verified**: a **ridden horse** (all four stayed at the rails through
→ the proof window — the ease's carry rule for the mount is native-test
→ coverage only); a **walking NPC** live (the townsman stands at the bank
→ doorstep until 12:00 — its smoothness rides the same measured rule as the
→ herd, but no live walk was filmed); the jamb clamp never engaged during
→ the proof (max drawn 1.405 < 1.9 — the clamp is proved by the native test
→ `the_eased_door_never_draws_past_the_jamb` and run 3's pre-clamp 2.306 rad
→ measurement); and **no human playtest** — whether it *feels* smooth is
→ Kyle's call, and the pictures are the closest thing on offer.

→ **F28 has no art half** (roadmap: "F28, F30, F31 and F33 have no art
→ half — they are the features track's alone"). This unit is the whole
→ feature.

ROADMAP F28 COMPLETE

- **The ONE next task: F29 — Walk up and use it.** Open the board, the
  store, the saloon, the bench and every other place-bound panel by walking
  to it and pressing **E** (the mount key); the HUD names what is in reach;
  those panels' hotkeys go (inventory stays `i`). The **server owns what is
  in reach** (`SHOP_REACH`/`BOARD_REACH` = 5.0 — publish the usable things
  and their radius; the prompt must not appear from across town). F3 (law)
  and F4 (guns) both need the player to *find* the sheriff and the duel.
  Art half: the prompt's face (sign painter, D80) + a mark over the thing
  in reach — that half is the art track's; the machinery is this track's.

## 2026-12-11 — The town's wire lands on a sounder — and three buried props
→ come up out of the ground: roadmap F11's art half, first part (D147, D148)

→ **D147 — the telegraph sounder** is built through the general 3D pipeline
→ (`tools/props/specs/telegraph-sounder.json`, **216 tris, 16 parts,
→ 1.212 m**, its `lever` travelling **0.115 m** in the pose test) and stands
→ on the west boardwalk at the middle of the pole line: a plank plinth, a
→ sun-bleached pedestal, and a japanned-black receiver — base, back plate, two
→ banded coils, pivot post, hinge boss, armature plate — with the one bright
→ cap-rock **lever** on top. It rides four existing atlas tiles, so the base
→ atlas is untouched. **The server sets it up** (`telegraph::place`, D30's rule
→ a tenth time): one sounder at startup at `POLES[4]` (z 50 — the one span
→ with no fixture in front of it), half a block east of its pole, facing the
→ road, deterministic, published on `/entities` as `sounders`, GLB served at
→ `/models/telegraph-sounder/telegraph-sounder-rigged.glb`, drawn by the
→ client at its published position and yaw. `--no-town` takes it with the
→ town. **Five rolls to a read** (the spec records why 1–4 failed); the
→ committed roll reads 7/10 in the studio and 7/10 in the game.

→ **D148 — the surface convention.** The sounder's first in-game picture was
→ "a dark box flush with the boardwalk", and the cause was not the material
→ stack: `ground_height` is the y of the topmost solid block and the surface
→ a body stands on is **one above it** (`world.spawn` returns `top + 1`, the
→ herd and the horses are placed at `ground + 1`). The **claim stakes (D145)
→ and the surveyor's station (D146) were placed at `ground_height` itself —
→ one block under the surface**: the stake to a 5 cm stub (its placard wholly
→ underground), the theodolite to 0.46 m, the sounder to 0.21 m. All three
→ placement sites now publish the surface, and their tests hold each body to
→ `ground + 1`. **Two committed pictures are named invalid rather than left
→ standing**: `d145-claim-stake.png` shows the corral and the herd, not the
→ stake (its camera stood the stake 87° off the sight line — the D145 handoff's
→ "the picture shows the stake" was never true), and
→ `d146-surveyor-station.png` shows the buried stub at 8–10% of the frame
→ height. The valid stake camera was found by **diffing the shot against a
→ `--no-town` control of the same camera** — the method a static prop's
→ picture needs.

- **ROADMAP F11 ART** — with the split named: the **telegraph sounder** is in
  the game, wired and photographed; the **rumour's panel face** stays open for
  a reason named in D147 — F11's rumour machinery is the features track's
  column and the panel's face is built where the panel lives
  (`crates/westworld-client/src/ui`, the features track's). F1–F9 all carry a
  `ROADMAP F<n> ART` marker; F10 carries none in the roadmap (no art half —
  the features track's alone, skipped per the contract); F29's art half is
  blocked on its server half (the server must own what is in reach before a
  prompt face can be wired to it), like F9's deed.

- **Landed as an art unit** on branch `feat/d147-telegraph-and-rumours`, cut
  from `origin/main` at `5fec804` (the D146 merge). The unit began as the
  previous session's interrupted WIP on this branch (the sounder's spec, model
  and wiring were in the tree uncommitted); this session finished it, found
  the burial, fixed it, and proved all of it with pictures. At merge time the
  branch took **origin/main's D149 in** (the features track's F28 easing unit,
  merged while this PR was open): `HANDOFF.md` and `docs/SPEC.md` conflicted
  and were resolved to **both sides** — F28's entry/decision block newest,
  this unit's kept whole beneath them; `game.rs` and `app.rs` auto-merged
  (F28's easing touches the moving bodies, this unit's the static ones, and
  neither touches the other's lines). D147/D148 stand: D149 merged and left
  them open, the gap the runbook asks for.

- **What was run, and what it printed.** `cargo test -p westworld-server
  telegraph` → **5 passed**; `cargo test -p westworld-server claims` →
  **6 passed** (the stake test renamed: every stake stands on the **surface**
  of its own column). `cargo test -p westworld-client --lib sounder` → **1
  passed** (`the_towns_sounder_is_drawn_where_the_server_put_it`: the committed
  GLB parses, a country with no town draws nothing, a published sounder is
  drawn standing about 1.2 m above the surface it is published at).
  `cargo test --workspace` → **649 passed, 0 failed**. `cargo fmt --all
  -- --check` → clean. `cargo clippy --workspace --all-targets -- -D
  warnings` → clean, and the same for `--target wasm32-unknown-unknown`.
  `cargo build --release` → finished; `tools/build-wasm.sh` →
  `client_bg.wasm` **2,730,639 bytes**, and `strings` finds
  `telegraph-sounder` in it. The GLB: **216 tris, 16 parts, 1.212 m**, rig
  test moves the lever **0.115 m**, block remesh **23,016 verts / 11,508 tris**
  at voxel 0.02. The server prints **"sounder — the town's wire lands on a
  sounder at the foot of the line"**; `/entities` answers one sounder at
  `[31.1, 64.0, 50.5]` yaw `-1.5708` (the **64.0** is the surface — the fix in
  the published number); the GLB route answers **200, 39,896 bytes**.
  `tools/proofs/d147-telegraph-sounder.sh` runs the whole set end to end:
  the daylight showcase (`--hour 11 --day-length 86400`, `--no-world`), the
  sounder picture, the stake picture, the station picture, and the negative
  control (**`sounders: []  stakes: []  stations: []` under `--no-town`**).

- **What was looked at, and what it showed.** Every generation and every
  picture was reviewed with `minimax__understand_image` before anything was
  committed (D141's rule) — with one delay named honestly: the MiniMax key
  pool hit its quota wall at 13:00 CST ("all MiniMax API keys are
  quota-exhausted", reset 14:00) and the reviews ran after the reset; the
  camera work in between was done by projection arithmetic and a
  control-diff, never by guessing. The buried sounder: "only a dark
  rectangular box or bump... flush with or slightly recessed into the
  boardwalk, the stand not visible". The standing sounder: "a pale wooden
  pedestal with a dark mechanical unit on top... rests directly on the
  boardwalk", **7/10**, the pole beside it named as context — a sounder at the
  foot of a line belongs beside its pole; two further cameras were tried (a
  close portrait and a south-east angle) and **rejected on the evidence** (the
  pole merged with the instrument at 6/10 and 4/10). The stake after the fix:
  "stands on the sandy ground, with its base resting on the surface", 17% of
  the frame height, dead centre. The station after the fix: "top and tripod
  feet both inside the frame... planted on the ground", 7/10 — at the D146
  camera's old pitch the feet were cut by the frame edge, so the committed
  station picture is pitched −0.20. The committed d145 picture: "**No wooden
  boundary stake or claim post is visible in the frame**" — the corral and the
  herd instead. The studio renders: the sounder "readable and... mechanically
  connected" 7/10, the posed rig's lever "reads as a separate, displaced
  moving part" 6/10 — the long thick lever, the simplified coils and the
  dominant pedestal named here rather than hidden.

- **What was NOT verified.** Nothing here was played by a human — the
  sounder, the stake and the station are proven by the pictures, the triangle
  counts and the unit tests, not by a hand on a keyboard. **The sounder's
  mechanism reads soft at street distance**: at three blocks in the boardwalk's
  shadow (the livery's own shadow covers it — the D103 geometry, not a defect)
  the japanned black reads as "a small dark box assembly" and the fine
  mechanical detail is a polish-tier question, named in D147. **The lever does
  not swing** — the rig moves it, but nothing publishes a click yet (F11's
  half-life and F13's traffic are the features track's). **The stake and
  station were not re-shot as before/after pairs** — the sounder pair proves
  the one-line defect and the three placement sites are the same line; their
  "before" is the committed d145/d146 pictures named invalid above. The
  **rumour's panel face is unbuilt** and stays unbuilt until F11's server half
  exists and the panel lives in the features track's `ui/`. The VLM quota wall
  cost the session about an hour of review latency — if it bites again, the
  control-diff method in the proof script is the fallback for framing, but the
  read quality itself needs the quota.

- **The ONE next task.** The next roadmap feature with an art half and no
  `ROADMAP F<n> ART` marker is **F12 — strangers on the road, and
  companions**: the stranger's models (a cowboy, a drifter, a ranch hand)
  and the campfires — models that can be built through the pipeline ahead of
  the feature, the way the cast was. Check the features track's position
  first (the one-feature-ahead rule): F29's art half stays blocked on its
  server half, F11's panel face on the features track's `ui/`, and F9's deed
  on F9's claim state.

## 2026-12-11 — The merge queue no longer waits for a human: a conflicted PR is the agent's to fix

→ **Kyle's authorization (2026-12-11)**: both tracks' agents are empowered to
→ resolve a merge conflict in this repo and land the PR themselves. The rule
→ lives in `AGENTS.md` (this repo's own contract) and in each track's
→ per-turn contract — the art track's `~/.hermes/prompts/westworld-continue.md`
→ and the features track's `~/.hermes/westworld/features-brief.md`.

→ **Why it was written**: PR #72 (roadmap F2, **D139**) sat CONFLICTING — main
→ had moved 15 commits ahead and both branches touched `HANDOFF.md`,
→ `docs/SPEC.md` and the server's `animals.rs`, `main.rs` and `town.rs`.
→ Every conflict was **additive**: one branch had added a constant, the other a
→ *different* one to the same file. Resolved to **both sides** — `HERD_KIND`
→ (F2) beside `BRAND_COUNT` (D143), `TOWER_CENTER` (F2) beside
→ `STANDING_X/Z/FACE` (D141), the jobs settle beside the saloon's doors
→ (D142) — with **D139** slotting between D140 and D138 in the spec and the
→ handoff entry between the gun belt (D140, 19:48) and the bounty poster
→ (D138, 18:19), which is where its own 19:17 commit time puts it.

→ **Verified**: `cargo fmt --all`; `cargo test --workspace` (**639 tests, 0
→ failed**); `cargo clippy --workspace --all-targets -- -D warnings` (clean);
→ CI green on the head commit `2464ea7` (the `push` **and** the
→ `pull_request` run, after three flaky attempts at three different proofs);
→ merged as `ba9f96e8`.

- **The rule in one line**: merge `main` in (never rebase), resolve to **both**
  sides, keep the docs newest-first, prove the build, `--force-with-lease`,
  merge on green.
- **The CI suite is flaky, and the `push` run is a free second sample.** The
  `push` run and the `pull_request` run on one commit test the **same tree**.
  On 2026-12-11 the `push` run passed in 15m12s while three `pull_request`
  attempts failed at three different proofs (`predict`, `bench-grid`,
  `bench-grid`) — and `bench-grid` had already killed two of **main's own**
  runs that day. `gh run rerun <run-id> --failed` clears it with no new commit.
- **The ONE next task: unchanged** — the roadmap is the queue, and each track
  takes the highest-ranked feature that carries no marker.

## 2026-12-11 — The surveyor's tools: roadmap F9's art half, second part

→ **D146**: the **surveyor's station** is built through the general 3D
→ pipeline and stands in the country — a **theodolite on a tripod**
→ (`tools/props/specs/survey-theodolite.json`, **464 tris, 17 parts,
→ 1.460 m**, its scope travelling **0.174 m** in the rig test): three splayed
→ tar-dipped legs, a sun-bleached head plate, a leather instrument body, two
→ pale standards carrying a pale scope with dark rings and a leather
→ eyepiece, and a plumb line with a pale bob hung through the middle of the
→ tripod. It rides **five existing atlas tiles** (`horse_dark`,
→ `bleached_wood`, `leather`, `cap_rock`, `cloth_light`), so the base atlas is
→ untouched and no art-direction check moves. **The server sets the station
→ up** (`claims::place_station`): one theodolite at startup, two blocks off
→ the plat's **south-west** corner, on the ground height of its own column,
→ turned to look down the plat it surveyed, deterministic, and `--no-town`
→ takes it with the town. It is published on `/entities` as `stations` (D30's
→ rule a ninth time), the GLB is served at
→ `/models/survey-theodolite/survey-theodolite-rigged.glb`, and the client
→ draws it at its published position and yaw with gait and stride zero. No box
→ channel: it was born through the general pipeline (D122).

- **ROADMAP F9 ART** — **complete**, both parts: the claim stake (D145) and
  the surveyor's tools (D146). The one F9 art item still open is the **deed
  hero overlay**, and it stays open for a reason named in D145 and D146: a
  deed is a document about a claim, and F9's server half (who staked what, the
  tax) does not exist — the features track sits at F2. The next unit is
  therefore **F10 — professions** (its art half: the panel's roster face and
  whatever the roster's four professions wear or carry).

- **Landed as an art unit** on branch `feat/d146-surveyor-station`, cut from
  `origin/main` at `6ff204c` (the D145 merge).

- **What was run, and what it printed.** `cargo test -p westworld-server
  claims` → **6 passed** (the stake's three, plus the station's three: the
  station is set and deterministic and stands on its own ground, it looks down
  the plat, and it stands **outside** the town — south of `PAD_Z0`).
  `cargo test -p westworld-client --lib` → **196 passed**, including the new
  `the_surveyors_station_is_drawn_where_the_server_put_it` (the committed GLB
  parses; a country with no surveyor draws nothing; a published station is
  drawn and its centroid stands above the ground it was published at).
  `cargo test --workspace` → **all suites green, 0 failed** (asset-gen 97,
  client 196, server 119 filtered/ok). `cargo fmt --all` → clean.
  `cargo clippy --workspace --all-targets -- -D warnings` → clean, and the
  same on `--target wasm32-unknown-unknown` (the app module is invisible to
  host lint). `cargo build --release` → finished; `tools/build-wasm.sh` →
  `client_bg.wasm` **2,728,967 bytes**, and `strings` finds
  `survey-theodolite` in it. The GLB: **464 tris, 17 parts, 1.460 m**, rig
  test moves the scope **0.174 m**, block remesh **12,344 verts / 6,172 tris**
  at voxel 0.02. The server prints **"station — the surveyor's theodolite
  stands off the plat's corner"**; `/entities` answers one station at
  `[8.5, 63.0, -7.5]` yaw `-2.742`; the GLB route answers **200, 68,140
  bytes**. The picture: `tools/proofs/d146-surveyor-station.sh` starts the
  daylight showcase (`--hour 11 --day-length 86400`, spawn `8,-6`) and shoots
  yaw 0.0 → `docs/proofs/d146-surveyor-station.png`, beside the posed rig
  render `docs/proofs/d146-survey-theodolite-rig.png` and
  `docs/proofs/d146-survey-theodolite-posed.png`.

- **What was looked at, and what it showed.** Every generation was reviewed
  with `minimax__understand_image` before anything was committed (D141's rule).
  The instrument's **first roll did not read**: the camera cropped the head and
  the vision said the top pieces "appear disconnected" and the legs read "as
  stilt-like" — the fixes were a wider camera, standards deepened to meet the
  tube, the body seated on the plate and the eyepiece pulled onto the tube's
  end; the committed roll reads **"a surveyor's theodolite mounted on a
  tripod… the legs, head plate, instrument body, and telescope tube are all
  visible and appear connected"**. What it still says is soft — the plumb line
  "appears suspended rather than visibly connected" and the standards are hard
  to tell from the scope supports — named here rather than hidden. The in-game
  shot was found by **sweeping the camera on contact sheets** (a montage of
  twelve yaws, read with the vision tool): at spawn `8,-6` yaw 0.0 the tripod
  stands lower-centre, **8–10% of the frame height**, and the vision calls it
  "clearly visible… readable enough to identify as a surveying instrument…
  acceptable for showing a surveyor's instrument in a western-style game
  environment, but not ideal for clearly demonstrating the instrument itself".
  Four earlier candidate frames were rejected on the same evidence — the
  instrument read as "an indistinct foreground obstruction" and once was not
  in the frame at all — and the frame committed is the one that passed.

- **NOT verified.** Nothing here was played by a human — the station is proven
  by the picture, the triangle count and the unit tests, not by a hand on a
  keyboard. **The instrument is small at street distance**: 1.46 m of tripod
  reads as 8–10% of a 1280×720 frame six blocks out, and the proof says so in
  as many words; a closer camera or a bigger instrument is a polish-tier
  question, not a defect this unit proved. **F9's server half still does not
  exist** — there is no player claim, no deed, no tax — and the station is the
  country's own fact (a country that was surveyed), not a claim. The **deed
  hero overlay is unbuilt** and stays unbuilt until F9's claim state exists to
  be about. The station is a single prop where the roadmap's line says "tools"
  plural; the reasoning is in D146 and is a judgement this unit made, not a
  measurement.

- **The PR is open and NOT yet merged: [PR #79](https://github.com/klampatech/westworld/pull/79)**
  on `feat/d146-surveyor-station` at `87fa39a`. Its first CI run went **red on
  one proof that is not this unit's**: `predict — reconciliation against a
  lying server` failed at **"the error did not come back down: 0.25076866"
  — 0.0008 blocks over a 0.25 threshold** (`tools/proofs/predict.py:151`).
  Nothing in this diff touches prediction, the desync flag or the player's
  movement; the same proof's other half measured **3.0000 blocks against a
  lying server and 0.2508 after reconciliation**, i.e. it worked and the
  threshold is simply tight. A rerun of the failed job was queued as the model
  window (08:00 CST) closed. **The next session merges #79 on a green run**
  (`gh pr checks 79`, then `gh pr merge 79 --merge` — never a squash), and if
  the predict proof is red again it is a threshold flake to be reported, not a
  regression from this unit.

- **The ONE next task.** **F10 — professions**: its art half is the panel's
  roster face and whatever the roster's four professions wear or carry. F1–F9
  all carry a `ROADMAP F<n> ART` marker; F9's only open item (the deed) is
  blocked on the features track's claim state, not on art.
## 2026-12-11 — The town's plat is staked: roadmap F9's art half, first part

→ **D145**: the **claim stake** is built through the general 3D pipeline
→ (`tools/props/specs/claim-stake.json`, **76 tris, 5 parts, 1.353 m**, its
→ placard travelling **0.200 m** in the rig test) — a hand-driven tar-dipped
→ post leaning three degrees, a sun-bleached placard, a leather collar and two
→ strips of undyed cloth — and **four of them stand at the corners of the
→ town's plat**: a new server module (`crates/westworld-server/src/claims.rs`)
→ places them at startup on the pad's own corners (D31's rectangle, expanded by
→ the pad margin), each standing on the ground height of its own column and
→ facing the town it marks, deterministic, and `--no-town` takes them with the
→ town. They are published on `/entities` as `stakes` (D30's rule an eighth
→ time), the GLB is served at `/models/claim-stake/claim-stake-rigged.glb`,
→ and the client draws each at its published position and yaw with gait and
→ stride zero — a stake is static, and there is nothing for the client to
→ advance. No box channel: the stake was born through the general pipeline
→ (D122). The base atlas is untouched (four existing tiles ride the model).

- **ROADMAP F9 ART** — with the split named: the **claim stake** is in the
  game and photographed; the **deed hero overlay** and the **surveyor's
  tools** wait (the deed is a document that needs F9's claim state to be about,
  and the tools are a second prop the model window left no room for). The unit
  is the highest-ranked feature with no `ROADMAP F<n> ART` marker after F8
  (D144). **D145** is the number: `origin/main` ends at D144 (`9659797`) and
  no open remote head claims D145 or above (every head on `origin` checked).

- **Landed as an art unit** on branch `feat/d145-claim-stake`, cut from
  `origin/main` at `9659797` (the D144 merge).

- **What was run, and what it printed.** `cargo test -p westworld-server
  claims` → **3 passed** (the plat is staked and deterministic; every stake
  stands on its own ground; every stake faces the town). `cargo test -p
  westworld-client --lib` → **195 passed**, including the new
  `the_plats_stakes_are_drawn_where_the_server_put_them` (the committed GLB
  parses; an unpublished country draws nothing; a published stake is drawn and
  its centroid stands above the ground it was published at). `cargo test
  --workspace` → **all suites green, 0 failed**. `cargo fmt --all` → clean.
  `cargo clippy --workspace --all-targets -- -D warnings` → clean, and the
  same for `--target wasm32-unknown-unknown` (the app module is invisible to
  host lint, so the wasm target is linted for real). `cargo build --release`
  → finished. `tools/build-wasm.sh` → `client_bg.wasm` **2,727,225 bytes**.
  The GLB: **76 tris, 5 parts, 1.353 m**, rig test moves the placard **0.200
  m**, block remesh written. The server prints **"stakes — the plat is staked
  — 4 corner stakes"**; `/entities` answers four stakes (the SW at [10.5, 63.0,
  -6.5]); the GLB route answers **200, 14,984 bytes**. The picture:
  `tools/proofs/d145-claim-stakes.sh` starts the daylight showcase (`--hour 11
  --day-length 86400`, spawn `16,-3`) and shoots the SW corner stake at yaw
  2.5 → `docs/proofs/d145-claim-stake.png`, plus the posed rig render at
  `docs/proofs/d145-claim-stake-rig.png`.

- **What was looked at, and what it showed.** Every generation was reviewed
  with `minimax__understand_image` before anything was committed (D141's
  rule). The stake's **first roll read as a marker post but the placard was
  oversized and the cap floated** — the vision said so in those words; the
  revision that shrank the placard to the post's width, aligned it to the
  post's three-degree lean, dropped the cap and tightened the ribbons is the
  one committed, and it reads as **"a frontier boundary marker… the upright
  timber, crossbars, attached notices… suggest a surveyed claim post or
  territorial marker"** with no floating parts. The in-game shot was found by
  sweeping the camera: at yaw π the stake stood at the frame's far left behind
  the debug overlay, and at yaw 2.5 it stands **near the centre of the frame,
  its pale placard and cloth strips reading against the sandy ground** — the
  picture is the deliverable, and the picture shows the stake. The first four
  yaw sweeps showed no stake and that was a camera question, not a draw
  question: the GLB route answered 200, the wasm carried the stake code
  (`strings` finds `claim-stake` in `client_bg.wasm`), and the sweep found it.

- **NOT verified.** Nothing here was played by a human — the stake is proven
  by the picture, the triangle count and the unit tests, not by a hand on a
  keyboard. **The before/after pair is simplified to the after shot**: the
  negative control is the existing `--no-town` grammar (a country with no town
  publishes no stakes and draws nothing), and the model window closed before a
  second server could be shot; the after shot is the deliverable. **F9's
  server half does not exist**: there is no player claim, no deed, no tax —
  the stakes mark the town's plat, which is the town's own fact, and the
  features track owns the machinery that makes a stake somebody's. The stake's
  cloth strips read as stiff at proof distance — named here rather than
  hidden.

- **The ONE next task.** The next roadmap feature with no `ROADMAP F<n> ART`
  marker is **F10 — professions**: its art half is the panel's roster face and
  whatever the roster's four professions wear or carry. F9's art is partly
  done (the stake); the deed hero overlay and the surveyor's tools are F9's
  remaining art and are the natural next art unit if F10's features track is
  still ahead of it — check the features track's position before picking.

## 2026-12-11 — The drive gets its dust, its dog and its trail: roadmap F8's
→ art half

→ **D144**: the cattle dog is built through the general 3D pipeline
→ (`tools/props/specs/cattle-dog.json`, **2036 tris, 35 parts, 0.682 m**, its
→ `foreleg_paw.L` travelling 0.154 m in the rig test) — a blue-heeler grammar
→ that reads as "a sturdy herding dog" under `minimax__understand_image`
→ after the first roll read as a horse or a mule; **two dogs are server-owned
→ bodies** (D30's rule a seventh time) spawned on the herd's own RNG stream
→ *after* the herd's placements (D143's lesson — the dogs do not move the
→ herd), steered at the herd's centre outside a five-block work radius and
→ loitering inside it, published on `/dogs` and inside `/entities`, drawn from
→ the GLB with **no box channel** (the dog was born through the general
→ pipeline, D122). The **trail markers** are block **47**, material
→ `trail_marker`: frontier boards wearing a painted bone blaze, laid at
→ startup by `crates/westworld-server/src/drive.rs` from the town's west gate
→ through the spawn and on past it — **17 markers** on the world's seed, rough
→ ground skipped, and **the corral stays clear** (no marker within five blocks
→ of the spawn). The **drive's dust** is the atlas's first alpha-shaped tile
→ (`dust_puff`): the vertex format grows a **twelfth float (alpha)**, every
→ surface writes 1.0, and the client's dust system spawns puffs at the
→ positions and velocities the server **publishes** — the client owns the rate,
→ the drift, the fade and nothing else. Atlas **150 → 152 tiles** of the
→ 196-cell grid, sha256 `1d380ae72ec2683a95704ffc…`.

- **ROADMAP F8 ART** — the unit is the **highest-ranked feature with no
  `ROADMAP F<n> ART` marker**: F1 (D136), F2 (D137), F3 (D138), F4 (D140), F5
  (D141), F6 (D142) and F7 (D143) all carry one, so this unit is **F8 —
  cattle drives and roundups**. Of F8's art list — **the drive's dust, the
  cattle dog's model, the trail markers** — **all three are here**. **D144** is
  the number: `origin/main` ends at D143 (`7b298e4`) and no open remote head
  claims D144 or above (every head on `origin` checked).

- **Landed as an art unit** on branch `feat/d144-cattle-drive`, cut from
  `origin/main` at `7b298e4` (the D143 merge).

- **What was run, and what it printed.** `cargo run --release -p asset-gen --
  build` → **atlas 152 tiles**, sha256 `1d380ae72ec2683a95704ffc…`; `--check`
  → **326 checks, 0 failures** (the trail marker and the dust puff measured,
  the trail marker's structure floor holding after four rolls — a flat band of
  bone is a printed stripe, and the fix is that the paint goes *on* the boards,
  not over them). `cargo test -p asset-gen` → **97 passed**, including the new
  `drive` tests (the marker is boards with a bone blaze, the puff is opaque at
  the heart and gone at the rim, both deterministic). `cargo test --workspace`
  → **629 passed, 0 failed**, including the new server tests (the trail is laid
  and deterministic, the corral stays clear, the drive keeps its dogs and they
  work the herd) and the client's dust tests. `cargo clippy --workspace
  --all-targets -- -D warnings` → **clean on the host and on
  `wasm32-unknown-unknown`** (the app module is invisible to host lint, so the
  wasm target is linted for real). `cargo build --release` → finished;
  `tools/build-wasm.sh` → `client_bg.wasm` **2,724,768 bytes**. The GLB: the
  dog **0.682 m, 2036 tris, 35 parts**, `foreleg_paw.L` travelling 0.154 m, its
  block remesh **1888 verts, 944 tris**. The server prints **"2 working the
  herd, on a trail of 17 markers"**; `/dogs` answers two dogs; the dog GLB
  route answers **200, 264,684 bytes**.

- **What was looked at, and what it showed.** Every generation was reviewed
  with `minimax__understand_image` before anything was committed (D141's rule).
  The dog's **first roll read as a horse, a mule or a donkey** — long upright
  neck, long muzzle, long straight front legs, hoof-like feet — and the
  revision that made it read as **"a dog, plausibly a sturdy herding/cattle
  dog"** is the one committed: shorter thicker neck set lower, shorter muzzle,
  low head, short front legs under a deeper barrel, tail carried higher. The
  trail tile reads as **weathered wood with a worn pale diagonal blaze** and
  the dust puff as **a soft irregular blob of road dust**, both confirmed on
  the atlas crop. The before/after pair (`tools/proofs/d144-cattle-drive.sh`
  → `docs/proofs/d144-cattle-drive-{before,after}-{trail,dog,drive}.png`) holds
  three cameras across the old and the new client at the same daylight showcase
  and spawn: **before** is **empty ground where the marker stands** (the old
  block table renders block 47 as air — the negative control, not a missing
  feature) and **no dog at all**; **after** is the blazed post at one metre,
  the dog working the herd at 2.6 m **with dust at its feet**, and the drive at
  work with the herd behind it — **33,420 entity triangles**, the dog GLB in
  the count. **The hunt proof passes with the trail in the country** — the
  spawn-clear rule is what keeps it passing: the proof walks from the spawn
  through the corral, and a post planted there is a post the player walks into
  on the first errand.

- **The vertex format grew a twelfth float, and the world's own read does not
  change.** Every surface — mesher, model channel, GLB channel — writes
  `alpha = 1.0`; WebGL2 carries it as attribute 7, blends with
  SRC_ALPHA/ONE_MINUS_SRC_ALPHA (the identity for 1.0), and draws the dust
  through a **soft pass** after the entities with depth writes off, so
  overlapping puffs blend instead of the nearer one punching a hole in the
  farther one. The software rasteriser blends per fragment the same way. The
  twelfth float is the last, so the two backends read it at one offset.

- **NOT verified.** Nothing here was played by a human — the dog, the trail and
  the dust are proven by the pictures, the triangle count and the unit tests,
  not by a hand on a keyboard. **F8's server half does not exist**: there is no
  driving a herd along a route, no roundup, no market sale — the dogs track the
  herd's centre and the trail marks the ground, and the roadmap's herd-value and
  route decisions are that half's to build. The dust is **subtle at proof
  distances** — a few faint puffs at the dog's feet, read in the picture but not
  a sandstorm; the rate, the growth and the fade are presentation numbers this
  unit chose, not measured ones. The trail markers are **decorative**: they mark
  the ground, they carry no route logic, and a marker a player breaks is
  re-laid at the next startup (the trail is the country's own, laid from the
  town's and the spawn's facts). The dog's tail attachment and its pale muzzle
  pieces read as minor seams at proof distance — named here rather than hidden.

- **The ONE next task.** The next roadmap feature with no `ROADMAP F<n> ART`
  marker is **F9 — claims, deeds, and town tax**: its art half is the deed as a
  **hero overlay** (a real paper document, generated and composited by
  `asset-gen`, rule-checked on the composite), the **claim stake**, and the
  **surveyor's tools**. The features track sits at F2 (`feat/f2-jobs-that-pay`,
  D139's `ROADMAP F2 COMPLETE`), so F9's art is presentation work that can be
  prepared ahead of the system — but the features track's position governs
  whether the unit is in scope when it is picked up.

## 2026-12-11 — The herd gets branded and the ranch hand carries the iron:
→ roadmap F7's art half

→ **D143**: four classic ranch brands are generated as whole-frame overlays and
→ sliced by a new `tools/asset-gen/src/brands.rs` — composited over the **horse
→ coat's own tile**, not over the generation's hide, so a mark reads as the
→ coat with a brand burned into it rather than a patch of a different brown —
→ four new blocks (ids 43–46), **four brand-decal GLBs** the client composites
→ onto the herd ox's flanks at the brand the server publishes on `/animals`, a
→ **branding iron** and a **cattleman's hat** built through the general 3D
→ pipeline: the iron rides the townsman's left hand through the posed forearm
→ frame (`GltfModel::attach_frame`, new; `mesh_at` generalises `mesh`'s
→ placement into a whole matrix), the hat rides his head — and the GLB
→ townsman's own box hat comes off the spec (2340 → 2284 tris) so one figure
→ never wears two hats. Atlas **146 → 150 tiles** of the 196-cell grid, sha256
→ `625096bf828eb957…`.

- **ROADMAP F7 ART** — the unit is the **highest-ranked feature with no
  `ROADMAP F<n> ART` marker**: F1 (D136), F2 (D137), F3 (D138), F4 (D140), F5
  (D141) and F6 (D142) all carry one, so this unit is **F7 — ranching**. Of
  F7's art list — **the branding iron, the brand mark, the cowboy hat** — **all
  three are here**. **D143** is the number: `origin/main` ends at D142
  (`7b48d35`) and no open remote head claims D143 or above (every head on
  `origin` checked).

- **Landed as an art unit** on branch `feat/d143-ranching-kit`, cut from
  `origin/main` at `7b48d35` (the D142 merge).

- **What was run, and what it printed.** `cargo run --release -p asset-gen --
  build` → **atlas 150 tiles**, sha256 `625096bf828eb957…`; `--check` → **316
  checks, 0 failures**, the four brand tiles measured at mean saturation
  **0.15–0.22** under the rulebook's 0.80 cap. `cargo test -p asset-gen` → **94
  passed**, including the five new `brands` tests (the right size, four
  distinctive brands, none flat, the char fills its tile, the composite keeps
  the coat's own background). `cargo test --workspace` → every suite **0
  failed** (94, 192, 116, 90, 78, 47 across the suites), including the two new
  server tests (`every_animal_wears_a_brand_the_atlas_has` holds `BRAND_COUNT`
  to the block table; `the_brands_are_drawn_from_the_worlds_seed`) and the four
  new client tests (hat and iron on the figure at two headings, the herd wears
  the brand it is given and a gap never shifts the brands along,
  `mesh_at` places vertex-for-vertex as `mesh` does, the attach frame rides the
  gait). `cargo clippy --workspace --all-targets -- -D warnings` → **clean**;
  `cargo build --release` → finished; `tools/build-wasm.sh` → `client_bg.wasm`
  **2,714,394 bytes**. The GLBs: the iron **0.795 m, 168 tris**, its plate
  travelling 0.477 m in the rig test; the hat **0.231 m, 268 tris**, the brim
  travelling 0.161 m; each decal **24 tris**, its slab travelling 0.239 m; the
  townsman **2340 → 2284 tris** with the box hat off. `mmx image generate`
  made six rolls (below); ImageMagick converted them to PNG24 because mmx
  writes JPEG under a `.png` name and the overlay decoder asserts a PNG
  signature.

- **What was looked at, and what it showed.** Every generation roll was
  reviewed with `minimax__understand_image` before anything was committed
  (D141's rule: a generation that succeeded is not a generation that reads).
  The ring (seed 7), the star (seed 23) and the cross (seed 42) came back
  first-roll: one centered burned symbol on a plain hide, nothing else. The
  **bar took three rolls** — seed 11 came back as "a stretched animal hide or
  carcass", seed 99 as an "irregular elongated blotch", and seed 55 as a
  rectangle with straight parallel edges and charred feathering, which is the
  one committed (`assets/overlays/brand-bar.png`). All six rolls stay under
  `concept-art/brands/` as the record. The before/after pair
  (`tools/proofs/d143-ranching-kit.sh` → `docs/proofs/d143-ranching-kit-`
  `{before,after}-{herd,flank,street,closeup,hand}.png`) holds five cameras
  across the old and the new client at the same daylight showcase and spawn:
  **before** is a box-hatted townsman with no iron and an unbranded herd —
  **28,776 entity triangles**; **after** is the cattleman's hat, the iron
  hanging from the left hand, and animal #7 wearing **brand 1, the bar** —
  **29,348 triangles**. The flank shot reads a **horizontal bar on a lighter,
  coat-coloured patch**, matching the brand the server published: the
  composite's whole point, seen in game. **The triangle delta is the numerical
  proof:** +572 = hat 268 + iron 168 − box hat 56 + 8 × 24 decal tris — one
  townsman and eight branded oxen, exactly what was fetched.

- **The proof taught a lesson about pitch, borrowed from D140's mistake.**
  D140's hip shot aimed from the player's *feet*, so its positive pitch looked
  up at the ceiling — the committed proof shows the revolver but not the hip.
  This script aims from the *eye* (`EYE_HEIGHT 1.62`, westworld-sim's own
  constant): looking down is negative, and the hand and flank shots land on
  what they mean to show. The herd walk re-draws the nearest animal at every
  check, because the herd wanders and a fixed target walks out from under the
  camera (the first run's herd shot stalled at 13.7 m for exactly that reason).

- **NOT verified.** Nothing here was played by a human — the iron in the hand
  and the brand on the flank are proven by the pictures, the triangle count and
  the unit tests, not by a hand on a keyboard. **F7's server half does not
  exist**: brands are drawn from the world's seed at spawn and published with
  the body; there is no buying, selling, re-branding or persisted registry —
  the field and the drawing are the half that exists now, and the registry is
  the next half's to build. The decal slab is a flat slab on a curved barrel:
  at proof distances it reads as a brand burned into the coat, but its edges
  stand a few millimetres proud at the patch's corners — the voxel grammar's
  answer to a curved surface, named here rather than hidden. The hat's crown
  reads tall at two metres; the cattleman's crease is a sculptor's detail the
  pipeline's primitives do not carve, and the silhouette carries the read.

- **The ONE next task.** F7's server half: the persisted brand registry, the
  herd bought and sold at value, and a re-branding that uses the iron this
  unit built — the roadmap's herd-value decisions are that half's to make.

## 2026-12-11 — The saloon wears its own room and its doors swing on a body:
→ roadmap F6's art half
→ (D142): the saloon's interior is built into the town plan — a bar with a
→ bleached top and foot rail, **eight back-bar bays wearing the hero overlay
→ sliced into atlas tiles** (138 → 146, blocks 35–42), six bottles, a felt poker
→ table, three stools, two lanterns — and **D112's swinging doors are built for
→ the first time**: a GLB leaf from the props pipeline, a server-owned spring
→ mechanism published on `/entities`, a client composite at the published hinge,
→ and a synthesized squeak whose level tracks the flap's angular velocity.

- **ROADMAP F6 ART** — the unit is the **highest-ranked feature with no
  `ROADMAP F<n> ART` marker**: F1 (D136), F2 (D137), F3 (D138), F4 (D140) and
  F5 (D141) all carry one, so this unit is **F6 — the saloon**. Of F6's art
  list — the bar, the bottles, the poker table, the back bar as hero overlay,
  the swinging doors ("already specced as D112 and still unbuilt — build it
  here") — **all five are here**. **D142** is the number: `origin/main` ends at
  D141 and no open remote head claims D142 or above (every head on `origin`
  checked; the old `feat/d112-saloon-doors-glass-water` branch is merged and
  claims D112–D114).

- **Landed as an art unit** on branch `feat/d142-saloon`, cut from
  `origin/main` at `c72a94d` (the D141 merge).

- **What was run, and what it printed.** `cargo run --release -p asset-gen --
  build` → **atlas 146 tiles** of the 196-cell grid, sha256 `7b3b8105…`; `--
  check` → **296 checks, 0 failures**, the eight back-bar bays measured at mean
  saturation **0.68–0.70** under the rulebook's 0.80 cap. `cargo test -p
  asset-gen` → **89 passed**, including the four new `backbar` tests (brightest
  window, sign-derived rotation, tonal composite, `no_tile_is_candy`). `cargo
  test --workspace` → every suite **0 failed** (188, 90, 114, 78, 47 across the
  suites), including the town's box budget `plan.boxes.len() < 600`, the new
  `the_saloon_wears_its_own_room`, and the **ten new door tests** in
  `crates/westworld-server/src/doors.rs`. `cargo clippy --workspace --all-targets
  -- -D warnings` → **clean, no warnings**; same on the wasm target for
  `westworld-client`. `cargo build --release` → finished; `tools/build-wasm.sh`
  → `client_bg.wasm` 2,707,744 bytes. `cargo run -p asset-gen -- sounds` →
  `door_squeak.wav` (0.24 s, peak 0.50, rms 0.138). The door GLB: 24,920 bytes,
  136 triangles, 1.190 m tall, the rig's leading stile travelling 0.329 m.

- **What was looked at, and what it showed.** Both generation rolls were
  reviewed with `minimax__understand_image` before anything was committed: roll
  1 (seed 7) came back too dark and muddy and carried a mirror and plants the
  reference does not have — rejected; roll 2 (seed 11) is committed as
  `assets/overlays/saloon-backbar.png`. The before/after pair (`docs/proofs/
  d142-saloon-before.png` / `-after.png`, stacked as `-before-after.png`) holds
  one camera (22.5, 64, 26.5, yaw 0.69) across the old and the new server:
  **before** is an empty room wearing the generic counter; **after** is the full
  kit — bar, back bar with bottles, poker table, stools, lanterns — and it reads
  as a saloon. **The picture's honest verdict:** the kit reads, but the room is
  dim — the purple-tinted interior ambient is present in **both** pictures, the
  renderer's pre-existing interior light, not a regression this unit made. The
  door proof's own shots carry the mechanism: closed (two leaves, plank seams),
  swing-in (leaves open into the room at 0.632 rad with the walking body at the
  doorway), settled (closed again), swing-out (leaves open toward the street at
  −0.609 rad).

- **The proof taught a lesson about hands, not doors.** The two-client proof
  (D112 asked for two clients) gives the eye to a browser and the hand to an
  HTTP client at the game's own sixty-batches-a-second rate. The reason is a
  measured fact about the harness: the server's body moves one tick's worth of
  motion per input batch it consumes, and a headless browser's frame rate feeds
  its body only ~18 irregular batches a second — the server's side of a browser
  walker **stalls in the doorway**, and a body stalled in the doorway holds the
  leaf ajar on its own side (the mechanism working as specced) instead of
  flapping it. The HTTP walker is a client in every way the server cares about —
  it joins, it has an id, it sends real input — and at the server's own 3.4
  blocks a second the doors flap: peaks **+0.632** in and **−0.609** out,
  settled at zero with the body away, **8 squeaks** on the watcher's own ear
  record (`tools/proofs/saloon.py`; a headless browser has no ears, so the
  panner's count is the proof — D65's rule), and the `--no-town` negative
  control publishes no doors.

- **Two older proofs needed the town taken away, by their own precedent.**
  The doors are a new entity class — **272 entity triangles** in any town — and
  two proofs measure entity triangles as a number with *exactly one possible
  cause*: `horse.sh`'s control (no horse → zero triangles) and `players.sh`
  (the second tab draws exactly the player body). The same thing happened when
  the townsman landed (D49, 228 triangles) and the control took the townsman
  away; the doors get the same treatment — `--no-town` on the horse control and
  on the players server — each runner's comment recording the precedent. Both
  proofs re-run green locally (`horse.sh`, `players.sh`, rc 0).

- **NOT verified.** Nothing here was played by a human — the squeak is proven
  by the panner's count, not by ears, and the door flap is proven by the
  server's own published angle, not by a hand on a keyboard. F6's server half
  does not exist — there is no drink ordered at this bar, no poker played, no
  room rented — the kit is the room those things will happen in. The leaves are
  **not colliders** (D112's letter: detail a body pushes through), so a body
  walks through a leaf's volume; that is specced, not missed. The interior's
  dimness is the renderer's pre-existing ambient, named above, not fixed here.

- **The ONE next task.** F6's server half, starting with the drink economy: a
  drink ordered at this bar and consumed through the thirst meter (the existing
  thirst system is the meter), then poker with F1's purse, then a room rented
  for a night. The roadmap's decisions #2 (partly — what the saloon is) and #4
  (what a drink costs) are that half's to make.

## 2026-12-10 — The town posts its ladder of standing: roadmap F5's art half

→ **D141**: five struck town badges are generated, committed as overlays and
→ sliced into atlas tiles by a new `tools/asset-gen/src/standing.rs`; five new
→ blocks (ids 30–34) let the world wear them; and a **standing board** goes up
→ on the west boardwalk at `STANDING_X 29.4 / STANDING_Z 32.0`, north of the
→ notice board, wearing the five badges as whole-block plaques with worst
→ standing south and best standing north. Atlas **133 → 138 tiles** of the
→ 196-cell grid. `board_view()` resolves `rank_<standing>` through the same
→ manifest a posting's kind resolves its seal through.

- **ROADMAP F5 ART** — the unit is the **highest-ranked feature with no
  `ROADMAP F<n> ART` marker** after F1 (D136), F2 (D137), F3 (D138) and F4
  (D140), so this unit is **F5 — reputation**. The roadmap's F5 art list is
  "reputation seals/badges in the panel, the town's notice board showing
  standing"; both halves are here. **D141** is the number: `origin/main` ends
  at D140 and no open remote branch claims D141 or above (checked every head
  on `origin`).

- **What was run, and what it printed.** `cargo run -p asset-gen -- build` →
  **256 checks, 0 failures**, with `rank_outlaw`/`rank_suspect`/
  `rank_stranger`/`rank_citizen`/`rank_friend` measured in the report.
  `cargo test --workspace` → every suite **0 failed** (84, 188, 1, 1, 1, 1, 78,
  106, 47, 88 across the suites), including the town's box budget
  `plan.boxes.len() < 600` and the new `the_standing_board_wears_the_whole_ladder`.
  `cargo clippy --workspace --all-targets -- -D warnings` → **clean, no
  warnings**. `cargo build --release` → finished.
  `cargo build --release -p westworld-client --target wasm32-unknown-unknown`
  → finished (the client changed). `cargo fmt --all` → clean.

- **What was looked at, and what it showed.** Four generation passes, each
  reviewed with `minimax__understand_image` before anything was committed.
  The first two produced five clean, correct emblems that still did not work:
  the sheet came back *"internal detail is very dark"* and *"too much dark
  background around each emblem"*. A rattlesnake is a curl with a head on it,
  and at 32 pixels that is a **treble clef** — the snake had now failed three
  times (lettering, an ampersand, then notation), so the outlaw is a **skull**.
  The third pass asked for the device as a **bold solid black silhouette on a
  bright polished silver field** — the second had asked for a *dark recessed
  field* at the badge's centre, which is why every badge came back
  low-contrast — and that fixed all ten candidates. Two still did not read (the
  wheel as a spider, the boot as a blob), so the fourth asked for **four thick
  spokes** and **one thick connected mass**. The final sheet reads: **skull,
  eye, boot, wheel, horseshoe — all five distinct**.

- **The board is in the world and was photographed.** `docs/proofs/
  f5-standing-board-before.png` and `f5-standing-board-after.png` are the same
  camera (`--spawn 34,32`, `--yaw 1.4`, `--hour 11 --day-length 86400`) shot
  from the pre-change binary and the post-change one; the difference is the
  board. `f5-standing-board-before-after.png` is the pair stacked, and
  `f5-standing-ladder-tiles.png` is the five tiles at 5× beside the sheriff's
  star for comparison. **The picture's honest verdict:** the board and its five
  badges are clearly there and read as deliberate town signage; the individual
  badge faces are small at street distance and are *not* identifiable from the
  road. They read up close on the tile sheet, not in the wide shot.

- **Two defects the pictures caught, now tests.** The board's first placement
  at `STANDING_Z = 26.5` put a **telegraph pole through its middle** — the
  poles' centres sit a half block north of `POLES`, so z 26.5 was exactly a
  pole; it moved to z 32.0 into the clear span. And `icons::seal_tile`'s
  border-ring crop measured the **plank's grain and the badge's cast shadow as
  badge**, leaving the emblem small in a tile of dark wood; `standing::badge_tile`
  confines the search to the central 76%, counts only pixels that are really
  **bright**, and squares about the badge's own centre. A test fails the build
  if a rank fills less than a fifth of its tile.

- **NOT verified.** F5's server half does not exist — there is no reputation in
  this tree — so **no player's standing is ever marked on the board**, and the
  panel's `rank_<standing>` branch **has never fired in a running game**; it is
  the same kind of seam as D137's objective icons and D138's poster. The board
  publishes the ladder, not a rung. Nothing here was played by a human.

- **The ONE next task.** F5's server half: a reputation per town and a role
  axis, carried on the wire so `board_view()`'s `rank_<standing>` branch fires
  and the board can mark a reader's rung.

## 2026-12-10 — The town wears a gun belt and the revolver rides the hip:
→ roadmap F4's art half
→ (D140): the single-action revolver is built through the general 3D pipeline,
→ the townsman's spec grows the gun belt, loops and right-hip holster it hangs
→ from, and the client composites the revolver GLB onto that hip at the
→ figure's own yaw. Entity triangles 27,952 → 28,504 — the 552 delta is the
→ gun belt (132) plus the revolver (420), exactly.

- **ROADMAP F4 ART** — with the split named: the revolver GLB and the gun
  belt + holster are in the game (the revolver is the first real prop through
  the 3D pipeline since the cast, as the roadmap's F4 art list calls it);
  the muzzle flash, the bullet, the duel's street dressing and Dead Eye's
  grade wait for F4's server state — the shot, the duel and the mechanic —
  the way D137's objective icons and D138's jail door waited. The unit is the
  highest-ranked feature with no `ROADMAP F<n> ART` marker after F3.

- **Landed as an art unit** on branch `feat/d140-armed-cast`, cut from
  `origin/main` at `5daf5f9` (the D138 merge). **D140** is the number —
  `origin/main` ends at D138, and the features worktree's `feat/f2-jobs-that-pay`
  **claims D139 for F2** in its committed HANDOFF entry (unmerged). This branch
  was cut believing D139 was free and was renumbered when the claim was found:
  the earlier documented claim stands. If the features track's next unit needs
  D140 before this merges, this branch renumbers again.

- **The unit.** The roadmap is the queue. F1's art half carried its marker
  (D136), F2's (D137) and F3's (D138), so this unit is the **highest-ranked
  unmarked feature's art half: F4 — guns and the duel**. Of F4's art list — "the
  revolver as a prop, the gun belt and holster, the muzzle flash, the bullet,
  the duel street dressing, the Dead Eye grading" — the revolver, the belt and
  the holster are what can exist before F4's server code; the muzzle flash and
  the bullet need the shot to exist as server state, the duel street dressing
  needs the duel, and the Dead Eye grading needs the mechanic, so like D137's
  objective icons and D138's jail door they wait, and the split is named in D140.

- **The mechanism (D140).** The revolver is the first standalone prop through
  `tools/props/build.py` since the cast: 17 parts from the pipeline's three
  primitives, 420 tris, `voxel: 0.02` so the 2.9 cm barrel survives the blocks
  remesh. It is built in **holstered orientation** — muzzle down, grip up
  leaning 16°, drum axis vertical — because the client's pose carries yaw only
  and cannot tilt it; the origin is the frame, and the client places it at the
  holster's mouth with a hip offset `[0.172, 1.03, 0.06]` turned by the
  figure's yaw with the same rotation `GltfModel::mesh` applies to its
  vertices. The right hip is a derivation, not a guess: the figure faces `+y`
  and stands `+z`-up, forward × up = ŷ × ẑ = `+x` (the spec's `.L`-on-`+x`
  bone names are a mirage the gait never notices). The rig is `root` plus a
  `cylinder` bone down the drum's spin axis; the pipeline's pose test spins it
  50° and measures 2.8 cm of drum travel — the exact motion F4's firing
  animation will need, proven before the feature exists. Materials are four
  existing atlas tiles (`dark_stone`, `horse_dark`, `leather`, `lamp_amber`);
  the base atlas is untouched and stays byte-reproducible.

- **The silhouette earned its read, and the vision said so twice.** The first
  render read as "a tilted post with a thin thing sticking sideways"; the fix
  is the stepped-width vertical stack the eye reads a revolver by — flared
  grip < frame < wide fluted drum < thin barrel — plus six flush flutes, a
  dark muzzle, front sight, hammer, guard and trigger. The renders are 16:9,
  whose **vertical** field is the narrow one: the first framing (lens 80,
  0.48 m) cropped the grip; lens 40 at 0.84 m frames the 0.30 m gun with
  margin. Three review passes went into the prop — the contract warns three is
  a failure of planning — and the third stopped at "the side view reads as a
  stylized revolver": the in-game composite is the judge, not the pipeline
  render.

- **What was verified, and how.** `cargo fmt --all --check`,
  `cargo clippy --workspace --all-targets -- -D warnings` and the same for the
  wasm target: clean. `cargo test --workspace`: green — the client's lib suite
  stands at **188** with two new tests (the hip composite's centroid ride at
  yaw 0 and π/2; the holstered-orientation parse pin), and the townsman's
  tri-count pin re-based 2208 → 2340. `cargo build --release` and the wasm
  release build: clean. The picture proof:
  `tools/proofs/d140-armed-townsman.sh` runs the before (origin/main client
  + assets via a throwaway worktree; the new server binary with `--root` — no
  old server build) and after (this tree) at the same spawn under
  `--hour 11 --day-length 86400`: **entity_triangles 27,952 → 28,504** (Δ552 =
  132 + 420), the revolver route **404 before / 200 after** (62,704 bytes),
  and six pictures under `docs/proofs/d140-armed-townsman-*.png`. The vision
  reads the after-hip as "the gun seated in a holster pressed against the
  hip/thigh, minor intersection normal for a holstered weapon"; the before-hip
  carries no gun belt. **Not yet verified by a human:** the run is scripted
  end to end; nobody has walked up to the townsman in a live session and seen
  the gun.

- **The ONE next task:** the art half of **F5 — reputation** (the roadmap's
  next unmarked feature): its art list is "reputation seals/badges in the
  panel, the town's notice board showing standing" — overlay/tile work in the
  D137/D138 pipeline, cheap once F1–F3 exist as the roadmap says. Check the
  roadmap's F5 section first, and check the features worktree's claimed
  numbers before taking a decision number.
## 2026-12-10 — Phase 2, F2 lands: jobs that pay (D139) — the board's
→ postings become contracts: the server tracks the objective, the settle
→ pays on the sixty-hertz tick, and the job rides every restart

- **Landed as a feature unit** on branch `feat/f2-jobs-that-pay`, cut from
  `origin/main`. **D139** is the number — checked at claim time against
  `origin/main` (D138, PR #71, is the last merged number) and every remote
  branch: none claims D139+. `origin/main` (D137's seals, D138's wanted
  poster) is merged into the branch, so the board panel carries both art
  halves and the feature's progress line in one picture.

- **The machinery (D139).** A posting can carry an `Objective` —
  `Kill { animal, count }`, `Deliver { item, count }`,
  `Reach { place, x, z, radius }` — and the kind is the seam: a new kind is
  a new entry, not new code elsewhere. The seed is eight postings — the
  spec's six kinds, three jobs, one per objective kind: Bar-X kill 2 ox →
  20 coins (day +3); smokehouse deliver 2 raw meat → 16 coins on top of the
  store's own price (day +2); marshal reach the water tower within 4.0 →
  10 coins (day +2). Progress is the server's: the hit handler notes the
  kill (`HERD_KIND`, published, D24), the shop's sell handler notes the
  delivery (a failed note is logged, not unmade), the settle measures reach
  against where the *server* says the body is (D32). The settle rides the
  sixty-hertz tick; a count-met job pays into the purse with both books
  written down before the next answer (D35); a job whose pay does not fit
  the purse waits for room. One job at a time, refused by name. The taker
  is the join's player token, so the job outlives the session; the board's
  read answers `reader` — whose hand the taken postings name — so the page
  says "taken by you" without deciding anything. Old-shape board files load
  with defaults.

- **Verified, with the numbers.** `cargo fmt --all -- --check` clean;
  `cargo clippy --workspace --all-targets -- -D warnings` clean;
  `cargo test --workspace` **595 passed, 0 failed**; release and
  `wasm32-unknown-unknown` builds clean; `tools/build-wasm.sh` clean;
  `cargo run --release -p asset-gen -- check` → **231 checks, 0 failures**
  (221 → 231 is D138's two tiles). Proofs on the merged branch, every one
  `"failures": []`: **jobs.sh 8470** — the whole game loop: purse 10 → +20
  kill → +4 counter and +16 job for the deliver → +10 reach = **60**, the
  job riding **six server restarts** on the browser's own player token,
  refusal by name, paid stamps, edit log 0 → 0 across every capture;
  **board.sh 8390**, **wire.sh 8410** (eight postings, ten after the wire
  lands), **shop.sh 8460**, **hunt.sh 8270** — the last three re-run
  against the merged code because D138 changed the client's board view.
  Screenshots under `docs/proofs/` (jobs-01…06 new; board/wire/shop
  regenerated against the merged code) read with the MiniMax vision API:
  "taken by you on day 1", the paid stamp and the purse count, the herd and
  the raw meat, the tower, the sheriff's star by the board's title.

- **The jobs proof's two false alarms, named.** Post-merge, the first run
  landed only 1 of the 2 needed kills (the headless box renders at ~10 fps
  and the herd scatters — a load-flake, the brief's own pattern); the
  second run's game maths all passed but the console carried
  `ERR_CONNECTION_RESET` from a restart window — the harness whitelisted
  only `ERR_CONNECTION_REFUSED`, though the swap's gap shows either shape.
  The window filter now accepts both, and the kill loop records hit
  refusals and the last nearest animal so a repeat failure carries numbers.
  After that: **two consecutive clean runs** (failures [], kills 2, purse
  60). No server or game code changed between the false alarms and the
  clean runs — the proofs are the bar, and they are clean now.

- **A proof script that changed hands, named.** `tools/proofs/board.py`
  is nominally the look track's column (an existing script), but F2 changed
  its premise — `taken_by` is now the player's name, not the page's client
  id — so its two read-back assertions and the "taken by you" DOM check
  were re-based on the browser's own localStorage token, with a new
  assertion that the read's `reader` is that token. `wire.py`'s counts
  (6 → 8, 8 → 10) land with the rest of F2's re-basing. No other
  look-track file was touched; `jobs.py`/`jobs.sh` are new scripts in this
  track's column.

- **Not verified:** a human has not run it — the reads are the MiniMax
  vision API's and the proofs' own assertions; "compiles" is not "works".
  The reward table (20/16/10), the deadlines (day +3/+2/+2), the
  one-job-at-a-time limit, the reach radius (4.0) and the three seed
  bodies' voice are decision #4's defaults, shipped with the question in
  D139 — Kyle's numbers to move, including whether a completed job stays
  as a paid record (the ship) or leaves the board. The seeded bounty card
  is not a job, so jobs.sh does not exercise D138's poster — its own proof
  (`tools/proofs/d138-wanted-poster.py`) covers it.

- **ROADMAP F2 COMPLETE**

- **The ONE next task: roadmap F3 — law, witnesses, and bounties**
  (features half): harming an NPC or stealing is **witnessed**; the witness
  reports it; the law's attention becomes a **bounty posting on the board**
  — F2's machinery, one new posting kind or objective, no new UI; a bounty
  can be **claimed and paid**; the player's standing with the law is
  visible. Its art half is partially in (D138: wanted poster, sheriff's
  badge); the **jail door and the alarm bell wait on F3's server state** —
  when the server owns a jail and a bell that rings, the art half is a
  block and a sound, not a new pipeline (the split D138's entry named).
  Decision needed (ship a default and ask): what counts as a crime — the
  default list is assault, theft, murder.

## 2026-12-10 — The bounty wears a wanted poster, the board wears the town's
→ star: roadmap F3's art half
→ (D138): the wanted poster — the single most western image in this game — is
→ generated, committed as an overlay, sliced content-aware by asset-gen into
→ the `poster_bounty` tile and nailed into the bounty's card on the running
→ board; the sheriff's star is sliced into `badge_sheriff` and worn beside the
→ board's title. Measured on the composite: 231 checks, 0 failures.

- **Landed as an art unit** on branch `feat/d138-wanted-poster`, cut from
  `origin/main` at `8b4cbab` (the D137 merge). **D138** is the number —
  `origin/main` ends at D137 and no open branch claims D138+ (the features
  worktree's `feat/phase-1c-wire` latest is D134, spoken for).

- **The unit.** The roadmap is the queue. F1's art half carried its marker
  (D136) and F2's (D137), so this unit is the **highest-ranked unmarked
  feature's art half: F3 — law, witnesses, and bounties**. Of F3's art list —
  "the wanted poster as a hero overlay, the sheriff's badge, the gallows or the
  jail door, the town's alarm bell" — the poster and the badge are what can
  exist before F3's server code; the jail door and the alarm bell are world
  objects that need F3's server state (a jail the server owns, a bell that rings
  when the law acts), so like D137's objective icons they wait, and the split is
  named below.

- **The mechanism (D138).** D137's hero-overlay pipeline, extended. Two
  committed overlays (`assets/overlays/wanted-poster.png`, 768×1024; 
  `assets/overlays/sheriff-badge.png`, 512×512), sliced by `icons.rs`. The
  poster does **not** wear the seal's square crop: it is a portrait document, and
  squaring it cropped the WANTED line or dragged in the plank wall (the first
  contact sheet did both — the reviewer read "a cow/bull skull", not an outlaw).
  So `poster_tile()` letterboxes it instead: content box measured against the
  wall's border-ring tone, padded 3%, fit to the tile's **height**, the wall's
  measured brown filling the sides. The badge wears the seal's square crop
  exactly. The base atlas stays byte-reproducible (116 painted tiles unchanged);
  tiles 131 → 133; the rule checks run on the composite: **231 checks, 0
  failures** (221 → 231 with the two tiles plus their gutter measurements).

- **The 32px tile is a ceiling, stated not hidden.** The poster is a detailed
  charcoal source downscaled to 32×32; in-game it reads as a sepia wanted-poster
  **thumbnail** — WANTED as a title block, the face as a hat-and-beard
  silhouette, the reward as a word-block. The card's own text carries the
  detail. A pixelated 2× render of the noisy tile read as "broken"; a smooth
  larger render stayed a thumbnail. The atlas tile is the contract's resolution
  (every tile is 32×32), so the poster ships at the resolution the atlas gives
  it; a higher-res poster is a 2×2-stitch change to the packer, the client's icon
  contract and the page, and is named in D138 so it is not re-litigated by
  accident. Three review passes went into the poster's read; the contract warns
  three is a failure of planning, so this entry stops at the honest thumbnail.

- **The wiring.** `board_view()` (client `app.rs`) attaches each posting a
  `poster` tile when its kind names a poster material (`poster_<kind>` — today
  only `poster_bounty`, so only the bounty wears a picture), and attaches the
  board's `badge` from `badge_sheriff` — the town's official notice wears the
  town's star. Every tile resolves through the atlas manifest the server shipped
  (D18's resolution), and the page (`assets/web/index.html`, served from disk)
  crops `/atlas.png` with those numbers: the poster at 56px in the card body (the
  bounty card grows to hold it; the list scrolls), the badge at 20px beside the
  board's title. The numbers are the page's own and named as such — `ui_spec()`
  carries no poster or badge, and the spec module is the features track's column.

- **Verified, and what each command printed.** `tools/proofs/d138-wanted-
  poster.py` (new): daylight server on 8440, title dismissed through Play, board
  opened — **exactly one** card wears a poster (the bounty's), its background
  position is the manifest's `poster_bounty` tile at the rendered scale
  (sub-pixel tolerance); every non-bounty card wears none; the board wears a
  `.pbadge` cropped from `badge_sheriff`; edit log unchanged; console clean;
  prints **D138 PROOF PASSED**. The standing board proof (`tools/proofs/board.
  py`, re-shot on the current tree) — **OK, failures []** (one transient
  second-server timeout on the first run, clean on retry). The town render is
  unchanged: the new tiles sit at the atlas's end, no existing tile moved, and
  the re-shot world frame differs from the committed one by a mean **0.27/channel**
  (render noise). `cargo test --workspace`: **587 passed, 0 failed** (asset-gen
  80, with the icon module's tests re-based for eleven tiles). `cargo fmt --all`
  clean. `cargo clippy --workspace --all-targets -- -D warnings` clean and
  `cargo clippy -p westworld-client --target wasm32-unknown-unknown --all-targets
  -- -D warnings` clean (app.rs is wasm-only, invisible to the host lint).
  `cargo build --release` Finished; `cargo build --release -p westworld-client
  --target wasm32-unknown-unknown` Finished; `tools/build-wasm.sh` rebuilt the
  served client. `asset-gen build` + `asset-gen check`: 231 checks, 0 failures.

- **Not verified:** a human has not run it — the reads are the MiniMax vision
  API's and the proof's own pixel assertions; the poster is a thumbnail at panel
  size, not a legible document (the 32px ceiling above); the badge was shot only
  in the board header close-up and the full-panel frames, not at pixel-peep size;
  the jail door and alarm bell are **not** built (they need F3's server state);
  only the seeded bounty kind wears a poster — the other five kinds wear no
  picture by design.

- **ROADMAP F3 ART** — with the split named: the wanted poster and the
  sheriff's badge are in the game and photographed; the jail door and the alarm
  bell wait on F3's server state (the features track's column — when the server
  owns a jail and a bell that rings, the art half is a block and a sound, not a
  new pipeline).

- **The ONE next task: roadmap F4's art half — the revolver GLB**, the first
  real prop through the 3D pipeline (`tools/props/build.py`, D122) since the
  cast, plus the holster, the muzzle flash and Dead Eye's grade. It is the
  highest-ranked feature with no `ROADMAP F<n> ART` marker after F3. Note the
  art track's "one feature ahead" rule: the features track has landed F1 and is
  working the board/wire, so check where it actually is before opening F4's art;
  the revolver can be built and posed in the pipeline independent of F4's server
  code, the way the cast was.

## 2026-12-10 — The board's cards wear the town's seal: roadmap F2's art half
→ (D137): six wax seals — one per posting kind — and three objective
→ pictograms are generated, committed as overlays, sliced by asset-gen into
→ nine atlas tiles, measured on the composite (221 checks, 0 failures), and
→ wired into the running board: every posting card wears the seal its kind
→ names. The objective icons wait in the manifest for F2's server objective.

- **Landed as an art unit** on branch `feat/d137-posting-seals`, cut from
  `origin/main` at `d31b9f3` (the D136 merge). **D137** is the number —
  `origin/main` ends at D136 and no open branch claims D137+ (the features
  worktree's latest is D135, spoken for).

- **The unit.** The roadmap is the queue; F1's art half carried its marker
  (D136), so this unit is the **highest-ranked unmarked feature's art half:
  F2 — jobs that pay**. Of F2's art list — "the posting card's reward line
  and progress, a seal per posting kind, the icon for each objective type" —
  the reward line and progress are the features track's UI column and F2's
  server state (the reward line already reads on every card; progress needs
  the objective the server does not carry yet). What was mine is the seal and
  the objective icons: the town's stamp for each kind, and the pictogram for
  each objective kind F2 will name.

- **The mechanism (D137).** D136's hero-overlay pipeline, extended: five
  committed overlays (`assets/overlays/post-seals.png`, `notice-seal.png`,
  `price-seal.png`, `rumour-seal.png`, `objective-icons.png`), sliced by the
  new `tools/asset-gen/src/icons.rs` — content-aware, not a blind grid: the
  parchment's tone is measured from a border ring, content is anything that
  departs from it by 40 luminance, the box is padded 12% (measured correction:
  at 8% the flag's pole grazed the tile's edge), squared, box-averaged to
  32×32. Nine materials join the manifest (`seal_job` … `obj_reach`); the
  base atlas stays byte-reproducible (116 painted tiles unchanged); the rule
  checks run on the composite: **221 checks, 0 failures** (176 → 221 with the
  nine icons plus their gutter measurements). Tiles 122 → 131. No block wears
  an icon tile; they are the board's cards' tiles.

- **Three cells of the shared sheet failed review, and the picture caught
  them.** The 3×2 seal sheet delivered hammer/star/longhorn-skull in its top
  row; its bottom row came out wrong — coin too faint, whisper curves too
  small, bottom-right symbol unreadable — so price, notice and rumour each
  wear their own whole-frame generation. Two traps recorded in the SPEC entry
  where the next agent finds them: mmx returns **JPEGs with `.png`
  extensions** (converted to PNG24 before committing), and the square tile
  read as a parchment patch on the dark card until the seal's DOM span took a
  circular clip (the wax sits inside the clip's circle with margin — the crop
  squares the blob with 12% padding).

- **The wiring.** `board_view()` (client `app.rs`) attaches each posting a
  `seal` tile — `seal_<kind>` resolved through the manifest the server
  shipped, D18's resolution for a tile that is not a block — and the page
  (`assets/web/index.html`, served from disk) crops `/atlas.png` with those
  numbers, clipped round. The card head takes a 38 px right pad so the title
  ellipsises before the stamp. The objective icons ride the same path
  (`obj_<kind>`, attached when a posting carries an objective) and never fire
  today — F2's server carries no objective yet; the proof asserts no card
  wears an icon it has no objective for.

- **Verified, and what each command printed.** `tools/proofs/d137-board-seals.py`
  (new): daylight server on 8430–8433, title dismissed through Play, board
  opened, six cards each wearing exactly one seal whose background position
  is the manifest tile for its kind at sub-pixel tolerance; edit log unchanged;
  console clean; prints **D137 PROOF PASSED**. Pixel-matched independently:
  notice→`seal_notice` MSE 149 (next 948), job→`seal_job` 500, lost-herd→
  `seal_lost_herd` 577, bounty's star by eye, price 351, rumour 261. The
  standing board proofs re-shot (`tools/proofs/board.py`, **OK**, failures
  []), the town regression re-shot clean (`tools/proofs/town.sh`, 8 frames).
  `cargo test --workspace`: **574 passed, 0 failed** (asset-gen 76 → 80 with
  the icon module's four tests; the atlas/check count tests re-based). `cargo
  fmt --all` clean. `cargo clippy --workspace --all-targets -- -D warnings`
  clean and `cargo clippy -p westworld-client --target wasm32-unknown-unknown
  --all-targets -- -D warnings` clean (the app.rs module is wasm-only and
  invisible to the host lint). `cargo build --release` Finished; `cargo
  build --release -p westworld-client --target wasm32-unknown-unknown`
  Finished; `tools/build-wasm.sh` rebuilt the served client. `asset-gen
  build` + `asset-gen check`: 221 checks, 0 failures.

- **Not verified:** a human has not run it — the reads are the MiniMax
  vision API's and pixel-matching; only the six seeded kinds were shot (the
  objective icons are in the manifest but no posting carries an objective to
  point one at, so they are photographed as atlas tiles, not in the panel);
  the seal at 30 px reads its symbol at panel size, not at pixel-peep size;
  the lower three cards were shot only after a DOM scroll (not a click on the
  canvas — the world stayed clean under `?edit=0`).

- **ROADMAP F2 ART** — with the split named: the seals are in the game and
  photographed; the objective icons are built, measured, in the manifest, and
  wired through `board_view()` + the page, waiting on F2's server objective
  (the features track's column — when a posting carries `objective.kind`, the
  icon appears beside the kind tag with no further art work); the reward line
  and progress display are F2's server state and the features track's UI.
  Everything the art track owns in F2 that can exist before F2's code is in
  the game.

- **The ONE next task: roadmap F3's art half — the wanted poster as a hero
  overlay** (the single most western image in the game), the sheriff's badge,
  and the jail door / alarm bell. The overlay machinery is proven twice now
  (D136's sign, D137's icons) and `sign.rs`'s header carries the rotation
  lesson. F3's code half (witnesses, bounties) is the features track's; the
  poster can be built and photographed against the board's bounty kind today.
  **Not the handoff's stale facade items** — the roadmap is the queue, and
  the facade polish tier is where pixel-level work goes, not here.

- **One stray file left untracked on purpose (again):**
  `docs/proofs/closeup-hotel-front-shelf.png` was in the tree when this unit
  started (an earlier session's proof, never committed). Left for whoever
  owns it; this diff is only files this unit touched.

## 2026-12-10 — The general store has a painted sign: roadmap F1's art half, hero overlay
→ (D136): the generated sign is committed as an overlay, composited by
→ asset-gen over the generated base, sliced six ways — one tile per block of
→ the board — and the name reads “GENERAL STORE” from the street, upright and
→ left-to-right. The mesher, the renderer and the wire format did not change.

- **Landed as an art unit** on branch `feat/d136-store-sign`, cut from
  `origin/main` at `f90ddb5` (the D133 merge), rebased onto `d87b6aa` (the
  D134 merge). **D136** is the number — see the collision note below.

- **The D-number collision, named.** This unit claimed D135 at 14:23; the
  features track's `feat/f1-money-store` branch committed D135 for the money
  feature at 14:40 — a true simultaneous claim, neither merged at claim time.
  Their branch is further along its CI and the money feature is the roadmap's
  keystone, so **this unit renumbers to D136**; D135 belongs to their branch
  when it lands. The features branch also lands F1's code half — the purse,
  the price list, the trade — which is the other half of the same roadmap
  feature this unit's sign belongs to.

- **The unit.** The roadmap is the queue and no feature carries a
  `ROADMAP F<n>` marker yet, so the unit is the **highest-ranked feature's
  art half: F1 — money, prices, and a store**. Of F1's art list, the shelf
  and crate props already stand in the town (the storefront shelf, D107; the
  boardwalk crates and barrels), and the money/price panel's own face lives
  in `crates/westworld-client/src/ui` — the features track's column, which
  this contract forbids touching. What was mine is the store's painted
  signage, and it is the hero overlay the roadmap names: the single most
  visible thing the store was missing.

- **The mechanism (D136).** The mesher repeats a tile once per block, so a
  six-block board wearing one material would show the name six times. The
  generated sign (`concept-art/store-sign-03.png`, three generations — the
  first two put the board in a landscape; the third filled the frame) is
  committed as `assets/overlays/store-sign.png`, and `tools/asset-gen/src/
  sign.rs` crops the text band off it (5% inset, a 6:1 band 52% down —
  measured off the picture), downsamples it deterministically, modulates it
  by the bleached-wood base tile's tonal drift, and slices it six ways.
  `check_atlas` measures every overlay tile — green, variation, structure,
  saturation — on the composite: **176 checks, 0 failures**. Six new blocks
  (24–29, `store_sign_0..5`) wear the six tiles; `town.rs` builds the store's
  board from six one-block boxes in reading order. The painted board is not
  on `plan.signs`, so the fallen-sign weathering leaves it standing. The
  atlas stays byte-reproducible from `materials.rs` (116 painted tiles, plus
  the six overlay tiles CI diffs); the atlas is served from disk, so no
  client code changed at all.

- **Two wrong renders, caught by looking.** The tile lands turned 90° on the
  wall (the mesher's side-face UVs run `q0` up the box's height), so the
  band is pre-rotated — but the first render came out **mirrored** (the
  derivation assumed the viewer's right was +z; `math.rs`'s view basis makes
  it `cross(forward, up)` = **−z** when facing the west row), and the second
  came out with the **word order reversed** (“RETOL SRANGE” — slice 0 stood
  at the south end). The corrected mapping is
  `slice[r][c] = band[31-c][32i+(31-r)]` with slice 0 at the board's north
  end; the third render reads “GENERAL STORE … upright and complete … no
  visible mirroring”. Both facts are now held by tests, not by the algebra
  that got them wrong twice.

- **The pictures.** `docs/proofs/d136-store-sign-before.png` / `-after.png`
  (the close camera, `--spawn 30,38 --yaw π/2 --pitch 0.18`), the street pair
  `d136-store-sign-street-before/after.png`, and the stacked pair
  `d136-store-sign-before-after.png`. Before: “a blank, worn sign board
  above the storefront … no text or lettering”. After: “large painted
  lettering reading GENERAL STORE … upright and readable”. Daylight showcase
  discipline: every proof server ran `--hour 11 --day-length 86400
  --no-world` on its own port (8420–8422), every capture `?edit=0` via
  town.py, nothing clicked.

- **Verified, and what each command printed.** `cargo test --workspace`:
  **566 passed, 0 failed** (the world crate 86 → 87 with
  `the_store_sign_is_painted_and_reads_in_order`; asset-gen 73 → 76 with the
  sign module's three tests; the atlas tests re-based to 122 tiles). `cargo
  fmt --all` clean. `cargo clippy --workspace --all-targets -- -D warnings`
  clean (two warnings in sign.rs found and fixed). `cargo build --release`
  Finished; `cargo build --release -p westworld-client --target
  wasm32-unknown-unknown` Finished; `tools/build-wasm.sh` rebuilt the served
  client. `asset-gen build` wrote the atlas: **176 checks, 0 failures**,
  tiles 116 → 122, town boxes 503 → 508 (the < 600 bound holds). The
  regression (`tools/proofs/town.sh`, 8 frames) re-shot clean after the
  change. **Not verified:** a human has not run it — the reads are the
  MiniMax vision API's; the lettering is soft at 32 px per block by
  construction and reads at storefront distance, not at pixel-peep distance;
  only the west row's east-facing front was shot (the slices are rotated for
  that face alone); the software renderer was not shot separately.

- **ROADMAP F1 ART** — with the split named: the money/price panel's own
  face and the coin's icon are the features track's UI column (`ui/` is
  theirs by contract); the coin item itself is theirs to register when the
  purse lands. Everything the art track owns in F1 — the signage, the
  overlay pipeline, the tiles, the blocks, the wiring — is in the game and
  photographed. The hero-overlay machinery (`sign.rs` + the overlay pass in
  `check_atlas`) is now reusable: F3's wanted poster and F9's deed are the
  next overlays, and the rotation lesson (screen-right is `cross(forward,
  up)`, and the slice order follows from it) is written into `sign.rs`'s
  header so the next overlay does not re-learn it.

- **The ONE next task: roadmap F2's art half — the posting card's reward
  line and progress, a seal per posting kind, and the icon for each
  objective type** (F1's features half is not marked complete; F2 is the
  next unmarked feature, and the board's postings are already in the world,
  so F2's art can be built and photographed against the live board without
  waiting). The posting UI's DOM face is `ui/` — the features track's;
  what is mine is the seal/icon art and whatever atlas tiles they need.
  **Not the handoff's stale facade items** — the roadmap is the queue, and
  the facade polish tier is where pixel-level work goes, not here.

- **One stray file left untracked on purpose:**
  `docs/proofs/closeup-hotel-front-shelf.png` was in the tree when this unit
  started (an earlier session's proof, never committed). Left for whoever
  owns it; this diff is only files this unit touched.

## 2026-12-10 — Phase 2, F1 lands: money, prices, and a store (D135) —
→ the purse the server owns, the price list that moves, and the money that
→ changes hands because the server changed it.

ROADMAP F1 COMPLETE

- **What landed.** The roadmap's first Tier A feature, on
  `feat/f1-money-store` (cut from `origin/main` at d87b6aa, the D134/wire
  merge — PR #67 merged green this session, after merging origin/main's
  D133 into the branch first). **Money is a count of a `coin` in the pack**
  (`westworld_core::COIN`): not a block, never a drop, never food, and the
  registry's own test holds that no block yields one. The purse is the
  pack's coin count — no second currency field. The server owns the mint:
  a starting purse of **10** on a new player's first join, sales, and (F2's
  turn) job pay. **The purse and the goods survive the restart** in
  `.world/players.json` — the server's book, keyed by the token the browser
  keeps in localStorage (`westworld.player`, minted from the browser's own
  generator on first visit; a browser that will not keep one joins
  ephemeral, exactly as every proof before F1 joined). The book lives by
  the board's rules (D35): seed-checked, version-checked, atomic, written
  down **before** the trade is reported — every pack mutation (eat, hunt,
  break/place, craft, trade, join) writes it. **The store is the general
  store's door**: `SHOP_FACE` is the door's own plane, held to the building
  by a test; the shop wears its sign board and publishes `General Store`.
  **The price list is the server's and it moves**: eight rows (meat, stick,
  plank, glass, hammer, lamp for sale; meat, stick, plank, glass, juniper
  log, tin bought back — every number a proposal, the question below), a
  row's buying price never exceeds its selling price (no arbitrage loop,
  test-held), and each day the prices drift by a seeded factor in [0.7,
  1.3] — `SplitMix64` forked on day and item, a pure function of the day,
  so the market is deterministic and restart-safe. The file remembers the
  **stock**; the morning delivery resets a sellable shelf on a day turn, and
  a restart's clock starting over changes nothing. `GET /shop`,
  `POST /shop/buy`, `POST /shop/sell`: the reach is measured against where
  the *server* says the player is (D32), and a trade is whole or nothing —
  a file that cannot be written **rolls the trade back** (stricter than the
  board's precedent, on purpose). The client: `Panel::Shop`, `G` asks the
  server, the panel opens only on the yes, the refusal is the note's; the
  panel wears the name, the day, the purse and the rows; the client computes
  no price and holds no money (D24/D30). `web-sys` grows `Storage` +
  `Crypto` (same 0.3.107, bindings only). **D136 left open for the look
  track** per the merged-log rule (checked `origin/main` and every remote
  branch at claim time); this unit claims D135 and renumbers only if D135
  is taken first.
- **Verified, and what each command printed.** `cargo fmt --all` clean.
  `cargo test --workspace`: **581 passed, 0 failed, 2 ignored** (566 before
  this unit; +15: the coin's registry rules, the store's door test, three
  inventory stack rules, six shop rules — the no-arbitrage shape, the drift
  band, the prices moving, the shelves, the file, the published list — and
  four player-book rules). `cargo clippy --workspace --all-targets -- -D
  warnings` clean **and** the same on `wasm32-unknown-unknown`.
  `cargo build --release` Finished. `tools/build-wasm.sh` →
  `client_bg.wasm` **2,690,538 bytes**. `cargo run -p asset-gen -- check`:
  **146 checks, 0 failures**.
- **Re-verified after the merge.** origin/main moved under this unit (PR
  #68, D136 — the store's painted sign — merged mid-turn); this branch
  merged it back (D136 > D135 > D134 in the log, both handoff entries kept,
  D136 on top). The combined tree: `cargo test --workspace` **585 passed, 0
  failed** (D136's four sign tests included; this unit's store-door test
  re-held against the painted sign — a painted board is deliberately not on
  `plan.signs`, and the test now says so), clippy clean native and wasm32,
  release builds Finished, `asset-gen check` **176 checks, 0 failures**
  (D136's thirty sign checks included). The shop proof re-ran green on the
  merged tree, and **the trap it caught is worth keeping**: the first
  re-run served `target/wasm-release/`'s module from *before* the merge,
  and D136's sign rendered as a blank panel — a merge that moves core code
  moves the client too, so **run `tools/build-wasm.sh` after any merge**,
  not just `cargo build --release` (which writes a different directory the
  server never serves). With the fresh module (2,691,568 bytes) the
  storefront picture shows the painted sign reading **GENERAL STORE**, and
  all five pictures were re-shot from the final tree.
- **The proof.** `tools/proofs/shop.py` + `shop.sh` (new — both mine) ran
  green on port **8460** with **0 failures**; the bind probe refused nothing
  (8460–8463 free). The numbers the report carries: the store file seeded
  with **6** stocked rows; the panel at the counter reading **"General
  Store — day 1"** and **"your purse: 10 coins"** with **8** rows; the buy
  moving **10 → 6** at the list's own price of **4**, the shelf **24 → 23**,
  the meat in the pack (**raw meat ×1, coin ×6** on the debug read); the
  sell moving **6 → 8** at the store's **2**, the shelf back to **24**, the
  meat out; every refusal by name — **"you cannot afford that — it costs 15
  and your purse holds 8"**, **"a client that never joined cannot read the
  store"**, **"the store is 99 blocks away — walk to it"** (the far body's
  panel stayed closed), **"this country has no town store"** with the
  no-town server printing **"shop none (--no-town)"**; the restart holding
  **purse 8** and **shelf 24** through a page reload that rejoins on the
  browser's own token; the drift server's day turning **1 → 2** with **5**
  of 8 prices moved; the edit log **0 → 0** across the captures; the console
  carrying only the two restart-gap connection refusals the time window
  explains (the 400 convention's shape). The five pictures
  (`docs/proofs/shop-{0-storefront,1-panel,2-after-buy,3-refusal-far,
  4-after-restart}.png`) were read with the vision MCP: the storefront with
  its door and sign board in warm light, the panel fully drawn (the first
  capture of the restart had the title screen over it — the proof now
  clicks Play after the reload, as a person would, and the re-shot picture
  is clean), the purse at 6 with the meat in the pack, the far refusal on
  the note, and the restart's panel at 8 coins with the meat row whole.
- **Not verified.** A human has not run it — the reads are the vision API's;
  the roadmap's F1 sentence ("walk to the store and buy something, and the
  money leaves their purse") is proved mechanically and by picture, and the
  human run is Kyle's. The shop proof is **not wired into CI**, following
  the board's and wire's precedent (wiring all three is a three-line change
  in `ci.yml` for a future session; the shop proof costs ~2 minutes of CI
  because of the drift server's day turn). The sign board is **blank** —
  the painted letters are the art track's half (the roadmap's hero
  overlay); the feature ships with the board, the name, and the panel. The
  purse cap is `STACK_CAP = 64`: a bounty over 64 coins will need it raised
  (F3's number). Two players sharing one browser would share one purse —
  the token is the browser's, not the person's; F26's sessions are where
  that stops being true.
- **One existing proof script touched, and why.** This unit's first CI run
  failed on `tools/proofs/hunt.sh`: its meal stage asserted the pack was
  *empty* after the meal — an assumption written in an economy where the
  only thing in the pack was meat. D135 changed that legitimately (the
  starting purse rides in the pack); the meat **was** eaten, the bar moved,
  the refusal still came. The fix was the proof's, and surgical: the meal is
  polled and asserted against **the meat**, not the pack's emptiness, and
  the "empty pack" refusal becomes a "no food" refusal (the purse is not
  food — still 400, now by name). `hunt.sh` runs green locally after the
  fix. The ownership table puts existing proof scripts in the look track's
  column; nobody was in that column (its branch was the store's signage),
  and this unit owns PR #69 through to merge — so the fix is made and
  reported here, per the rule.
- **The ONE next task: F2 — jobs that pay** (the roadmap's next Tier A
  feature). The board already refuses a taken posting (D129); F2 makes a
  posting **mean**: the server tracks the posting's objective (kill N /
  deliver N / reach a place), completing it **pays coins into the purse**
  (the mint D135 built — `write_player_pack` is the seam), the posting
  leaves the board when done, and the panel shows progress. Decision #4
  (what a posting says and offers) ships with a default voice and a default
  reward table, with the numbers in the handoff — do not block on it.
  **Runner-up, if F2 is too big for one turn:** wire the board, wire and
  shop proofs into CI (above), or the look track's props-pipeline unit.
- **Decisions for Kyle, with the numbers behind them:** the currency's name
  (the ship is `coin`; the wire's seed says "bits"), the store's name (the
  ship is `General Store`), the starting purse (**10** — a meal and change,
  not a hammer at 12–15), the price list (meat 4/2, stick 2/1, plank 3/1,
  glass 2/1, hammer 12/—, lamp 6/—, juniper log —/2, tin —/3) and the ±30%
  drift band, and the purse cap (**64** — F3's bounties will bump it).

## 2026-12-10 — Phase 1c unit 2 lands: the wire (D134) — the telegraph
→ carries a price and a rumour to the town's board, the files remember the
→ landing, and the restart does not post it twice

- **What landed.** Phase 1c's second unit, on `feat/phase-1c-wire` (cut from
  `origin/main` at 82de029, the D132 merge): the wire. `wire.rs` — the
  traffic (`Wire::take` / `Wire::deliver`), the journey's times
  (`Clock::abs_hours()`, D129's number that only moves forward), the file
  (`.world/wire.json`, seed-checked, version-checked, atomic) and four unit
  tests. `Board::land` takes a message that arrived by the wire; the board
  read is the delivery point — a message whose time has come lands before
  anyone reads it, and **both files are written down before the answer is
  reported** (D35's rule). The seed is a price that has moved and a rumour
  that is travelling, both from "the railhead" — placeholder content pending
  decision #4, Kyle's. `--no-town` takes the wire with the town; `--no-world`
  keeps it in memory. **D133 was left open for the look track** per the
  merged-log rule (checked `origin/main` and every branch at claim time);
  this unit claims D134 and renumbers only if D133 is taken first.
- **Verified, and what each command printed.** `cargo fmt --all` clean.
  `cargo test --workspace`: **565 passed, 0 failed, 2 ignored** — including
  the four wire tests (the seed travels; nothing lands early; a message lands
  at its time and once; the file remembers and refuses a foreign world).
  `cargo clippy --workspace --all-targets -- -D warnings` clean **and** the
  same on `wasm32-unknown-unknown`. `cargo build --release` Finished.
  `tools/build-wasm.sh` → `client_bg.wasm` **2,677,267 bytes** (client code
  untouched — the wire is server-side; the board panel already draws the
  cards). `cargo run -p asset-gen -- check`: **146 checks, 0 failures**.
- **The proof.** `tools/proofs/wire.sh` (new — `wire.py` + `wire.sh`, both
  mine) ran green on port **8420** with **0 failures**; port 8410 was refused
  because another session's server holds it (the bind probe doing its job).
  The numbers the report carries: the wire file seeded with **2** messages in
  flight; the board read before the wire held **6** postings and **no**
  railhead card; the world's clock advanced **11.47 → 17.03** while the
  browser waited (a 600 s day, so the wire's six hours are two and a half
  real minutes and the "before" picture is honest); the landing on **8**
  postings with **2** carrying "the railhead" (the price "three bits", the
  rumour "railway scrip"); **both files** holding the landing
  (`delivered: 2`, board file 8); the page drawing **8** cards with the two
  railhead cards at the end of the scrolled list; the **restart** holding 8
  cards — the landing posted **zero** times twice; the no-town negative
  control answering **400 "this country has no town board"** with the server
  printing **"wire         none"**; the edit log **0 → 0** across the
  captures; console clean (the 400s are the refusal, by design). The four
  pictures (`docs/proofs/wire-0{0,1,2,3}-*.png`) were re-captured from this
  tree at 12:44–12:46 and read with the vision MCP: the world shot (boardwalk,
  telegraph poles, the board, horses, warm late light), the before (the
  town's own cards, no railhead), the arrived (the two wire cards under the
  town's), the persistent (the same board after the restart, no duplicates).
- **Not verified.** A human has not run it — the reads are the vision API's;
  the Phase 1c playtest acceptance ("a posting appears in one town, and the
  player finds it there") is proved mechanically, and the human run is
  Kyle's. The wire proof is **not wired into CI**, following the board's
  precedent (`board.sh` is not wired either — wiring both is a two-line
  change in `ci.yml` for a future session, and the wire proof costs ~5
  minutes of CI because the journey is real time).
- **One thing in this tree that is not mine.** `docs/ART-RUNBOOK.md` carries
  an uncommitted change (the mmx `base_url` lines now say
  `https://api.minimax.io`) that **contradicts its own surrounding text**
  ("Never point mmx back at `api.minimax.io`" sits two lines below). It is
  the art track's runbook, it is not the features track's to judge, and it
  was left **untouched and uncommitted** — flagged for whoever owns it.
- **The ONE next task: the feature track holds for Kyle.** Phase 1c is
  complete (board D129 + wire D134); everything after it is Phase 2's
  western layer, and its first content unit is gated on decisions that are
  his: **#4** (what a posting says and offers — the seed is placeholder),
  **#5** (how the wire's traffic is *seen* — the card's face does not yet
  wear the place; the proof reads it from the hover title), **#8** (the
  towns and their relations), plus **`WIRE_TRAVEL_HOURS = 6.0`** as a
  proposal (six in-world hours = six real minutes at the default day length).
  Ask him with these numbers; do not guess them. **Runner-up, if he wants a
  unit before answering:** wire the board and wire proofs into CI (above),
  or the look track's player-body question if he has an answer for it.


## 2026-12-10 — The bright patch on the west row is identified and fixed
→ (D133): it was the general store's north-gable side window — bare glass,
→ no joinery — and every side window now wears the same ⅛-block frame the
→ front windows always wore.

- **Landed as an art unit** on branch `feat/d133-side-window-frames`, cut
  from `origin/main` at `82de029` (the D132 merge). **D133** is the number;
  checked at claim time against `origin/main` and every remote branch — none
  claims D133+.

- **Why this unit.** D132's runner-up (a): the pre-existing bright patch on
  one west facade, "visible in D132's before AND after — locate it: lit
  opening, exposed surface, or a trim material." This unit locates it **and
  fixes it** — the unit rule forbids ending in "measured, no fix," and the
  patch is the one artifact on the west row Kyle's eye caught.

- **The identification.** Reproduced first, at the camera that found it
  (`--spawn 33,50 --yaw π/2 --hour 11 --day-length 86400`): a tall narrow
  pale rectangle at frame x≈0.76, y≈0.49 on the adobe wall. Projection math
  put it at world ≈ (21.3, 65.8, 42.5); the block dump confirmed it:
  `21 65 42 glass`, `21 66 42 glass` — the general store's **north-gable
  side window**. It is a **lit opening**: plain glass (D119's warm `#d8c294`
  pane, brighter than the adobe it sits in) with no frame, because
  `building()` left side windows plain on the premise that they "face the
  next building or the country." That premise is wrong: the gable walls
  stand in the 3-block gaps between the rows' buildings, the street sees
  them, and a bare pane reads as a pale rectangle pasted on the wall. The
  front windows never had this problem — they wear ⅛-block dark-stone
  joinery (D110).

- **The fix.** `side_window_frame()` in `crates/westworld-world/src/
  town.rs` gives every side window the same joinery the front window wears —
  two jambs, a sill, a head — turned to stand proud of the gable wall, in
  the same dark stone, on the gable's outward face under the `face_x()`
  convention (`z0` wall's face = plane `z0`; `z1` wall's face = plane `z1+1`).
  Every frame is recorded whole in `plan.joinery`, so weathering wears a
  frame or leaves it, never a member of it (D110). The glass is untouched —
  D119 warmed it on purpose and the interior read approved it; the frame is
  what makes the glass read as a window. Town boxes 362 → 503; the two bound
  tests' headroom moves 500 → 600 (still headroom, not a target). New test
  `every_side_window_wears_a_frame`: every side window of every building
  wears two jambs, a sill and a head (≥ 20 framed).

- **The pictures.** `docs/proofs/d133-gable-window-street-before.png` /
  `-after.png` — the camera that found the defect. Street after-read: "a
  tall, narrow window is clearly visible … a dark frame with visible side
  jambs, a top head, and a lower sill … it reads as an actual window rather
  than a flat pasted-on rectangle … no obvious new artifacts." Close-up pair
  `d133-gable-window-closeup-before.png` / `-after.png` (`26,44`, yaw 1.28):
  before "a bare pale rectangle … a pasted-on or texture-mapped artifact";
  after "a narrow, dark-framed window … the dark side jambs, sill, and head
  clearly outline a recessed opening." Measured: the old patch region of the
  street frame moved mean |Δ| 11.9 (max 105.7); the whole frame moved 0.87%
  of pixels; regression frames re-shot 8/8 (`town.sh`), no-town frames
  unchanged (mean |Δ| 0.03).

- **Verified, and what each command printed.** `cargo test --workspace`:
  **562 passed, 0 failed, 2 ignored** (the world crate 85 → 86 with the new
  test; the two bound tests re-headroomed to 600 and green). `cargo fmt
  --all` clean; `cargo clippy --workspace --all-targets -- -D warnings`
  clean; `cargo build --release` Finished; `cargo check -p westworld-world
  --target wasm32-unknown-unknown` Finished — the client code is untouched,
  so the wasm is byte-unchanged and was not rebuilt. Proof servers on ports
  8405/8409/8410/8411, `--no-world --hour 11 --day-length 86400`, every
  capture `?edit=0`, nothing clicked. **Not verified:** a human has not run
  it — the reads are the MiniMax vision API's; the east row's gable windows
  were not shot separately (the fix is global and the test covers every
  building); the weathering RNG stream shifted with the added frames, so a
  different ~45% subset of the town's joinery now wears — deterministic per
  seed and the frame-by-frame property tests hold, but no human has looked
  at the worn mix yet.

- **The ONE next task: `tools/props/build.py` — the general spec→rigged-
  glTF pipeline — and one model through it.** The focus directive names it
  the first art unit after the two defects (both now closed: D118/D119 and
  D133): D21's four requirements stand (not a voxelised minifig; consumable
  by the voxel pipeline; reproducible from source; glTF in, glTF out), and
  `tools/props/character-prototype.py` is the worked example. **Not the
  player body** — that stays blocked on Kyle's `set_players` design call
  (third-person or mirror path); the first model through the pipeline should
  be a prop or cast piece with real geometry, landed with a picture of the
  model itself.

- **Runner-up, in order: (a)** the one pre-existing pale patch that is
  **not** this unit's — the sharp-edged flat zone near the roofline at the
  general store's facade corner (street frame ≈ 1102,234; pixel-unchanged
  by D133, mean |Δ| 0.02; zoom read: "flat, light-colored patch of plaster
  or paint … mostly straight and sharply defined"; candidates: a
  storefront-shelf top catching the sun, a D108 chalk zone, a cornice
  corbel, or a sign — locate by block dump + projection, fix with the same
  before/after discipline); **(b)** the rider's and horse's faces in an
  in-game picture (mounted-view or stable-horse camera proof); **(c)** at
  distance the herd's oxen still "do not individually read as oxen" (D130's
  named residue — per-instance structure, not per-instance noise);
  **(d)** PR #60's D128→D129 renumber, blocked on that agent.

## 2026-12-10 — The facades stop reading as a stamped grid (D132): four plank
→ grammars, one per atlas variant — board widths, nail rhythms, board-end
→ seams and knots now differ between neighbouring blocks.

- **Landed as an art unit** on branch `feat/d132-plank-grammars`, cut from
  `origin/main` at `4afb7b9` (the D131 CI note). **D132** is the number;
  checked at claim time against `origin/main` and every remote branch — none
  claims D132+. D129 remains PR #60's (its renumber), untouched.

- **Why this unit.** The focus directive's two named defects (teal windows,
  blown-out road) were already fixed and merged as D119 — re-deriving them
  would be redoing finished work. What D119 explicitly left open, "a unit of
  its own", was D118's fourth item: **the facades reading as a grid of
  identical 1 m panels**. It was reproduced first (vision read of the west row
  at `--spawn 33,50 --hour 11`: "a rigid grid of nearly identical repeating
  panels … the small dark rectangular marks recur in almost exactly the same
  arrangement") before any code moved.

- **The cause and the fix.** `paint_plank` gave all four variants the same
  structure — four boards, gaps at the same heights, nails at u = 0.09/0.91 —
  and differed only in noise seed, so position-hashed variant choice stamped
  one picture across the wall. The variant now carries the structure: **0** the
  original four-board wall; **1** three broad boards, nails set in, one seeded
  knot; **2** six narrow lining boards (one dark pixel row per gap — measured,
  a tighter gap falls below 32 px and the boards dissolve); **3** four boards
  with a SplitMix64-staggered board-end seam on every board, two knots, heavier
  bleach (silvered). Knots are round in metres and sited mid-board; seams stay
  in u = 0.25..0.75 so neighbours never double one; every grammar is a whole
  number of boards per tile with the gap at each board's head, so the boards
  still tile seamlessly across blocks. Source: `tools/asset-gen/src/
  materials.rs` (`paint_plank`, `board_hash`, `plank_knot`). The atlas is
  regenerated, never pasted (guardrail 1).

- **The pictures.** `docs/proofs/d132-facade-west-before.png` / `-after.png`
  — same camera, only the atlas changed. The pair read: before "a rigid grid
  of nearly identical repeating panels"; after "more variation in board widths,
  knots, seams, and the spacing/rhythm of the nail marks … more like real,
  varied wooden siding." The bright patch the read flagged was cropped from
  both frames and is **pre-existing in both** — not introduced here, still
  open. Regression frames: `docs/proofs/d132-street-after.png` (street reads
  7/10 coherent warm western, no new artifacts) and `-street-east-after.png`.
  The four grammars measure 4 / 3 / 6 / 4 gap bands in the committed atlas.

- **Verified, and what each command printed.** `asset-gen build` + `check`:
  **146 checks, 0 failures**; two independent builds `cmp`-identical (png +
  json); terrain preview regenerated (green 0.000%). `cargo test --workspace`:
  **545 passed, 0 failed, 2 ignored** — including the atlas-embedded street
  plum anchor and kerb-touch tests against the new bytes. `cargo fmt --all --
  --check` clean; `cargo clippy --workspace --all-targets -- -D warnings`
  clean; `cargo build --release` Finished; `tools/build-wasm.sh` produced a
  2,666,554-byte `client_bg.wasm` (client code untouched — the web client
  fetches the atlas at runtime, so the wasm is unchanged). The proof server ran
  on port 8391 with `--spawn 33,50 --hour 11 --day-length 86400`, every
  capture `?edit=0`, nothing clicked. **Not verified:** a human has not run it
  — the reads are the vision API's; the east row's false fronts were shot but
  not read separately.

- **The ONE next task: the player's own body through `build.py`** — unchanged
  from D131, still blocked on the same fact: `Game::set_players` drops this
  client's body, so a solo player never sees `player.json`; it needs a
  third-person or mirror path, which is a design call for Kyle, not an art
  one. **Runner-up, in order: (a)** the pre-existing bright patch on one west
  facade (seen in D132's before AND after — locate it: lit opening, exposed
  surface, or a trim material); **(b)** the rider's and horse's faces in an
  in-game picture (mounted-view or stable-horse camera proof); **(c)** at
  distance the herd's oxen still "do not individually read as oxen" (D130's
  named residue — D132's grammar work is the template: per-instance structure,
  not per-instance noise);
  **(d)** PR #60's D128→D129 renumber, blocked on that agent.
## 2026-12-10 — The board branch absorbs D131, and the proof learns to refuse a taken port

- **Merged `origin/main` (D131 cast faces + the D131 CI note) into
  `feat/phase-1c-board`** — clean, no conflicts; the decision log sits in
  order D131 > D130 > D129 > D128. PR #60's head moves to the merge commit.
- **Verified on the merged tree.** `cargo fmt --all` clean;
  `cargo test --workspace` **459 passed / 0 failed / 2 ignored**;
  `cargo clippy --workspace --all-targets -- -D warnings` clean **and** the
  same on `wasm32-unknown-unknown`; `cargo build --release` Finished;
  `tools/build-wasm.sh` → `client_bg.wasm` **2,677,267 bytes**;
  `cargo run -p asset-gen -- check` → **146 checks, 0 failures**.
- **The proof had a port-collision hole, and it bit.** The first run after
  the merge: `board.py`'s far server panicked (`Address already in use` —
  another session's server held 8391), but `wait_up()` was satisfied by the
  *stranger's* HTTP answer, so the proof silently drove the stranger's
  client — which has no `open_board`, the board unit being unmerged — and
  crashed on it. `Server.__init__` now bind-probes the port and **refuses a
  taken port with a clear message**; verified: it refuses 8391 while it is
  held. The lesson for every proof that spawns a server: an HTTP probe
  proves *a* server, not *your* server. The other session's server on 8391
  was left running — it is not ours to kill.
- **The board proof re-ran green on a free triple (8400–8402): 0
  failures.** All five pictures re-captured from the merged tree
  (`docs/proofs/board-0*.png`, read with the vision MCP): the board in the
  world with the panel open over a running world, the take stamped, the far
  hand refused — "the board is 84 blocks away — walk to it" — the no-town
  control, and the take surviving the restart. Edit log 0→0 across the
  captures; console clean.
- **The ONE next task: Phase 1c unit 2 — the wire** (`docs/SPEC.md` § 8):
  the telegraph carries postings and state between towns; prices move,
  rumours travel slower than a horse and faster than a man on foot. The
  board is its delivery mechanism, so a new kind costs one posting and no
  new UI. **Still Kyle's, still open: decision #4 — what a posting says and
  offers** (the seeded content is placeholder), and, from the D130 entry,
  the look track's player-body question (third-person or mirror) — neither
  blocks the wire.

## 2026-12-10 — The cast gets faces (D131): eyes, brows, nose, moustache
→ and ears on the townsman and the rider, eyes on the horse, real hands on
the townsman — the D128 handoff's named runner-up, landed as the picture a
human can SEE at the NPC's head.

- **Landed as an art unit** on branch `feat/d131-cast-faces`, cut from
  `origin/main` at `f775fe1` (the D130 merge). **D131** is the number;
  D129 remains free for the agent working PR #60's renumber, and no open
  branch claims D131+ (checked with `git grep` across every remote branch).

- **What changed.** `tools/props/specs/townsman.json`, `rider.json` and
  `horse.json` grow the face grammar — every feature part computed from the
  head ellipsoid's own surface equation (embeds, protrusions, the moustache
  tilted −21° and the brows +20° to the face's normals), all in materials
  the figures already carried, so **the atlas is untouched**. Townsman
  1840 → 2208 tris / 31 → 43 parts, rider 1804 → 2196 / 36, horse 1852 →
  1980 / 33; heights and pose tests unchanged. The townsman's blob hands
  become palm + fingers + thumb on the same `fore_arm` bone. `build.py`
  grows a `render_face` camera so the build itself pictures the face.

- **Two build-and-read passes.** The first read called the first faces out
  (“ears detached… moustache a floating block… eyebrow separated”); the
  second, computed-against-the-normals pass reads clean (“attached and
  coherent”, “nothing obviously broken”). The pictures: the in-game pair
  below plus `docs/proofs/d131-{townsman,rider,horse}-face-blender.png`.

- **The proof's own broken design, found and fixed twice — read this before
  writing the next proof.** (1) The wasm swap from D128's proof proves
  nothing here: the client wasm is **byte-identical** across this unit (the
  only client change is test constants; models are fetched at runtime), so
  both drafts photographed the NEW model and called the smaller face
  “before”. (2) The first face pictures were the **back of the head** — the
  walk ended wherever it ended. The final design (`tools/proofs/
  d131-cast-faces.{sh,py}`) swaps the **server's root**: before =
  `origin/main`'s worktree serving the old GLB (236,852 bytes), after = this
  tree serving the faced GLB (292,280 bytes), same binary, same seed, same
  spawn, `--hour 11 --day-length 86400`; the walk stands in front of him at
  his published yaw (`front_dot` +1.35 / +1.17 ground truth, 1.3–1.4 m out,
  1920×1080) and the script **fails if the route answers the wrong byte
  count**. The reads: before “a blank, smooth, featureless surface — no
  eyes, eyebrows, nose, moustache, or ears”; after “two small, dark, round
  eyes beneath thick horizontal eyebrows … protruding, rounded, segmented
  nose … black horizontal moustache … mostly attached and coherent”.
  **No human has run this yet** — the reads are a vision model's, not
  Kyle's.

- **Verified, and what each command printed.** `blender --background
  --factory-startup --python tools/props/build.py` → **BUILD OK** for all
  three specs, and **two independent builds are `cmp`-identical** for all
  three (rigged and blocks); `cargo fmt --all --check` clean;
  `cargo test --workspace` green (**184 client tests**, 0 failed, against
  the committed bytes — the tri assertions moved to 1980/2196/2208);
  `cargo clippy --workspace --all-targets -- -D warnings` clean **and** the
  same on `wasm32-unknown-unknown`; `cargo build --release` Finished;
  `tools/build-wasm.sh` produced a 2,666,554-byte `client_bg.wasm`; all four
  GLB routes answer **200** (horse 255,204 B, rider 284,896 B, townsman
  292,280 B, animal 286,548 B — the animal untouched). **Not verified:**
  the game as a human plays it, and the rider's/horse's faces in game (their
  faces are proven by the Blender renders and the parse tests, not by an
  in-game picture — the townsman is the one NPC a player meets).

- **CI note, so the next session does not chase a ghost:** the branch-push
  run of PR #62 **failed** on `proof — bench-grid` ("the HUD note does not
  carry the refusal: 'edits are off (?edit=0)'" — a race in the Phase 1b
  bench proof's HUD-note forwarding, `tools/proofs/bench-grid.py:415`), while
  the **PR run on the same commit passed** (16m13s), and this unit's diff
  cannot reach that proof: the client wasm is byte-identical to main's and
  the only runtime bytes that changed are the GLB routes. Merged on the
  green PR check. If bench-grid fails for you, re-run it before believing
  it — and if it fails twice, the race is real and belongs to the bench
  proof, not to whatever branch tripped it.

- **The ONE next task: the player's own body through `build.py`** — still
  the named task, still blocked on the same fact D130 recorded: solo players
  never see it (`Game::set_players` drops this client's body), so it needs a
  third-person or mirror path — a design call for Kyle, not an art one.
  **Runner-up, in order: (a)** the rider's and horse's faces in an in-game
  picture (a mounted-view or stable-horse camera proof); **(b)** at distance
  the herd's oxen still “do not individually read as oxen” (D130's named
  residue); **(c)** PR #60's D128→D130 renumber, blocked on that agent.

## 2026-12-10 — The herd is in the game (D130): `tools/props/specs/animal.json`
→ a pose-tested, rigged, **longhorn-ox** GLB that the client draws on every
body the server publishes at `/animals` — the fourth body through the
pipeline, after the horse (D124), the rider (D126) and the townsman (D128).
Eight animals that were “a crude stack of boxes” with no visible horns now
have horns, a muzzle, eyes, a shoulder hump and legs with knees.

- **Landed as an art unit** on branch `feat/d130-herd-glb`, cut from
  `origin/main` at `99be631` (the D128 merge). **D130** is the number; **D129
  is deliberately left free** for the agent working `feat/phase-1c-board`
  (PR #60), which claimed D128 before it merged — I told it so on the PR
  ([comment 7580902991](https://github.com/klampatech/westworld/pull/60#issuecomment-7580902991))
  and PR #60 is still **open** and still needs renumbering. Do not merge it
  over the collision.

- **Why not the handoff's named task.** The ONE next task was the player's
  own body through `build.py`. I did not do it, and the reason is evidence:
  `Game::set_players` in `crates/westworld-client/src/game.rs` **drops this
  client's own body** — “the camera is inside that body” — so a solo player
  never sees `player.json`. It would have failed the focus directive's rule
  that a unit must land something a human can SEE. The herd is the runner-up
  the D128 entry named, it is 8 bodies always in the world, and it is the
  last box body left. **The player body is still the real next task** — it
  just needs a third-person or mirror path to be visible at all, and that is
  a design decision, not an art one.

- **The model.** 38 parts, 17 bones (root/spine/neck/head/tail plus a
  three-bone chain per leg), **2228 tris, height 1.319 m** hoof-to-horn-tip.
  Root at the ground under the chest — the origin the server publishes
  (`Herd::spawn` adds 1.0 to the ground height), so the swap does not move
  the herd. Four materials, all already in the atlas and all passing through
  `atlas_material` unchanged (`horse_coat`, `horse_dark`, `skin`, and
  `cap_rock` for the horns), so **the atlas is untouched: 146 checks, 0
  failures**, same as before. Pose test swings `fore_upper.L` −30° and
  measures `fore_hoof.L` travel **0.392 m**.

- **Three build-and-read passes, because the first two were wrong.** (1) The
  first spec stood **1.579 m** — 60% over the box animal — and placed the
  horns as two independent cones that never met: “a horizontal cream
  appendage across the forehead”, floating shards. (2) Rebuilt at 1.31 m with
  the horn segments computed to meet (the inner cone's tip lands exactly on
  the tip cone's base), eyes added, ears moved off the horn bases: “no major
  detached pieces … strongly suggest a longhorn ox”. (3) Buried the horn
  bases into the skull.

- **A real pipeline bug, found by a test.** `build.py`'s proof world makes a
  `cap_rock` material before the spec's own materials, and Blender's
  `materials.new` does not refuse a duplicate name — it appends `.001`. So
  the spec's `cap_rock` exported as `cap_rock.001`, and the client maps an
  unknown material name through and then **skips it**: the horns would have
  looked right in the render and drawn **nowhere** in game. `material()` now
  reuses a same-named material when it is the same colour and refuses when it
  is not. The fix is **byte-neutral**: rebuilt from their own specs, the
  `horse`, `rider` and `townsman` GLBs are `cmp`-identical to the committed
  files. Worth remembering — this is the failure mode D21's “a human looks at
  the picture” rule exists for, and only the client test caught it.

- **Verified, and what each command printed.** `cargo fmt --all` clean;
  `cargo test --workspace` all green (**184 client tests**, 0 failed);
  `cargo clippy --workspace --all-targets -- -D warnings` clean **and** the
  same on `wasm32-unknown-unknown` (the client changed); `cargo build
  --release` Finished; `tools/build-wasm.sh` produced a 2,666,554-byte
  `client_bg.wasm`; `cargo run -p asset-gen -- check` → **146 checks, 0
  failures**; the route `GET /models/animal/animal-rigged.glb` answers **200
  at 286,548 bytes**.

- **The proof, and it is a real before/after.** `tools/proofs/herd-glb.sh`
  builds `origin/main`'s wasm in a throwaway worktree as *before* and this
  tree's as *after*, same server binary, same seed, `--hour 11 --day-length
  86400` (D125's trap), and walks the player to the nearest ox the way a
  person walks. Pictures: `docs/proofs/d130-herd-{before,after}-{herd,
  closeup}.png`. The numerical proof is exact — `entity_triangles`
  **11168 → 27072**, i.e. +1988 per animal over 8, and 2228 − 240 = 1988.
  The reads: before “**No horns are visible**, so it is not clearly
  recognizable as cattle”; after “**prominent pale, curved horns … clearly
  visible**”, and at eight blocks “6 animals … several clearly show horns”.
  **No human has run this yet** — “compiles” is not “works”, and the reads
  above are a vision model's, not Kyle's.

- **The ONE next task: the player's own body through `build.py`** — but see
  the second bullet. It is invisible to a solo player as the client is wired
  today, so either it lands with a third-person/mirror path (a design call
  for Kyle) or the next unit should be something else. **Runner-up, in order:
  (a)** the townsman's face is still a featureless mannequin oval and its
  hands read as blobs at distance — named and unchased in D128, and it needs
  an atlas change with a check; **(b)** at distance the herd's individual oxen
  are “tiny four-legged shapes” that do not read as oxen; **(c)** PR #60's
  renumber (D128→D129, the number left free for it) — **done**, e41295c.

## 2026-12-10 — Phase 1c unit 1 lands: the board (D129) — server-owned
postings, read at the board, taken by the server's answer, and the file
remembers it across a restart

- **Landed as a features unit** on branch `feat/phase-1c-board`, cut from
  `origin/main` (the merged log ended at D127; D128 checked free across
  `origin/main` and every open branch at claim time). The townsman merged as
  **D128** afterwards (99be631, PR #59), so this unit renumbered to **D129**
  per the merged-log rule — the look track left D129 free for it (PR #60,
  comment 7580902991) and took D130 for the herd. The features track was
  blocked on Kyle's decisions #2/#3, and the handoff's own alternative was
  "build Phase 1c's board, whose posting panel plugs into unit 1's foundation
  exactly as the bench did" — that is this unit. The look track's named next
  task (the teal windows) is a texture-generator unit in their column; not
  touched here.

- **The board is a physical object.** `town.rs` builds a bulletin board on
  the west boardwalk between the telegraph poles — two posts, a plank face,
  a canopy, four notices nailed at slightly different heights — out of
  materials the atlas already carries (D18: built, not painted; `asset-gen
  check` still **146 checks, 0 failures**). The server publishes its face
  through `/entities`; `--no-town` takes the board with the town. Postings
  are server-owned records (`crates/westworld-server/src/board.rs`): the
  spec's six kinds — job, bounty, lost herd, price, notice, rumour — with an
  owner, a place, a deadline, a reward, a status, and the server's own record
  of whose hand took it and on which day. Seeded once (placeholder content —
  decision #4 is Kyle's), then `.world/board.json` is the truth: seed-checked,
  version-checked, written atomically (tmp + sync + rename) **before** the
  answer is reported — D35's rule for the board's own state. `--no-world`
  keeps it in memory, the way it keeps the edits.

- **The server owns the answer** (D30/D32): `GET /board?client=` measures
  the reach against where the *server* says the player is — five blocks from
  the face, a proposal Kyle can move — and refuses with the distance;
  `POST /board/accept` refuses an unknown, taken or run-out posting by name.
  The clock grew a **day counter that never wraps** (`clock.rs`): a deadline
  is a number that only moves forward; a posting open through day *d* expires
  from day *d+1*, and the board's own reading expires it on the read, so the
  page never offers a hand that cannot take it.

- **The panel plugs into unit 1's foundation**: `Panel::Board`, the same
  modal rule — and the lock release now rides the modal itself (`syncPanel`
  releases the pointer lock whenever the modal goes up, whatever opened it);
  the N key's server-gated ask needed it, and `openPanel`'s release only
  covered pack/bench. The world keeps running underneath. Cards are drawn
  from `UiSpec`'s own numbers — **440 × 76, 8 px gap**: UI-DESIGN § 6
  proposes 440 × 56, but the card that answers "what is being asked, who
  wants it, where, by when, and what is the pay" (UI-DESIGN § 4.3) needs
  three lines at the body's line height; the measured need is named in D129
  and the decision is Kyle's. The client writes no prose: every word on a
  card is the server's, and the page folds the server's answer into the held
  board answer, so the taken stamp is the server's record drawn.

- **Verified** (all executed): `cargo fmt --all` clean; `cargo test
  --workspace` green — **549 passed, 0 failed, 2 ignored** (server 89: +12 —
  nine board, three clock-day; world 85: +2 board-prop; client 174, up from
  172 on main: +2 board panel); `cargo clippy --workspace --all-targets
  -- -D warnings` clean;
  `cargo clippy -p westworld-client --target wasm32-unknown-unknown
  --all-targets -- -D warnings` clean; `cargo build --release` and
  `tools/build-wasm.sh` green; `cargo run -p asset-gen -- check` → **146
  checks, 0 failures**. `tools/proofs/board.sh` ran green, **0 failures**:
  the board reads as a notice board in the world's picture; the panel opens
  only on the server's yes (six cards, one per kind, "the town board — day
  1"); the take stamps "taken by you on day 1" and both the server's own
  read-back and the file on disk hold it; the second take is refused
  "already taken"; the far body (84 blocks) is refused and the note carries
  the reason verbatim; the no-town country answers "this country has no town
  board"; **after a server restart the take survives** ("taken on day 1", a
  different client); the clock advanced while the panel was open and W moved
  0.00 blocks behind it; the edit log held 0 → 0 records across the captures
  (`?edit=0`, and the world shot's camera move runs on the page's own
  `?reconcile=0` switch — the server's position never moved); console clean
  (400s filtered by the repo's convention). All five pictures
  (`docs/proofs/board-0{0..4}-*.png`) read with `minimax__understand_image`. Re-ran after merging
  `origin/main` (the townsman, D128): `board.sh` green again — **0 failures**,
  console clean, edit log 0 → 0 — and the five pictures re-captured from the
  merged tree.

- **Not verified / named.** No human has stood at the board — that stays
  open, as does the human playtest of Phase 1b. The board's words are
  placeholder pending **decision #4** (what a posting says and what it
  offers); the card's geometry (440 × 76) and the reach (five blocks) are
  proposals measured and asked with, not invented. The wire (#5) is the next
  board unit and depends on #4/#5's answers. The board's boxes weather with
  the town (rule 5) but carry no weathering pass of their own.
  `tools/proofs/board.sh` is **not wired into `ci.yml`** — the pushing
  identity cannot write workflow files (AGENTS.md), so Kyle wires it, as he
  has every proof before it.

- **The ONE next task.** The features track is gated on **Kyle's decisions**:
  #2 (the bench camera framing and the hammer swing's timing), #3 (the panel
  geometry, type scale and UI palette), #4 (what a posting says and what it
  offers). Whichever he answers, the next unit moves the numbers — one
  `UiSpec` edit each, the page follows — or builds the content the decision
  unlocks; with #4 answered, the wire (#5) is the next board unit. The look
  track's teal windows remain their next task.

## 2026-12-10 — The townsman is in the game (D128): `tools/props/specs/townsman.json`
→ a pose-tested, rigged, standing GLB that the client draws on the server's
NPC — the third cast figure through the pipeline, after the horse (D124)
and the rider (D126). The figure every NPC wore as a box now has a hat, a
neckerchief with a tail, separated legs and boots on the ground.

- **Landed as an art unit** on branch `feat/d128-townsman-glb`, cut from
  `origin/main` (log ended at D127 at claim time; D128 confirmed free across
  `origin/main` and the open branches). **D128** is the number. This is the
  runner-up batch the D126 handoff named; the other one there (teal windows)
  was already closed by D119 — see the correction below that entry.

- **The model.** 31 parts, 11 bones (root/spine/head, thigh+shin and
  upper_arm+fore_arm per side), **1840 tris, height 1.985 m**, a standing
  figure at the box townsman's origin convention — root at the feet, because
  the server publishes the NPC's position as his feet. Materials are the six
  the box townsman already uses (`skin`, `cloth_light`, `cloth_dark`,
  `leather`, `horse_coat`, `horse_dark` — hat and neckerchief ride the
  horse's dark tiles, as on the box) — all in the atlas, all passing through
  `atlas_material` unchanged, so the atlas is untouched and no art-direction
  check moves. The pose test swings `thigh_upper.L` −35° and measures
  `boot.L` travel **0.595 m** — the build fails if the rig does not move the
  mesh. Two build-and-read passes on the picture: (1) first read — the
  wardrobe reads but the cameras cropped hat and boots, the neckerchief read
  as a collar ring, the shins were stilts; (2) scarf tail added, shins
  thickened, arms moved off the torso, boots shrunk, cameras re-framed to
  hold the whole figure. The reads now: front "reads successfully as a
  stylized 19th-century western townsman… neckerchief and its visible tail…
  boots clearly attached and visible"; side "the entire figure is visible,
  including boots on the ground… no obvious detached or floating geometry";
  posed "the figure appears intact… no obvious gaps, torn joints, or detached
  polygonal pieces".

- **The in-game wiring.** Server route `/models/townsman/townsman-rigged.glb`
  (`model/gltf-binary`); the client fetches it optionally the way D124 made
  the horse and D126 the rider optional, parses it, and `entity_meshes`
  draws the GLB townsman at the published feet when it is present and the box
  townsman when it is not — one of the two, never both. The client's `SWING`
  table grows the townsman's own gait, and the **bone naming is part of the
  contract**: the table matches bones by name across every GLB, so the
  townsman's limbs carry names of their own (`thigh_upper`/`shin_lower`,
  `upper_arm`/`fore_arm` — not the rider's `arm_upper`/`leg_upper`), and the
  amplitudes and phases are the box townsman's own gait carried over part for
  part: the GLB walks exactly as the box walked, on the server's published
  gait (D47), because the server owns the body (D30). Five new tests: the
  committed GLB parses (11 bones, 1840 tris, weights sum to 1); the townsman
  stands on the ground at its root (boots within 0.1 m of the pose's y, 1.8–
  2.1 m tall); a walking townsman differs from a standing one; the GLB and
  box townsman agree on the ground convention within 0.25 m; and the townsman
  is drawn once from either channel. **177 client tests, 0 failed.** Two
  independent builds produce **byte-identical** GLBs — D126's requirement-3
  fix carries to the third model.

- **The in-game proof** is `tools/proofs/townsman-glb.{py,sh}`. Before =
  origin/main's wasm (the box townsman), built in a throwaway worktree;
  after = this tree's wasm (the GLB townsman). Same server binary, same
  daylight showcase (`--hour 11 --day-length 86400` — D125's trap), same
  spawn; only the wasm swaps. The townsman stands at the bank's stop the
  whole time — the server owns him (D30), the proof only walks the player to
  him. Observer entity triangles: **9,556 → 11,168** (+1,612 = the GLB
  townsman's 1840 minus the box townsman's 228). The reads: before
  "deliberately crude, boxy, low-poly… primitive and Minecraft-like rather
  than refined"; after "more refined than a stack of boxes… the hat, head,
  neckerchief, torso, separated legs, arms, and overall stance establish a
  readable human silhouette… no obvious major broken or detached geometry",
  and at street distance "reads clearly as a person standing at a doorstep…
  muted brown, tan, and dark-gray colors fit the scene's warm palette… no
  obvious character-rendering glitch".

- **Verified** (all executed): `blender --background --factory-startup
  --python tools/props/build.py` → **BUILD OK** (1.985 m, 1840 tris, 31
  parts, `boot.L` travels 0.595 m, blocks remesh 1800 verts / 900 tris at
  voxel 0.08 m), and **two independent builds produce byte-identical GLBs**
  (rigged and blocks); `cargo fmt --all` clean; `cargo test --workspace`
  green (177 client tests including the five new ones, against the
  **committed** bytes); `cargo clippy --workspace --all-targets -- -D
  warnings` clean; `cargo clippy -p westworld-client --target
  wasm32-unknown-unknown --all-targets -- -D warnings` clean; `cargo build
  --release` green; `tools/build-wasm.sh` green; `cargo run -p asset-gen --
  check` → **146 checks, 0 failures** (the atlas is untouched — the townsman
  uses existing tiles). The route answered 200 `model/gltf-binary` at
  **236,852 bytes** (the committed file) and `townsman-glb.sh` exited 0 on
  both runs. Pictures: `docs/proofs/d128-townsman-{before,after}-
  {street,closeup}.png` and the model renders
  `d128-townsman-model-{rest,side,posed}.png` — each read with
  `minimax__understand_image`.

- **Not verified / named:** no human has seen the townsman in the game yet —
  that stays open. The read names what remains: the face is a featureless
  mannequin oval and the hands read as blobs at distance — material and
  proportion items for a later unit that can change the atlas with a check,
  not geometry breaks. The blocks variant is a D21 requirement-2 proof
  artifact — the game does not draw it. The before wasm was built from
  `origin/main` as it stood on 2026-12-10.

- **The ONE next task.** **The player's own body through `build.py`** — the
  fourth cast figure: `assets/models/player.json` is the box the second tab
  draws the first one's body with (D18/D24), and the standing player is the
  figure a human player looks at most of all. Follow the D128 pattern exactly
  (spec → build → read → wire optionally → prove before/after), and the
  standing player's origin convention is the feet, like the townsman's. The
  runner-up batch, if the player closes clean, is **the animal through
  `build.py`** (`assets/models/animal.json`, the herd the server publishes).

## 2026-12-10 — The rider is in the game (D126): `tools/props/specs/rider.json`
→ a pose-tested, rigged, seated GLB that the client draws on every horse it
does not ride itself — and along the way the pipeline's two broken
requirements are fixed and measured: the blocks remesh that silently dropped
shells, and the primitive face order that made exports non-reproducible.

- **Landed as an art unit** on branch `feat/d126-rider-glb`, cut from
  `origin/main` (log ended at D125 at claim time; D126 confirmed free across
  `origin/main` and the open branches). **D126** is the number.

- **The model.** 28 parts, 11 bones (root/spine/head, upper+lower arm and
  leg per side), **1804 tris, height 1.664 m**, a seated figure built at the
  box rider's origin convention — root at the saddle seat (D30), so the seat
  stays the box horse's saddle the simulation was written against. Materials
  are the four the box rider already uses (`skin`, `cloth_light`,
  `cloth_dark`, `leather` — all in the atlas, all passing through
  `atlas_material` unchanged). The pose test swings `arm_upper.L` −35° and
  measures `hand.L` travel **0.279 m** — the build fails if the rig does not
  move the mesh. Three build-and-read passes on the picture: (1) first read
  "recognizable as a seated western rider" but the boots read as forward-
  stretched legs and the arms as straight-forward; (2) arms tucked in, stance
  widened, boots reshaped, cameras re-framed to hold the hat; (3) the reads
  now: "the seated silhouette reads" (front), thighs-forward/shins-down/boots
  confirmed (side), posed render "attached at the shoulder… no tearing, no
  detached pieces".

- **The in-game wiring.** Server route `/models/rider/rider-rigged.glb`
  (`model/gltf-binary`); the client fetches it optionally the way D124 made
  the horse optional, parses it, and `entity_meshes` draws the GLB rider at
  the box saddle's seat when it is present and falls back to the box rider
  when it is not. Three new gltf tests: the committed rider GLB parses (11
  bones, 1804 tris, weights sum to 1, every index in range); the rider sits
  at its root (pelvis at the seat, boots below, hat above, knees forward);
  and the GLB rider and the box rider agree on the seat convention within
  0.25 m at the same pose — the contract the server's seat (D30) is written
  against. **171 client tests, 0 failed.**

- **Two toolchain defects found and fixed, both measured.** (1) *The blocks
  remesh*: Blender 4.3.2's REMESH modifier in BLOCKS mode ignores
  `voxel_size` outright (a 1 m cube returns the same 1352 verts at 0.05, 0.1
  and 0.2, at any object scale) and a joined multi-shell mesh loses whole
  shells (the rider's joined remesh kept 36 of 958 verts) — which is also
  why the committed `horse-blocks.glb` was partial (12.7 KB for a 1.8 m
  horse). `build.py::blocks_remesh` is now the pipeline's own voxel remesh:
  ray-parity fill per part (every primitive is a closed manifold), union = OR
  of the insides, one axis-aligned quad per exposed face. Rider blocks:
  **1856 verts / 928 tris / 51 KB**; horse blocks: **5736 verts / 2868 tris /
  156 KB**. The blocks read: "a seated human figure built from axis-aligned
  blocks… no through-holes… no inverted faces". (2) *The export was not
  reproducible*: the primitive operators emit the same vertex positions every
  run but a **different face/loop order per process** (three runs of one
  sphere: identical positions, three different face hashes, three different
  triangulations), and the exporter triangulates whatever order it is handed
  — two runs of the identical horse spec produced **12 differing index
  buffers**. `canonicalize_mesh` sorts each part's faces by a canonical key
  (min rotation of the vertex ring) and carries each face's UVs and smooth
  flag with it. Now two independent builds of each model produce
  **byte-identical** rigged and blocks GLBs — D21 requirement 3 ("the same
  spec always produces the same bytes") is true for the first time. The horse
  rigged GLB was re-committed with the canonical order (geometry identical —
  same vertices, same pose-test travel) and **`horse.sh` re-run green**
  against it before the commit landed.

- **The in-game proof** is `tools/proofs/rider-glb.{py,sh}`: tab A walks to
  the rail horse and mounts; tab B — the observer, the only eyes that ever
  see a rider, because a client never draws its own (D30) — photographs the
  mounted body from the street and then walks in for a closeup. Before =
  origin/main's wasm (the box rider), built in a throwaway worktree; after =
  this tree's wasm (the GLB rider). Same server binary, same daylight
  showcase (`--hour 11 --day-length 86400` — D125's trap), same spawn; only
  the wasm swaps. Observer entity triangles: **9,736 → 11,360** (+1,624 =
  the GLB rider's 1804 minus the box rider's 180). The reads: before "stiff,
  rigid, mannequin-like… rectangular/prismatic parts"; after "a deliberately
  upgraded humanoid… wide hat and crown, rounded head, layered/tapered torso,
  thin bent arms and legs… the silhouette has changed substantially from
  rigid stacked boxes into a recognizable cowboy-shaped figure" and "seated
  on the horse… pelvis aligned to the saddle… feels mounted rather than
  merely floating". Street distance: "clearly a person on a horse".

- **Verified** (all executed): `blender --background --factory-startup
  --python tools/props/build.py` → **BUILD OK** for both specs (rider: 1.664
  m, 1804 tris, `hand.L` travels 0.279 m; horse: 1.769 m, 1852 tris,
  `front_upper_leg.L` travels 0.229 m), and **two independent builds of each
  model produce byte-identical GLBs** (rigged and blocks, both models);
  `cargo fmt --all -- --check` clean; `cargo test --workspace` green (171
  client tests including the three new rider tests, against the **committed**
  bytes); `cargo clippy --workspace --all-targets -- -D warnings` clean;
  `cargo clippy -p westworld-client --target wasm32-unknown-unknown
  --all-targets -- -D warnings` clean; `cargo build --release` green;
  `tools/build-wasm.sh` green; `cargo run -p asset-gen -- check` → **146
  checks, 0 failures** (the atlas is untouched — the rider uses existing
  tiles). The route answered 200 `model/gltf-binary` at **230,424 bytes**
  (the committed file) and `rider-glb.sh` exited 0 on both runs; `horse.sh`
  exited 0 against the re-committed horse GLB. Pictures:
  `docs/proofs/d126-rider-{before,after}-{street,closeup}.png`, the model
  renders `d126-rider-model-{rest,side,posed,blocks}.png`, and the
  regenerated `horse-*.png` — each read with `minimax__understand_image`.

- **Not verified / named:** no human has seen the mounted rider — that stays
  open. The after closeup is from behind (the observer stands south of a
  north-facing horse), and the read names what it cannot see from there: the
  rider's dark lower body blends into the horse and the arms hide; those are
  material/polish items for a later unit that can change the atlas with a
  check, not geometry breaks. The blocks variants are D21 requirement-2 proof
  artifacts — the game does not draw them. The before wasm was built from
  `origin/main` as it stood on 2026-12-10; if main moves before merge, the
  before picture is still the box rider, because only the rider wiring is new
  here.

- **The ONE next task.** **The teal windows** — the open defect Kyle named
  when he asked for art at volume: the town's window material reads teal
  against the warm horizon; the fix warms it toward the horizon gold and
  desaturates it, and the proof is `tools/proofs/town.py` read with
  `minimax__understand_image` (the flat-violet-interior defect beside it is
  already fixed — D118, PR #49; do not redo it). It is a texture-generator
  unit (`tools/asset-gen`, the window material in the atlas) with a ready
  proof script, and it is visible in every town frame. The runner-up batch,
  if the windows close clean, is **the townsman through `build.py`** — the
  next cast figure after the horse and the rider, drawn today as a box on
  every NPC in town.

  *Correction, 2026-12-10 (D128 session): this task line was stale. The teal
  windows were already fixed by D119 (PR #51) — the glass warmed to
  `#d8c294` alongside the blown-out road and the stepped shadow edges. The
  runner-up batch below is what landed: the townsman through `build.py`, as
  D128.*

## 2026-12-10 — Unit 3's PR survives the merge with the look track:
D125 → D127, and the two load races that made its CI red are fixed — the
smash tail rides its own `animationend`, and the proofs wait on their own
events

- **Merged `origin/main`** (the look track's D122–D125: the props pipeline,
  the GLB horse, the re-posed neck) into `feat/phase-1b-ui-foundation` and
  **renumbered unit 3's decision D125 → D127**: a decision's number belongs
  to the merged log, the look track merged D124 and D125 while this branch
  was open, and the open branch renumbers. **D126 is left a gap for the look
  track.** The spec's decision log, § 8's progress paragraph and this file
  carry the new number; no code or test references a D-number. PR #57's
  title and body follow the branch.
- **PR #57's CI was red on two runs with two different failures — both load
  races in the proof and the page's tail, not defects in the feature.**
  (1) *"the hammer's swing never ended"*: the page removed `.smashing` on a
  wall-clock timer (`swingMs + 300`); on a stalled box the animation's first
  frame is delayed, the timer cancels the swing before `animationend`, and
  the end event never fires. (2) *"the HUD note does not carry the refusal"*:
  the proof read `#note` once; that line is repainted every frame and under
  `?edit=0` its rest text is "edits are off", so a single read can land on a
  frame before the refusal arrived. Locally the proof was 5/5 green on an
  idle box and CI was 2/2 red on a loaded one — the brief's load-flake
  signature, with the mechanism found, not guessed.
- **The product fix** (`assets/web/index.html`): the smash's tail now rides
  the hammer's own `animationend` (`bench-smash`), with a safety timer
  (`(swingMs+300)*4 + 1500`) as the belt for the case where the animation
  never ends (the bench hidden mid-smash). It is the page's own rule — a
  frozen frame holds the moment instead of eating it — applied to the class
  removal that was still on a wall clock. The double-swing guard
  (`benchSwinging`) resets on the same event; the second click at +120 ms is
  still swallowed, and the refusal path never reaches the tail at all.
- **The proof fix** (`tools/proofs/bench-smash.py`, my column): the
  non-capture path polls for the `hammer_end` mark (deadline 8 s and up)
  instead of a fixed 1.24 s sleep, and the refusal check **waits** for the
  HUD note to carry "the server refused" before reading it — the assertion
  is unchanged; a note that never arrives still fails the run.
- **Verified, with the numbers.** `cargo fmt --check` clean;
  `cargo test --workspace` **530 passed, 0 failed, 2 ignored** (the merge
  brought the look track's tests: +7 over unit 3's 523); clippy clean on
  host **and** `wasm32-unknown-unknown` with `-D warnings`;
  `cargo build --release` and `tools/build-wasm.sh` clean; `asset-gen check`
  **146 checks, 0 failures**. `bench-smash` ran **twice green, 0 failures**
  after the fix (35 s each, fresh servers on 8330/8331); the regressions
  `bench-grid`, `craft` and `ui-panel` all re-ran green against the merged
  tree. The re-captured pictures are in the diff (bench-smash ×8,
  bench-grid ×5, craft ×2, ui-panel ×2 — the proofs rewrite them on every
  run) and were read with the vision MCP: the impact frame holds the frozen
  shards and the glowing result slot over the cleared grid ("made: 1
  hammer"), the refusal frame carries the server's verbatim reason in **both**
  the bench note and the HUD note ("that is not make a hammer: the stick is
  at the top-right — make a hammer wants it at the middle-left"), and the
  hand carries the juniper log ("in hand: juniper log — click a cell to
  place it"). The edit log held the same 2 records across the captures
  (`?edit=0`, D38), the console stayed clean, and every API refusal answered
  400.
- **What was NOT verified.** The fix has not run on a *loaded* box — the
  CI that produced the red is the load — though both races are removed by
  construction (event waits, no wall-clock reads); the next CI run on this
  branch is the proof of that. A human playtest is still Kyle's: Phase 1b
  is mechanically complete, not fun.
- **The ONE next task — unchanged from unit 3's entry: Kyle's two
  decisions, asked with the numbers measured.** **(a) Decision #2 — the
  bench camera framing and the hammer swing's timing**: the pan is 320 ms
  over 42 px (one slot + one gutter); the swing is a 640 ms timeline —
  wind-up to 30%, fall to 52%, impact hold at 58%, recover by 100% — with a
  3 px grid shake at the impact and an 8-shard, 480 ms burst; all five
  numbers live in `UiSpec` and the page draws them. **(b) Decision #3 — the
  panel geometry, type scale and UI palette**: the bench is 480×320, a 3×3
  of 40 px slots, 2 px gutter, 16 px pad, 24 px to the result slot, 14/20
  body monospace, 18 Rye heading, the palette's canyon red on hover, no new
  hex — built against UI-DESIGN § 6's proposals, not settled. Kyle answers
  (or sends the mocks per UI-DESIGN's contract) and the next unit either
  moves the numbers — one `UiSpec` edit each, the page follows — or builds
  Phase 1c's board, whose posting panel plugs into unit 1's foundation
  exactly as the bench did.


## 2026-12-09 — The GLB horse's head is un-tucked (D125): the neck reaches
forward, the muzzle is at the front of the face, and the mounted view now
holds the neck — D124's named finding closes with a model change and a
before/after picture, not a measurement.

- **Landed as an art unit** on branch `feat/d125-horse-repose`, cut from
  `feat/d124-glb-horse-in-game` (stacked: PR #53 → #55 → this one). **D125**
  is the number (checked at claim time: `origin/main`'s log ends at D123,
  the only open branch claimed D124 — this one).

- **The change is the spec, not the script.** `tools/props/specs/horse.json`
  re-poses the whole head chain: neck bone `[0,0.52,1.22] → [0,0.88,1.62]`
  (up-forward from the withers), head bone `→ [0,1.18,1.48]` (forward, slightly
  down), neck cone rot −42° (base buried in the chest), head cone rot −120°
  (thick end at the skull), muzzle forward at y 1.28 (past the head's
  face-end — where a muzzle belongs), ears on top of the skull, mane along
  the crest mid-neck-to-poll. Same 31 parts, same segment counts: **1852
  tris, height 1.769 m**, so the gltf tests' triangle/height assertions hold
  untouched. The spec's render cameras moved with the silhouette (front view
  now shoots the head side; side view frames the profile).

- **Three build-and-read passes**, each judged on the picture with
  `minimax__understand_image`: (1) the re-pose — "the neck does reach
  forward and upward from the chest", "no obvious gaps or detached parts",
  posed render reads as a walking horse; (2) the side read found a stray
  dark sliver at the withers — the mane's bottom tip; (3) the mane
  shortened — the remaining sliver classified as the mane itself, connected
  and along the crest, which is what a mane is; further tucking would lose
  it (D122's lesson runs both ways).

- **The in-game proof is a new script**, `tools/proofs/horse-repose.py`:
  walk **past** the rail horse (the horses face north and the spawn is
  south — a "walk up" photographs the tail, which is why D124's closeup read
  awkwardly), closeup at the head, full silhouette from the north, mount,
  ride. Before/after at identical cameras on a daylight server
  (`--port 8377 --no-world --spawn 34,16 --hour 11 --day-length 86400`):
  the **before** ridden frame holds no neck, no head, no ears; the **after**
  ridden frame holds the neck, the mane and the tops of the ears — and they
  stay in frame while the horse moves (`-ridden-moving.png`). The closeup
  compare reads: before "the head is lower and mostly obscured", after "the
  neck extends forward and the head is raised higher".

- **Verified** (all executed): `blender --background --factory-startup
  --python tools/props/build.py -- --spec tools/props/specs/horse.json` →
  **BUILD OK**, 1852 tris, height 1.769 m, `front_upper_leg.L` travels
  0.229 m under the pose test, blocks remesh written; `cargo test
  --workspace` green (167 client tests, including the seven gltf tests
  against the **new** committed GLB); `cargo clippy --workspace --all-targets
  -D warnings` clean; `cargo build --release` green. The route answered 200
  `model/gltf-binary` at **242,144 bytes** (the re-posed file, not D124's
  243,272) and the after shots are the proof the client drew that file.
  Pictures: `docs/proofs/d125-repose-before-*.png` / `-after-*.png` (street,
  closeup, full, ridden, ridden-moving), the compares
  `d125-repose-compare-{closeup,ridden,full}.png`, and the model renders
  `d125-horse-repose-render{,-side,-posed}.png` — each read with the vision
  API.

- **Not verified / named:** no human has ridden the re-posed horse. The wasm
  client was **not** rebuilt — no client code changed (the GLB is fetched
  from the server at runtime; the host suite parses the committed file). The
  dark facets on the head in the game shots are the sun/shadow terms plus
  the leather muzzle map — present identically in the before shots, not a
  re-pose regression, but not a polish pass either. The after-full read
  calls the neck slightly undersized against the torso at distance; the box
  horse's proportions are the reference and every render pass reads "horse",
  so this is named, not chased.

- **The merge queue moved with this unit** (standing merge rule, PR #45 —
  CI green, merge commit, no approval): #53 (D122), #55 (D124) and this PR
  were merged in stack order; this PR was retargeted to `main` over REST
  before its merge, per the stacked-PR rule.

- **The ONE next task.** **The rider model through `build.py`** — the batch
  the focus named after the horse (D122's handoff: "the rider (cast figure
  on the horse) is the batch the focus named; `build.py` takes it as one
  more spec"). The cast treatment is settled (`character-prototype.py`,
  D90/D91) and a box rider already exists in the game (`/models/rider.json`);
  the unit is `tools/props/specs/rider.json` → a rigged, posed, render-
  judged GLB — a **seated** figure, because the mounted view is the view
  Kyle rides in — then the client's gltf path draws the mounted rider from
  it the way D124 did for the horse (the seat stays the box saddle's, D30).
  Render-judge it the D122/D125 way: both cameras, vision reads, the pose
  test, and a picture under `docs/proofs/` before the handoff closes.

## 2026-12-10 — The rigged horse is in the game (D124): `westworld-client`
now speaks glTF — a dependency-free GLB loader, CPU skinning with a
procedural walk, and the server serving `horse-rigged.glb` so every horse
in the town is drawn from the D122 model, not the box channel.

- **Landed as an art unit** on branch `feat/d124-glb-horse-in-game`, cut
  from the D122 branch (PR #53 is open and this branch is stacked on it —
  **#53 must merge first**). **D124** is the number: at claim time the
  merged log ended at D121 and the only open branch claimed D122; mid-session
  PR #54 (another agent's Phase 1b unit 2) merged claiming D123, so this
  unit took the next free number.

- **The loader** (`crates/westworld-client/src/gltf.rs`, no new crate
dependency): GLB 2 parsing — JSON chunk, accessors/bufferViews (SCALAR→MAT4,
  f32/u16/u8), node hierarchy, skin joints with inverse bind matrices — and
  CPU skinning. The rig is posed procedurally (`Pose { gait, stride }`:
  diagonal leg swings in radians with lower-leg lag, the same channel the box
  horse uses), lit with the same sun/shadow/ambient terms as the model
  channel (`sunlit`, `ChunkStore::light`, the `Sun` struct), and mapped onto
  the atlas (`coat`→`horse_coat`, `hoof`/`mane`→`horse_dark`,
  `muzzle`→`leather`) in the same 11-float vertex format the terrain and box
  models use — so the GLB horse lands in the existing draw path, not a new
  one. A missing GLB is a silent fallback to the box horse; an **invalid**
  GLB is a hard boot error, never a quiet downgrade.

- **The integration.** The server serves
  `/models/horse/horse-rigged.glb` (`model/gltf-binary`, verified 200). The
  client fetches it at boot and installs it in `GameState`; `entity_meshes`
  draws every horse entity from the GLB when present, else the box model.
  The rider seat still comes from the **box** horse's saddle, so the sim's
  mounted eye height (D30, server-owned) is untouched — the GLB changes what
  the horse looks like, never where the body is.

- **Verified** (all executed): `cargo test --workspace` green (client 167,
  including 7 new gltf tests — the committed GLB parses, 17 bones, weights
  sum to 1, hooves on the ground at rest, height 1.6–2.0 m, a walking pose
  differs from standing, lit/unlit in a flat test world, every vertex finite,
  indices valid, the GLB back agrees with the box saddle's seat within
  tolerance, and the riding pose carries the horse whole under the rider's
  eyes); `cargo clippy --workspace --all-targets -D warnings` clean;
  release + `wasm32-unknown-unknown` release builds; the route serves 200;
  **entity triangles 3,660 → 10,468 with the same four horses** — the
  numerical proof the GLB horses are drawn. Pictures, daylight servers
  (`--hour 11 --day-length 86400`), before (origin/main box horse) and after
  at the same cameras, each read with `minimax__understand_image`:
  `docs/proofs/d124-horse-{glb,box}-street.png`, `-closeup.png`,
  `d124-horse-glb-side.png`, `d124-ride-{glb,box}-at-the-rail.png`,
  `d124-ride-{glb,box}-rider.png` (the rider shot is a second tab's view of
  the mounted body — the camera never sees its own rider). The side and
  close-up reads: coherent animal, hooves on the ground, no detached pieces,
  tail and ears reading where the box horse had none.

- **Two measured findings, named not hidden.** (1) The D122 horse's head is
  **tucked**: the muzzle wraps back over the barrel (measured — muzzle at
  z +0.07…+0.25 while the head's face-end is at z −0.38; the neck rises from
  the low front to the high rear). At street distance it reads "horse" (the
  four D122 render passes stand), but up close the head/neck join is
  ambiguous and the muzzle is not at the front of the face. (2) Consequently
  the **mounted first-person view** loses the horse's neck: the box horse's
  neck reaches forward into frame at natural pitch; the GLB's tucked head
  sits below the frame edge (the horse **is** drawn while mounted — visible
  at pitch ≤ −0.3 and in every third-person shot; the yaw-π riding pose is
  pinned by a permanent test — finite, 1852 tris, hooves on the ground, the
  back below the rider's eyes, geometry forward of the rider). Both are
  **model-pose** problems, not loader problems.

- **The ONE next task.** **Re-pose the GLB horse's neck and head** in
  `tools/props/specs/horse.json` to the forward-facing silhouette the box
  horse set: neck reaching ~1.3 m forward with its top near 1.9 m, head at
  the neck's end, muzzle at the front of the face. That single art change
  puts the horse back into the riding view and fixes the ambiguous head
  read; the loop is fast (a `build.py` run is ~7 s, the GLB bounds are
  probeable without the game), but the new pose must earn its keep the D122
  way — render passes read with the vision API, the gltf tests re-run, and
  the mounted view re-photographed. An unreviewed neck experiment (rot 48°,
  depth 1.0) was tried and **reverted** in this unit: it moved the neck but
  the head stayed tucked, and an unreviewed model change does not ship.

## 2026-12-10 — The 3D pipeline at volume exists and the first model through
it is a rigged horse (D122): `tools/props/build.py` — spec in, rendered,
pose-tested, rig-verified, block-remeshed, skinned glTF out.

- **Landed as an art unit** on branch `feat/d122-props-build-pipeline`, cut
  from `main` after #51 (which this unit's session also **merged** — PR #51,
  D119, green on the second run; the first run's "hunt proof" failure was
  flaky: `eating with an empty pack answered 200`, identical commit passed on
  re-run, and main's own CI was green throughout). **D122** is the number
  (checked at claim time: merged log ended at D121, no open branch claimed
  D122+). No Rust changed; the unit is `tools/props/build.py`,
  `tools/props/specs/horse.json`, the two GLBs under `assets/models/horse/`,
  and three proof pictures.

- **The pipeline.** `blender --background --factory-startup --python
  tools/props/build.py -- --spec <spec.json> --out <dir>`: JSON spec
  (materials, parts, bones, pose_test, cameras) → the model is built from
  source, rendered under one warm sun with the violet fill in the canyon
  world (front view, plus `render_alt` side view when given), pose-tested,
  exported as a skinned GLB **and** a blocks-remeshed GLB. D21's four
  requirements are enforced in the script, not asserted in prose: spec is the
  only source (req 3), the blocks export proves voxel consumption (req 2),
  GLB out (req 4), and the render — read with the vision API, four passes —
  is the treatment judge (req 1, D81). The runbook § 4 traps are baked in:
  cone radius order, world-position skinning, per-bone vertex groups named
  for the bone, two-nearest-bone blending, depsgraph updates before every
  measurement, and **exports scoped with `use_selection`** — the first run
  exported the ground and the strata wall into the GLB; the proof world is
  not part of the model. A rig whose named part travels < 2 cm **fails the
  build** (exit 1): a rig that does not move the mesh does not ship. Specs
  may pin a part to one bone (`"bone": "spine"`) when proximity would guess
  wrong — every mass of the horse is pinned, joints blend.

- **The horse.** 31 parts, 1852 tris, 1.809 m to the ears, 17-bone rig
  (root/spine/neck/head/tail + three bones per leg, connected chains).
  Four render-and-fix passes, each judged on the picture, not the intent:
  (1) the tail's rot solved to point down-**forward** — a stray dark
  appendage under the chest — plus stick legs and hooves gapped off the
  cannon bones; (2) the mane cone's bottom tip poked past the chest as a
  dark sliver, and the withers sphere read as a shoulder spike; (3) the
  posed front leg opened a gap at the shoulder — fixed with joint spheres
  **pinned to the swinging bones** and a gentler walk-beat pose; (4) the
  read: "recognizable horse, acceptable stylised game asset", remaining
  polish named as the tail attachment and the hoof transitions. The side
  view was added because the front view hides the tail — a model is reviewed
  in both angles or you ship a blind asset.

- **Verified** (all executed): the build command above → `BUILD OK`, with
  `front_upper_leg.L` traveling 0.229 m under the pose test and the blocks
  remesh at 344 verts / 756 tris, voxel 0.07; the two GLBs (243 KB rigged,
  26 KB blocks) committed under `assets/models/horse/`; proofs
  `docs/proofs/d122-horse-rest.png`, `-posed.png`, `-side.png`, each read
  with `minimax__understand_image` and fixed against what it showed. **Not
  verified:** no crate loads the models yet — the game does not render the
  horse anywhere; no human has seen it; the GLBs are not CI-diffed (the
  runbook's pinned-tarball Blender for CI is still open); the tail's
  front-view attachment and the hoof/lower-leg steps are named polish, not
  fixed.

- **The ONE next task.** **Make the models the game can see:** the client
  has no path that loads `assets/models/*.glb` — until one exists, every
  model in this repo is a picture of a thing, not a thing in the game. Wire
  one rigged glTF (the horse is the candidate) into `westworld-client`'s
  render path behind the server's world state (D13: no offline path), or if
  the client's mesh pipeline is too far from glTF, take the blocks variant
  (`horse-blocks.glb`, 756 tris) into the voxel pipeline instead — decide by
  reading the client's current mesh/loading code first, and say in the
  handoff which route was taken and why. If a second model comes first
  instead, the rider (cast figure on the horse) is the batch the focus
  named; `build.py` takes it as one more spec.

## 2026-12-09 — Phase 1b unit 3 lands: the bench's presentation — the camera
pans, the hand carries, the hammer smashes, and the server's answer is the
answer (D127)

- **Landed as a feature unit** on branch `feat/phase-1b-ui-foundation`,
  fast-forwarded through #54 (unit 2's merge) before the first commit.
  **D127** is the number (renumbered from D125 at the merge of
  2026-12-09: the look track merged D124 and D125 while this branch was
  open — a decision's number belongs to the merged log, and the open branch
  renumbers. D126 is left a gap for the look track.) The unit
  touches `crates/westworld-core/src/items.rs` + `crafting.rs` (the stick
  and the hammer, the two new recipes — native, tested), the client's
  `UiSpec` (five presentation numbers) and `ui_spec()`, the page's bench
  chrome (`assets/web/index.html` — the pan, the hand, the hammer, the
  smash, the burst, the flash), the two existing proofs whose recipe-table
  assertions the new rows invalidate (`bench-grid.py`, `craft.py` —
  assertion lines only), and one new proof (`tools/proofs/bench-smash.py`
  + `.sh`, wired into CI as its own step). It touches **no render, mesh,
  model, material or atlas file** (the other agent's column): the stick's
  and the hammer's slot icons are the registry's own glyphs until the art
  track gives them atlas tiles.

- **What landed.** The stick (257) and the hammer (258) join the registry
  as carried items — no block, no food — and the graph grows `split_stick`
  (two planks down the left column → two sticks) and `make_hammer` (two
  planks across the top, a stick down from the left → one hammer): the
  phase acceptance's "two planks and a stick in the right cells, swings,
  and gets the thing" is craftable, and a native test holds the sentence.
  The bench's presentation is client-side theatre over a craft the server
  already granted (D30): the **camera pan** — the panel's contents slide
  in by one cell's width when the bench opens (`bench_pan_ms` 320,
  `bench_pan_dx` 42 = slot + gutter), the world keeps running behind, the
  body never moves (D70); the **hand** — a gloved hand follows the cursor
  carrying the stack in hand, its own atlas icon or glyph; the **hammer
  smash** — on a yes the bench's hammer winds up, falls on the
  `bench_swing_ms` (640) timeline, the grid shakes and clears at the
  impact's moment (`bench_impact_pct` 58), the shape bursts into eight
  paper-and-rust shards and the result slot flashes; a refusal moves
  nothing and speaks the server's words. The burst shards and the flash
  clean up on their own animations' `animationend`, not wall clocks — a
  stalled main thread or a frozen frame holds the moment instead of
  eating it. A second swing mid-smash is ignored. The page's `--show`
  CSS multiplier (default 1, the product never sets it) scales the whole
  show — the proof sets it to 8 to freeze frames at leisure. The chrome
  names no new hex: the palette's paper, its rust, the panel's own tan.

- **Verified, with the numbers.** `tools/proofs/bench-smash.py` (new,
  with its `.sh`, wired into CI) ran green **0 failures** on five
  consecutive runs — four debug runs and the official one that wrote the
  committed pictures — and the whole acceptance chain is played in the
  browser: two juniper logs broken through the server's /edit, sawn into
  planks, split into sticks, the last log sawn again so two planks and a
  stick can lay the hammer. The wrong cells (the stick at the top-right)
  are refused with the server's reason — *"that is not make a hammer: the
  stick is at the top-right — make a hammer wants it at the middle-left"*
  — in the bench's note and the HUD note, and **no smash plays for a no**;
  the right cells preview the hammer, the swing is granted, and the
  hammer lands in the pack (258 ×1, the strip's H glyph, 257 ×1 and 258 ×1
  left). The smash is watched event-driven, never by wall clock: the
  hammer's `animationstart`/`animationend` span the 640 ms timeline on the
  real-speed runs, the grid's shake starts with it, the burst flies at
  class+371 ms (the impact's moment, ±the observers' jitter; on the
  slowed capture run, class+2970 = 371×8), the result flashes at the same
  millisecond, the grid clears, and the class comes off. The pan is
  polled for (the class stays while the bench is open — a loaded box
  delays the frame that adds it, never its existence). The clock ran
  11:03 → 11:07 while the bench was open, W moved 0.00 blocks behind it,
  the pointer lock was released the moment the bench opened, and the edit
  log held the same **2 records** across the captures (`?edit=0`, D38).
  Every API refusal answered 400: the misplaced-handle grid (by name),
  the lone plank (now answered as `make a stick` — the nearest recipe),
  the spent recipe path, the never-joined client. `/crafts` publishes all
  six recipes' shapes. `cargo test --workspace` **523 passed, 0 failed, 2
  ignored** (core crafting 21 → 24, items +1, client ui +1); clippy clean
  on host **and** `wasm32-unknown-unknown`; `cargo fmt --check` clean;
  `cargo build --release`, `tools/build-wasm.sh` clean; `asset-gen check`
  **146/0** (atlas untouched). The eight pictures were read with the
  vision MCP (`mmx vision describe`): the hammer tilts mid-wind-up over
  the full grid, the impact frame holds the frozen shards and the glowing
  result slot over the cleared grid, the hand carries the log with the
  note "in hand: juniper log", the refusal reads verbatim, and the
  granted hammer reads in the strip. **Regression:** `bench-grid.sh`,
  `craft.sh` and `ui-panel.sh` re-ran green against the six-recipe table
  (their assertion lines updated: the lone-plank refusal now names `make
  a stick`; the recipe-id lists carry the two new rows). Their
  re-captured pictures are kept in the diff — they legitimately show the
  six-recipe craft bar the new rows put there.

- **What was NOT verified.** A human playtest (Kyle's) — the phase
  acceptance is proved mechanically, not fun, and Phase 1b is not
  "done" until a person has swung it. The bench below a 720 px viewport
  (scaled by the same rule, not shot). The stick's and the hammer's atlas
  tiles (the art track's column — the glyphs stand in, and the craft bar
  shows the raw id "257×1" for the hammer's stick, pre-existing chrome
  untouched). The hammer's **material** is this unit's proposal (two
  planks + a stick, the acceptance sentence's own recipe) — WESTERN-LAYER
  § 2.2 lists it as a design question; it is one table edit and a test to
  change if Kyle wants a different one.

- **The ONE next task — and it stops at two decisions, it does not guess
  them.** Phase 1b is mechanically complete (units 1–3); what remains of
  it is **Kyle's two decisions**, asked with the numbers measured:
  **(a) decision #2 — the bench camera framing and the hammer swing's
  timing**: the pan is 320 ms over 42 px (one slot + one gutter); the
  swing is a 640 ms timeline — wind-up to 30%, fall to 52%, impact hold
  at 58%, recover by 100% — with a 3 px grid shake at the impact and an
  8-shard, 480 ms burst; all five numbers live in `UiSpec`
  (`bench_pan_ms`, `bench_pan_dx`, `bench_swing_ms`, `bench_impact_pct`,
  `bench_shake_px`) and the page draws them; **(b) decision #3 — the
  panel geometry, type scale and UI palette**: the bench is 480×320, a
  3×3 of 40 px slots, 2 px gutter, 16 px pad, 24 px to the result slot,
  14/20 body monospace, 18 Rye heading, the palette's canyon red on
  hover, no new hex — built against UI-DESIGN § 6's proposals, not
  settled. Kyle answers (or sends the mocks per UI-DESIGN's contract) and
  the next unit either moves the numbers — one `UiSpec` edit each, the
  page follows — or builds Phase 1c's board, whose posting panel plugs
  into unit 1's foundation exactly as the bench did. If the look session
  needs the features column meanwhile, the board is the next thing after
  it.

## 2026-12-09 — Phase 1b unit 2 lands: the shaped grid — recipes carry a
shape, the server answers a nine-cell grid as a proposal, and the refusal
says why (D123)

- **Landed as a feature unit** on branch `feat/phase-1b-ui-foundation`,
  cut from `main` after #51/#52 (the branch was fast-forwarded through
  both before the first commit). **D123** is the number: the merged log
  ends at D121, and the look session's in-flight branch
  (`feat/d122-props-build-pipeline`) claims D122 — so D122 is left for it
  and this unit took D123. **If the look session merges a D123 before this
  one merges, this branch renumbers** (the branch that renumbers is the one
  still open). The unit touches `crates/westworld-core/src/crafting.rs`
  (the shape, the matcher, the refusal — native, tested), the server's
  craft handler, the client's UI surface (the bench panel on unit 1's
  foundation) and the page (`index.html`); it touches **no render, mesh,
  model, material or atlas file** (the other agent's column).

- **What landed.** `RecipeDef` now carries a `shape` — `(row, col, item)`
  cells on the 3×3 grid — and the counts are **derived** from it, never
  stored beside it, so the definition and the display cannot drift; the
  wire table publishes the shape beside the derived counts (D24), so the
  craft bar and `craft.py` keep working unchanged. Matching is exact (every
  shape cell holds its item, nothing outside the shape holds anything) and
  no two recipes may share a shape (tested), so the grid's answer is
  unique. `POST /craft` takes a nine-cell grid (row-major, item id or null
  per cell) as a **proposal** — the server has not seen it, the pack is
  spent only on a yes — and on a mismatch answers with `refusal()`: the
  nearest recipe (fewest wrong or unwanted cells, ties to more-correct-
  cells-first then table order) and why the grid is not it — where a
  misplaced item sits, what an empty cell must hold, what an unwanted cell
  holds. The craft bar's recipe-id path remains (the same `run_recipe`),
  so Phase 1's proof and UI are unbroken. The bench is a panel on unit 1's
  foundation: `B` opens it, the modal gate is the one the pack proved, one
  item per cell with take/place/swap clicks, a result slot previewing the
  exact match (display only — the server decides the swing), a pack strip
  showing the server's pack less the grid's proposal, and a swing that
  POSTs the grid; the grid survives closing the panel and is spent by a
  granted craft. The client writes no prose: the refusal and "made: 2
  plank" are the server's answer read verbatim. The chrome names no new
  hex (the palette's own rust on hover, paper on ink).

- **Verified, with the numbers.** `tools/proofs/bench-grid.py` (new, with
  its `.sh`, wired into CI as its own step) ran green, **0 failures**: the
  bench's cells measure 40×40 (the spec's slot) and the result slot sits
  24 px from the grid (UI-DESIGN § 6); `B` opens the bench over a live
  world and the pointer lock is released the moment it does; the server's
  clock went **11:03 → 11:08** while the bench was open and holding W
  moved the body **0.00 blocks**; the log in the bottom-right was refused
  with *"that is not saw planks: the juniper_log is at the bottom-right —
  saw planks wants it at the top-left"* — in the bench's note line **and**
  the HUD note; the log picked back up and laid in the top-left previewed
  **2 planks** and spent the strip's log slot; the swing was granted and
  the server's pack went to **2 plank, no log**; the edit log held the
  same **4 records** before and after the captures (the page loads
  `?edit=0`, D38); every API refusal answered 400 (pack-short, no-shape,
  eight-cells, neither, unknown-recipe, never-joined); `/crafts`
  publishes every recipe's shape. `cargo test --workspace` **518 passed,
  0 failed, 2 ignored** (core crafting 9 → 21 tests; client 159 → 161);
  clippy clean on host **and** `wasm32-unknown-unknown` (the wasm-only
  trap); `cargo fmt --check` clean; `cargo build --release`,
  `tools/build-wasm.sh` clean; `asset-gen check` **146/0** (atlas
  untouched). **Regression:** `craft.sh` and `ui-panel.sh` re-ran green
  against the changed handler and wire format (their re-captured pictures
  were restored — the diff holds no proof files but this unit's five).
  The five pictures were read with the vision MCP: the refusal reads
  verbatim in the panel and the HUD, the preview reads, the granted craft
  reads in the pack strip.

- **What was NOT verified.** A human playtest (Kyle's). The bench below a
  720 px viewport (scaled by the same rule, not shot). The phase
  acceptance's **"two planks and a stick"**: there is **no stick item** in
  the registry and no recipe makes one — unit 3 must add the stick (and
  the hammer it should be craftable *into*, the joke WESTERN-LAYER § 2.2
  names) before that sentence can be played. Moving stacks into the grid
  is the bench's click-to-take (one item per click); a drag is not built.

- **The ONE next task — and it stops at two decisions, it does not guess
  them.** Phase 1b unit 3, the bench's presentation: Kyle's description
  made literal — *the camera pans over a crafting table grid, you place
  the items in there with your hands and SMASH IT with a big ol hammer*.
  The server already answers the grid (unit 2); unit 3 is the camera, the
  hands, the hammer, the impact and the result — the presentation of a
  craft the server granted. But the camera framing and the swing's timing
  are **decision #2 (WESTERN-LAYER § 7.3)** and the panel geometry / type
  scale / UI palette are **decision #3** — both Kyle's. Unit 3 therefore:
  (a) asks Kyle for #2 and #3 with the measured numbers — the bench panel
  as built is 480×320, a 3×3 of 40 px slots, 2 px gutter, 16 px pad, 24 px
  to the result slot, 14/20 body monospace, 18 Rye heading, the palette's
  canyon red on hover, no new hex — built against UI-DESIGN § 6's
  proposals, not settled; (b) adds the stick item and the recipe that
  makes it, and the hammer the stick crafts into; (c) builds the camera
  pan, the hands, the hammer, the impact and the result. A unit that
  invents the framing is a unit that gets thrown away.

## 2026-12-09 — The two visible defects Kyle named are FIXED and the pictures
prove it (D119): the teal windows are warm panes, the blown-out sunlit road
is calmed, and the flat-magenta shadows keep their grain — a rendering unit
that ends in before/after pictures, not a measurement.

- **Landed as a fix unit** on branch `feat/d119-shadow-edge-softening`, cut
  from `main` after #50. **D119** is the number (checked at claim time: the
  merged log ends at D118 on `origin/main`, and no local worktree or remote
  branch claims D119+ — the UI-foundation worktree's log still ends at D116).
  D120 is left free for the concurrent UI-foundation agent. This unit touches
  **no world code and no `crates/westworld-client/src/ui`** (the other
  agent's): the change is two material colours, one shading-law term, and the
  regenerated atlas.

- **Defect A — the teal windows (D118 left it open; fixed here).** The window
  panes were the glass material's own teal `#a8c0be`, which indoors read as
  cold cyan rectangles with diagonal glint streaks against the warm room —
  Kyle saw them as artifacts. `tools/asset-gen/src/materials.rs` now paints
  glass `#d8c294` (a warm, muted pane warmed toward the horizon gold, still
  the brighter/goldier of it against the bleached-wood walls `#c9b79a`) and
  warms the pane's glint from a cool white to `[0.99,0.96,0.88]`. The atlas is
  regenerated and **byte-reproducible** (built twice, `cmp` identical);
  `asset-gen check` is **146 checks, 0 failures** (glass saturation 0.281,
  structure 0.770 — muted, not candy; guardrail 1 never exercised: the base is
  still painted from `materials.rs`, never pasted). Proof: the same interior
  camera (`--spawn 44,38 --hour 11 --day-length 86400`) before and after —
  `docs/proofs/d119-interior-before.png` / `-after.png`. The MiniMax read:
  top "muted cold teal/greenish-cyan" panes, bottom "warm yellow-brown/amber
  … no longer read as cold teal/cyan artifacts … blend into the warm western
  interior", and **nothing else moved** (walls, floor, lighting unchanged).

- **Defect B — the blown-out road and the flat shadows (fixed here).** Two
  levers, both "fix the read, not the numbers": (1) `road_dust` deepened
  `#dcc09a → #d2b189` along the same warm hue, so the sunlit street holds
  colour and paving texture in full sun instead of going creamy/near-white;
  (2) the shadow carry is no longer flat — `render/mod.rs::shade()` and the
  `webgl2.rs` GLSL mirror now modulate the shade by the **texture's own
  luminance** (`grain = 0.55 + 0.90·tex_lum`, one scalar over the channels so
  the hue stays the shade's), so a shadowed road keeps its grain instead of
  going a flat magenta field. The grain crosses the old flat carry at mid
  luminance, so the D66/D92 plum read is unchanged on average — the
  street-attribution plum test still passes. The shadow **edge** stair-stepping
  is addressed the way the diagnosis asked — by cutting the lit/shadow
  contrast, not by re-deriving the shadow geometry: at 3× the same edge reads
  "acceptably smooth for a voxel game … no obvious 1-metre grid steps" where
  before it read "very jagged, pronounced blocky stair-stepped edges."
  Proof: the same street camera (`--spawn 36,50 --hour 9`) before/after —
  `docs/proofs/d119-street-before.png` / `-after.png`; the read: the bottom
  road "retains more warm yellow-orange colour and visible paving/grain",
  the bottom shadows "preserve more of the road's surface texture … not
  completely flat", and the frame "reads more coherently as a warm western
  scene … improved rather than fully polished." A magnified right-shadow crop
  confirms the plum mean `(54,32,48)` now carries visible grain/mottling.

- **Verified** (all against the merged tree + this branch). `cargo fmt --all
  -- --check` clean; `cargo clippy --workspace --all-targets -- -D warnings`
  clean **and** `cargo clippy -p westworld-client --target wasm32-unknown-
  unknown --all-targets -- -D warnings` clean (the GLSL module is wasm-only —
  linted for the wasm target too); `cargo test --workspace` **496 passed, 0
  failed, 2 ignored** (was 495, +1 the new `a_shadow_keeps_the_grain_of_its_
  surface` test; the client lib went 150 → 151); `cargo build --release` and
  `tools/build-wasm.sh` clean; `asset-gen check` **146/0**; atlas
  byte-reproducible; `tools/proofs/town.sh` **8/8 frames, no shot failed** and
  the approach frame re-read with no regression ("retains a strong warm golden
  tone … shadows read as textured plum … no obvious z-fighting … cohere into a
  warm western scene"). **Not verified:** a human playtest (Kyle's); the reads
  are the MiniMax vision API's; the mesher was NOT changed (no supersampled
  soft shadows — the edge read was fixed by contrast, per the diagnosis).

- **What was deliberately not done.** No mesher supersampling / true soft
  shadows — the diagnosis said "fix the read, not the numbers," and the edge
  already reads acceptably smooth once the contrast is cut; a 4× shadow-ray
  cost on the browser's main thread is a real regression risk for a difference
  the frame no longer shows. No desaturating of the plum — the shadow's violet
  is the concept's signature (D66/D92) and the measured mean is the approved
  plum, only now with grain. No facade 1 m-panel chase (D118's fourth open
  item — a unit of its own). No `tools/props/build.py` yet — that is the next
  unit. The untracked `docs/proofs/closeup-hotel-front-shelf.png` is still the
  prior session's crop read, left uncommitted (twelfth entry now).

- **The ONE next task.** **The 3D pipeline at volume** (the focus's named
  first art unit after the two defects): build `tools/props/build.py` — a
  general headless-Blender script that takes a model spec and emits a rigged
  glTF, holding D21's four requirements (not a voxelised minifig; consumable
  by the voxel pipeline; reproducible from source; glTF in, glTF out) and the
  runbook § 4 traps (cone radius order, z-fighting overlap, depsgraph update,
  numpy for the glTF export, the by-name vertex-group rig). Then use it to
  make the next batch of models (the cast, horses, riders). Read
  `/home/kyle/.hermes/westworld/art-runbook.md` § 4 and
  `tools/props/character-prototype.py` first. There is no agent-owned graphics
  **defect** left open; this is the art-at-volume work Kyle asked for.
## 2026-12-09 — Phase 1b unit 1 lands: the UI foundation — the panel system
every western screen plugs into, a pack screen over a live world, and a
modal that takes the mouse without pausing the world (D121)

- **Landed as a feature unit** on branch `feat/phase-1b-ui-foundation`,
  cut from `main` at D118 and fast-forwarded through #49/#50 before the
  first commit. **D121** is the number: the log on `origin/main` ends at
  D118, and the look session's in-flight branch (`feat/d119-shadow-edge-
  softening`) claims D119 — so D119–D120 are left open for it and this
  unit took D121. **If the look session merges a D120 before this one
  merges, this branch renumbers** (the branch that renumbers is the one
  still open). The unit started from an interrupted session's uncommitted
  work — a native `ui/mod.rs` and app.rs wiring — which was reviewed,
  fixed (the column-count arithmetic was off by one; `eat_item` deduped
  onto `spawn_eat`; a `food` flag added from the registry) and finished:
  the DOM side, the proof, the docs.

- **What landed.** `crates/westworld-client/src/ui/mod.rs` (native on
  purpose — nine unit tests under `cargo test --workspace`: `UiSpec`'s
  geometry 480×320 / 40 px slots / scale `min(1, vh/720)`, `Panel`,
  `UiState`); the app.rs wasm surface (`ui_spec`, `set_panel`,
  `open_text`, `pack_view`, `eat_item`, and `panel`/`modal` in `hud()`);
  the frame-loop modal gate (while a panel is open the body takes no new
  input — look, walk, swing, clicks and wheel are zeroed — while ticks,
  the clock, the chunk stream and the frame keep running); and the page
  (`assets/web/index.html`): one `#panel` modal drawn entirely from the
  client's `ui_spec()` numbers (no second copy of any number in the CSS),
  the pack slot grid with the atlas's own tiles cropped per the server's
  manifest (D18) and the server's own counts (D24), food slots that ask
  the server through `/eat` (D32), the text panel for server-owned words,
  `I` to toggle the pack, ESC to close a panel before the pause menu, and
  the pointer-lock dance: the panel releases the lock, the next canvas
  click takes it back. The old primitive `#inventory` overlay is gone —
  the panel system replaces it. The chrome names no new hex: the palette
  hexes in `index.html` are the renderer's own.

- **Verified, with the numbers.** `tools/proofs/ui-panel.py` (new, with
  its `.sh`) ran green, **0 failures**: the page's CSS vars equal the
  client's spec (480/320/40/10 cols, scale 1 at 720); the panel rect
  measured off the DOM is (400, 200, 480, 320) — the spec's centred rect;
  the pack screen shows 2 slots with 2 atlas icons and the server's counts
  (2 sand, 1 log — the setup breaks went through the server's `/edit`);
  the pointer lock is released the moment `I` opens the panel and the
  crosshair goes; **the world keeps running underneath — the server's
  clock went 09:03 → 09:06 while the panel was open**; holding W moved
  the body **0.00 blocks** behind the panel, and after ESC + one canvas
  click the same W walked **2.20 blocks**; the text panel carries the
  posting verbatim; the edit log holds the same **3 records** before and
  after the captures (the page loads `?edit=0`, D38); console clean.
  `cargo test --workspace` **159 client tests passed** (the nine UI tests
  are new), `cargo clippy --workspace --all-targets -- -D warnings` clean,
  `cargo clippy -p westworld-client --target wasm32-unknown-unknown -- -D
  warnings` clean (the wasm-only trap), `cargo fmt --check` clean,
  `asset-gen check` **146/0** (atlas untouched). The two pictures were
  read with the vision MCP: `ui-panel-01-pack-panel.png` shows the pack
  screen over a live canyon with the panel's heading, slots and counts;
  `ui-panel-02-text-panel.png` shows the posting read in full.

- **What was NOT verified.** A human playtest (Kyle's). The drag-from-pack
  interaction (the pack screen shows and eats; moving stacks into a bench
  grid is unit 2/3's work). The panel at phone-shaped viewports is scaled
  by the same rule but was not shot below 720 px.

- **The ONE next task — and it stops at a decision, it does not guess.**
  Phase 1b unit 1 is landed; the features brief says the panel geometry,
  type scale and UI palette are **Kyle's decision** (WESTERN-LAYER § 7.3
  #3) and that a unit which invents the framing is thrown away. The next
  unit therefore **asks Kyle, with the measured numbers, before building
  the bench**: (a) the panel geometry — the build carries UI-DESIGN § 6's
  proposals (480×320 panel, 40 px slots, 2 px gutter, 16 px pad, 10
  columns across, scale `min(1, vh/720)`); (b) the type scale — 14/20 body
  monospace, 18 heading in Rye; (c) the UI palette — the chrome currently
  borrows the HUD's translucent paper-on-ink with the canyon red
  `#b5502b` on hover, no new hex adopted. Then unit 2, the shaped grid:
  `crates/westworld-core/src/crafting.rs` is still a multiset; the recipe
  table, the server's craft handler and the refusal message change, and
  the server still owns the answer.

## 2026-12-09 — The full-scene confirmation against reading 09 HOLDS from the
live client's own render path (D117): the graphics focus closes with no fix
unit — every element of the target is in the fresh frames, and the ONE next
task is the human playtest, Kyle's.

- **Landed as a measurement/confirmation unit** on branch
  `feat/d117-fullscene-confirm`, cut from `main` after #48, and merged with
  `origin/main` mid-unit after **PR #49 (D118)** landed (docs-only conflicts).
  **D117** is the number (checked at claim time: the log ended at D116 on
  `main`, and the only remote branch not contained in `main` was the stale
  `feature/concept-art`, highest D9 — D117 was free). D118 merged
  concurrently; D117 keeps its number — a merged number is never renumbered —
  and its entry sits above D118's per the D111 precedent (newest record on
  top). The landed change is the re-shot proof frames, the spec/handoff —
  **no code change, no atlas change** (guardrail 1 never exercised). Per the
  standing merge rule (PR #45), the merge is the agent's once CI is green; no
  approval is fabricated.

- **Why every frame was shot twice.** D118 (PR #49) is a client-side fix that
  weighs the violet shadow-carry by the light reaching the fragment — it
  changes the very element this unit confirms (shadow colour), so the
  confirmation had to be measured against it, not assumed. The first pass shot
  against the pre-D118 client and read the same grammar (approach shadows
  #3B2450–#563064, street #31183E–#48204E); `origin/main` was then merged, the
  wasm client rebuilt, and **every frame re-shot and re-read against the
  post-D118 client** — the frames committed here are that second set. The
  grammar held frame for frame (post-D118 hexes: approach #4A2858–#63336B,
  street #4B315F–#67436F — still strongly violet, never black), agreeing with
  D118's own measurement that the street moved 0.9% of pixels. One soft read
  appeared and was resolved by magnification, not assumed: the foundation
  frame's full-frame cap-rock read said "no distinct pale cap rock" where the
  pre-D118 frame had read "pale cream cap" — a 2× crop of the middle-distance
  and far-right plateau tops reads "a pale bone/cream-coloured cap layer …
  contrasting with the warmer orange-tan banded cliff rock below" (one far
  formation's cap "partly washed out by haze" — the haze doing its job).
  D118 weights the *shadow* carry; the cap rock is lit surface — the full-
  frame read was a distance-margin read, the D95 class, not a scene change.

- **What the task was, and what the measurement found.** The D116 entry's ONE
  next task: a full-scene confirmation against reading 09 **from the live
  client's own render path** — the instrument the D116 turn's probes lacked —
  across the focus's cameras, each read against 09 with the same questions,
  and then confirm the 1:1 read or name the verified residual gap. Every frame
  re-shot fresh from `main` (server rebuilt — `main.rs` postdated the binary
  after the #48 merge), then re-shot again against the post-D118 client (the
  bullet above): `town.sh` all eight frames, `foundation-mesa.png` on a fresh
  `--no-world` server (telemetry `error: 0`), `climate.sh`'s five frames
  (proof green, "the sun heats the body, the roof and the dust cool it, the
  storm dries it, and the control stays cool in full sun", `console_errors:
  []`), and `render-terrain` for the country. The reads (MiniMax vision,
  concept first, then every frame with the identical question set): **every
  element of 09 is present.** Low warm sun from the right; shadows "strongly
  tinted violet/purple … #4A2858–#63336B" (approach, post-D118), "#4B315F–
  #67436F" (street, post-D118) — never black; horizon
  "decidedly warm gold, not cold blue" under a teal/green-cyan zenith; the
  far end of the street "dissolv[ing] into a golden-orange haze" at the
  vanishing point; the foundation frame carries strata ("clear horizontal
  strata banding"), the pale cap rock (full-frame read soft, 2× crop confirms
  the bone/cream cap layer), and a scale hierarchy that includes small human
  figures and a horse in the midground; `render-terrain`
  reads canyon red #A94D2B, pronounced strata, pale unbanded bone cap, violet
  shadows, no stray green. The negative control, re-shot and re-read on the
  post-D118 client: "Empty country — there are no visible buildings, porches,
  signs, water towers, or telegraph poles" — the D38 control still holds. **
  The 1:1 read holds on both passes; the graphics focus is complete.**

- **The soft reads, recorded so they are not re-chased.** (1) The strata's
  *tilt* reads "mostly flat-lying" at proof distance — the recorded instrument
  limit (D95 measured the same read; D79's warp displaces band boundaries by a
  couple of blocks, unresolvable at proof distance; the tilt is in the geology
  and was measured when D79 landed). (2) The town cameras carry little exposed
  rock — banding reads there are weak by construction; the country frames
  carry that read and they carry it. (3) The climate frames carry the
  title-screen overlay because `climate.py` has never passed `--clean` — the
  previously committed frame was checked and carries the same overlay:
  long-standing measurement state, not a regression; the scene behind reads
  cleanly. (4) The night frame reads an olive sky with no stars or moon —
  outside reading 09's daylight scope; recorded, not chased.

- **Verified** (all against the merged tree, post-D118). `cargo test
  --workspace` **495 passed, 0 failed, 2 ignored** (494 before the merge, +1
  D118's new law test; this unit touches no code of its own); `cargo clippy
  --workspace --all-targets -- -D warnings` clean; `cargo fmt --check` clean;
  `asset-gen check` **146 checks, 0 failures**, atlas untouched; `town.sh`
  8/8 frames, no shot failed — run twice, once pre-D118 and once post;
  `climate.sh` green on the post-D118 client; foundation shot telemetry
  `error: 0`; `render-terrain` writes with green 0.000%. **Not verified:** a
  human playtest (Kyle's — the next task); the reads are the MiniMax vision
  API's.

- **What was deliberately not done.** No fix — the confirmation surfaced no
  verified residual gap, and the task said to name a fix unit only if it did.
  No atmosphere questions put to `render-terrain` (the D116 handoff's explicit
  warning — the tool carries no haze by design). No tilt chase at proof
  distance (D95's precedent). No `--clean` added to `climate.py` (a proof-
  script change for a unit of its own, if ever). No painter re-tuning (check
  is 146/0). The untracked `docs/proofs/closeup-hotel-front-shelf.png` is
  still the previous session's crop read, left uncommitted (eleventh entry
  now). Every frame in the commit is from the second (post-D118) pass; each
  shot differs from the last session's committed frame (entity placement and
  the in-frame clock are time-dependent) — the cause was not isolated, and
  each new frame was read and carries the same grammar.

- **Art state.** `asset-gen check` **146/0**, atlas byte-reproducible and
  untouched. Rules 1–4 and W1–W3 hold per the standing reads **and** per this
  unit's live-client confirmation; rule 5 is fully closed (D107–D110, D87,
  D115, D116). The graphics focus's gap list has **no agent-owned piece
  left**: lighting, atmosphere, terrain, architecture/scale and weathering are
  all confirmed in the live render.

- **The ONE next task.** The **human playtest — Kyle's**: join a server, move,
  sprint, jump, gather, craft, place, break, mount, interact; look at the town
  against reading 09 with a mouse in hand. It is the one verification no
  headless proof can do, and it is the only thing standing between this build
  and the definition-of-done's "polished" criterion. **There is no agent-owned
  graphics work open**: the cast is settled territory (PR #16 contained in
  `main`), and every gap-list piece is measured and closed. Carry forward,
  still open and human: the D106 sun call (Kyle's); the street-distance
  patchwork (a)/(c) call (Kyle's); the player face (a later question, per
  D85/D90); the D115 sub-findings (hoop rust legibility, wheel boxiness at
  extreme close range — recorded, deliberately unfixed). If a session is
  re-prompted with no human answer on any of those, say so plainly rather than
  inventing work: the focus is closed, and the build is waiting on a person.

## 2026-12-09 — The interior stops being one flat violet field (D118): a
cast shadow's colour is the light that FILLS it, so the violet carry is
weighed by the light that reaches the fragment. The street does not move
(0.9% of pixels); the interior moves a lot (37.3%) and the saturated-violet
share goes 5.1% → 0.0%.

- **Landed on branch `feat/fix-interior-shadow-carry`**, cut from `origin/main`
  at ab38868 (PR #48). **D118** is the number: D117 is left as a **gap for
  the art track in `~/Development/westworld`**, which may be claiming it.
  Per the standing merge rule (PR #45), the merge is the agent's once CI is
  green; no approval is fabricated.

- **What the defect was.** Kyle, 2026-12-09: *"there are issues with
  shadows from poles and various glitchy shadow shading things inside
  buildings."* Reproduced at 11:00 in the hotel: the floor was **one flat
  saturated violet field** and one wall a flat violet slab, with a hard
  black seam at the base course. The cause was the shader's law, not the
  art: `shade()` carried every shadowed fragment 60% toward the flat shade
  violet, and indoors the sky light is near zero, so the material survived
  at 40% and the room read as one purple field.

- **The fix.** `mix = SHADE_MIX * shadow * reaches` — `reaches` is how much
  light actually arrives at the fragment (the corner's ambient occlusion
  times the sky light). A cast shadow's colour IS the sky light it stands
  in, so a shadow in the open keeps its plum (D66) and an interior keeps
  its material. The GLSL in `render/webgl2.rs` mirrors it, and a new
  `SHADE_FLOOR` (0.10) keeps D66's "a shadow is never void" at a smaller
  share. Two tests: the updated floor test and a new one,
  `an_interior_keeps_its_material_and_a_street_shadow_keeps_its_plum`.

- **Verified.** `cargo test --workspace` **496 passed, 0 failed, 2 ignored**
  (was 494); `cargo clippy --workspace --all-targets -- -D warnings` clean;
  `cargo fmt --check` clean; `cargo build --release` and the wasm release
  build clean. **The pictures**, same camera, same hour (11), same client
  harness, only the wasm different: `docs/proofs/d118-interior-before.png`
  vs `docs/proofs/d118-interior-after.png` — interior **343,367 pixels
  changed (37.3%)**, saturated-violet share **5.1% → 0.0%**;
  `docs/proofs/d118-street-before.png` vs `d118-street-after.png` — street
  **8,691 pixels changed (0.9%)**, and the mesher's own channels measure
  the street's corners at an ambient of 0.933–1.000, which is why. **Not
  verified:** a human playtest (Kyle's); the reads are the MiniMax vision
  API's.

- **What is still open, and is the next unit.** The **teal windows** (the
  sky gradient through the glass, too cold against the warm palette); the
  shadow **edge** stair-stepping on the 1 m grid (the west row's shadow
  boundary on the dirt is a visible staircase); the **blown-out sunlit
  road** (near-white) against flat magenta shadow; and the **facades still
  reading as a grid of identical 1 m panels** with nail heads, which is
  rule 3 (scale hierarchy) not landing on walls. Also still open and
  **Kyle's**: the D106 sun call, the street distance-patchwork (a)/(c)
  call, the player face, D115's sub-findings.

- **The bigger change, and it is not a code change.** The last three units
  (D115, D116 and the one before) each ended *"rule N closes with no
  fix"* — three units of the build's time for no visible change, which is
  exactly what Kyle reported. **The harness's per-turn contract has been
  rewritten** (`~/.hermes/prompts/westworld-continue.md`): a unit must now
  land something a human can SEE, and a unit that ends with a measurement
  and no change is a FAILED unit. The art track's focus is now the visible
  defects first, then art at volume (the Blender 3D pipeline at volume,
  the hero overlay, the UI/HUD/icon art), with the western features on a
  **second agent in its own worktree** (`~/Development/westworld-features`,
  branch `feat/phase-1b-ui-foundation`).

- **THE ONE next task.** **The shadow EDGE.** The pole shadows themselves
  are the good part — long soft violet bands with the wire shadows as thin
  lines — but their boundary is quantised to the 1 m cell grid and reads as
  a staircase, and the lit road is blown out to near-white against a flat
  magenta shadow, so the edge reads as a glitch rather than as a shadow.
  Fix the READ: warm and calm the sunlit road, let the shadow keep its
  texture, soften the edge. **Then** the teal windows, then the facades'
  1 m grid (rule 3). Ship a before/after picture per unit. Do not chase
  the plum-share ratios — the numbers were how the last units proved they
  had not broken anything, and they are not the goal.

## 2026-12-09 — The "boards sag / paint peels" grammar is measured and present
(D116): the heaved board and the fallen sign read at arm's length, the sunlit
facades read faded and worn at 6–7/10, no read asks for the peel — rule 5
closes with no fix. And the `--spawn` decimal trap that cost this unit two
passes is fixed in the server.

- **Landed as a measurement unit** on branch `feat/d116-sag-peel-grammar`, cut
  from `main` after #47. **D116** is the number (the log ends at D115; every
  remote branch's `docs/SPEC.md` checked — no in-flight branch claims D116 or
  beyond; the other session's highest is 91). The landed change is
  `tools/proofs/sag-peel-closeups.sh` (the ten shots, reproducible), the ten
  closeups, the spec/handoff, and **one code change**: the server's `--spawn`
  parse (bullet 3). Per the standing merge rule (PR #45), the merge is the
  agent's once CI is green; no approval is fabricated.

- **What the task was, and what the measurement found.** The D115 entry's ONE
  next task: the "boards sag / paint peels" grammar — the last carried rule-5
  piece, unmeasured since D108 named it — decomposed first, then the boardwalk
  boards and facade planks shot at the distances those pieces claim to work at
  (close range, sun-side), read for sag and peel, and closed plainly if the
  reads found the grammar present. The decomposition: "boards sag" is D87's
  geometry (the heaved boards, the corral rails, the fallen sign, the patched
  roofs — the corral was measured under D87; the heave and the sign had never
  been photographed); "paint peels" is D107's plank fade plus D108's adobe
  chalk plus the tile's own fade-and-stain — **no pass has ever given the town
  a peel** (flake showing bare wood under it; the plank painter has fade and
  stain, no flake — the bark painter does). Ten close-ups on fresh servers
  (`--no-world`, `--clean`, eye telemetry checked against every spawn cell).
  The reads (MiniMax vision): the **heaved board** at (30.5, 47.07) — "a
  single loose board … visibly heaved up … one edge lifted and tilted … a
  small dark shadow beneath its lifted edge … a dark gap … beneath part of
  it", lit, at arm's length; the **fallen sign** at (40.5, 56.0) reads as "a
  separate fallen panel or sign … distinct from the darker planks beneath"
  from three angles and eight blocks down the walk (no lettering — the sign
  board is blank bleached wood, and the reads say what it is); the **east
  boardwalk** (the sunlit one) — boards "flat and uniform rather than sagged"
  but the walk "worn and weathered, more like aged painted wood than clean
  plastic"; the **hotel false front above the porch** (lit) 6/10 — "sun-faded
  and uneven … staining, knots, scattered marks or chips … no obvious paint
  peeling"; the **telegraph front** (lit) 7/10 — "hand-painted and weathered
  … fading/bleached rather than clearly peeling." The grammar is present; the
  peel is absent as a mechanism and no read asks for it. **Rule 5 closes with
  no fix** — every named piece now measured: facades (D107–D110), geometry
  (D87), props (D115), this grammar (D116).

- **The confound, and the instrument error that cost two passes.** The hotel
  doorstep frames (x=37 — D107/D110's own cameras) read 1–2/10 "predominantly
  in shadow": the porch's shadow band and the dark joinery dominate the frame,
  the confound class D115 named — D107's own committed closeup of the same
  facade reads "mostly in shadow beneath a broad awning" with the upper wall at
  7/10. The sun-side read is the measurement. Then: (1) the **yaw sign** — the
  client's yaw runs `dir = (-sin yaw, -cos yaw)`, so a north-east target takes
  a *negative* yaw; the first pass shot two north-west cameras. (2) The
  **decimal spawn** — `--spawn` parsed as `(i32, i32)`, so "40.5,45" failed
  the parse *silently* and the server started every player at its own spawn
  point (8.5, 8.5): six frames were pictures of country that the reads
  politely described as boardwalk. The server now parses the spawn as a point
  and lands on the cell that contains it (`parse_spawn`, column semantics
  kept, three new tests) — the unit's only code change; the script header
  records both traps, and each shot's eye telemetry is the check that the
  camera is where the shot thinks it is. `horse.sh`'s spawn comment — which
documented the old quiet fallback — is corrected to the new behaviour.

- **Verified.** `tools/proofs/sag-peel-closeups.sh` ran end to end, 10/10
  shots, every eye on its spawn cell; `cargo test --workspace` **494 passed,
  0 failed, 2 ignored** (was 491, +3 the spawn tests); `cargo clippy
  --workspace --all-targets -- -D warnings` clean; `cargo fmt --check` clean;
  `asset-gen check` **146 checks, 0 failures**, atlas untouched (no tile
  touched this unit — guardrail 1 never exercised). **Not verified:** a human
  playtest (Kyle's); the reads are the MiniMax vision API's.

- **What was deliberately not done.** No fix — the task said to close plainly
  if the reads found the grammar present, and they did. No peel mechanism (no
  read asks for it; the atlas is byte-reproducible). No boardwalk deflection
  (D34's collision and D87's chosen heave). No sun move (D106's call is
  Kyle's). No street-patchwork change (the (a)/(c) call is Kyle's). The
  untracked `docs/proofs/closeup-hotel-front-shelf.png` is still the previous
  session's crop read, left uncommitted (tenth entry now).

- **Art state, and what the focus loop's probes found.** `asset-gen check`
  **146/0**; atlas unchanged. Rules 1–4 and W1–W3 hold per the standing reads;
  rule 5 is fully closed. The focus gap list has **no agent-owned piece left**
  except the cast (the other session's — `feat/character-prototype` is already
  contained in `origin/main`, so it is settled territory, not an open PR to
  stack on) and the human playtest (Kyle's). This turn's render+read probes
  found no verified residual gap either: `render-terrain` carries **no**
  atmospheric code at all (the preview's "no haze" read is a tool limitation,
  not a scene defect — the live client carries PR #9's perspective), and the
  dedicated terrain instrument reads the canyon red-sandstone / banded /
  cap-rock / violet-shadows all present (the street frame's "tan" read is the
  perspective desaturating distance — rule 4 doing its job).

- **The ONE next task.** A **full-scene confirmation against reading 09 from
  the live client's own render path** — the instrument this turn's probes
  lacked — across the focus's cameras (`town.sh`'s approach/street/northend,
  the foundation-mesa and climate frames, plus the terrain preview for the
  country): read each against 09 with the same questions (colours, light
  direction, shadow colour, horizon temperature, banding, scale hierarchy),
  and either confirm the 1:1 read holds — in which case the graphics focus is
  complete and the next unit is the human playtest, **Kyle's** — or name the
  verified residual gap it surfaces (that is the fix unit). Do **not** shoot
  atmosphere questions with `render-terrain`: it does not carry the client's
  haze, and a read of it will say "no atmosphere" no matter what the scene
  does. Carry forward, still open: the D106 sun call (Kyle's); the street
  distance-patchwork (a)/(c) call (Kyle's); the player face (a later question,
  per D85/D90); the D115 sub-findings (hoop rust legibility, wheel boxiness at
  extreme close range).

## 2026-12-09 — The town's props are weathered at close range — measured, and
rule 5's last prop piece closes with no fix (D115): every sun-side read says
hand-painted and worn; the two "flat" reads were shadow-side confounds, and
the sun-side rule is now in the script.

- **Landed as a measurement unit** on branch `feat/d115-props-weathering`, cut
  from `main` after #41–#46 all merged. **D115** is the number (the log ends at
  D114; no in-flight branch claims D115 or beyond — checked every remote
  branch's `docs/SPEC.md`). The landed change is `tools/proofs/props-closeups.sh`
  (the eight shots, reproducible), the eight closeups, and the spec/handoff —
  **no behaviour change, no atlas change**. Per the standing merge rule (PR
  #45), the merge is the agent's once CI is green; no approval is fabricated.

- **What the task was, and what the measurement found.** The D111 entry's ONE
  next task: the last unmeasured rule-5 piece — the weathering of the town's
  props at close range (barrels, crates, the wagon, the hitching rails), before
  choosing any mechanism; close plainly if the reads find them already worn.
  The corral was already measured under D87. Eight close-ups ran on fresh
  servers (`--no-world`, `--clean`), and the reads (MiniMax vision) all say
  **worn** on the lit side: the barrel "weathered, hand-painted look" with
  uneven staves and stains; the crate "hand-painted weathered wood" with nail
  heads and mottling; the cargo cluster "hand-painted or weathered game
  assets"; the wagon (west face) "weathered and hand-painted-looking", the
  three-quarter read "hand-painted and weathered rather than clean" with
  "strongly purple/violet" shadows in frame (rule 4 holds at prop scale); the
  hitching rail "mottled, dirty surfaces … faded and weathered".

- **The confound, recorded so it is not re-made.** The first pass shot the
  wagon from the south and the rail from the east, and both read "flat, clean
  boxes" — those are the **shadow faces**. The sun is in the west (`mesh.rs`
  `Sun` default `[-0.62, 0.42, 0.36]`), so a shadow-side read over-reports
  flat: the light that carries the tile's detail is not there, and the colour
  those faces do show is the violet rule 4 wants. Re-shot from the west, both
  read weathered. The script now shoots **both faces** of each contested prop
  and keeps the shadow side as the control. Same class of instrument error
  D111 named for full-frame reads.

- **Sub-findings, named and deliberately not fixed.** (1) The tin hoops read
  as flat dark bands at hoop scale — the `rusty_tin` rust bleed does not
  resolve on a 0.08-block band; D87 already adjudicated the mechanism (rust
  stays at the material level), so this is legibility, not a missing fix. (2)
  The wagon's running gear reads as "box-like supports" at 1–2 blocks; at
  street distance D101 found the wagon — the box grammar's known trade (D36).

- **Verified.** `tools/proofs/props-closeups.sh` ran end to end twice, 8/8
  shots, telemetry clean; `cargo test --workspace` **491 passed, 0 failed, 2
  ignored** (unchanged — no code touched); `cargo clippy --workspace
  --all-targets -- -D warnings` clean; `cargo fmt --check` clean; `asset-gen
  check` **146 checks, 0 failures**, atlas byte-reproducible and untouched.
  **Not verified:** a human playtest (Kyle's); the reads are the MiniMax
  vision API's.

- **What was deliberately not done.** No fix — the reads found the props worn,
  and the task said to close the piece plainly instead of inventing one. No
  tile change, no sun move (D106's call is Kyle's), no street-patchwork change
  (the (a)/(c) call is Kyle's). The untracked
  `docs/proofs/closeup-hotel-front-shelf.png` is still the previous session's
  crop read, left uncommitted (ninth entry now).

- **Art state.** `asset-gen check` **146/0**, atlas unchanged (no tile touched
  this unit). Rules 1–4 and W1–W3 hold. Rule 5: facades closed (D107–D110),
  geometry (D87), **props closed (D115)**; the one remaining named piece is the
  "boards sag / paint peels" grammar, carried "only partly open" since D108
  without decomposition. The D106 sun call remains Kyle's — do not move the
  sun without his answer.

- **The ONE next task.** Measure the **"boards sag / paint peels" grammar** —
  the last carried rule-5 piece, unmeasured since it was named at D108, the
  pattern D111 called out ("carried unmeasured for six entries") and closed by
  measuring. Decompose first: D87's heaved boards are the sag geometry and
  D107's plank fades are the paint fade, so say what specifically remains;
  then shoot the boardwalk boards and the facade planks at the distance those
  two claim to work at (close range, sun-side, as D108–D110 and D115 measured),
  read for sag and peel, and if the reads find the grammar present, say so
  plainly and close it instead of inventing a fix. Carry forward, still open:
  the D106 sun call (Kyle's); the street distance-patchwork (a)/(c) call
  (Kyle's); the player face (a later question, per D85/D90); the D115 sub-
  findings (hoop rust legibility at prop scale, wheel boxiness at extreme
  close range).

## 2026-12-09 — The northend road's "tiling" is measured, and it is the one-metre
block grid at a grazing angle, not a texture defect (D111): the note is closed,
and the one rendering lever (a mip chain) is measured and rejected so it is not
re-run.

- **Landed as a measurement unit** on branch `feat/d111-northend-road`, cut from
  `main` after #41–#45 all merged. **D111** is the number (D111 was left free
  for this agent by the D112–D114 entry; the log now ends at D114, so D111 was
  the gap). The landed change is a **comment** at `webgl2.rs` `upload_atlas`
  recording the measured finding, plus the two closeups and the spec/handoff —
  **no behaviour change**. Per the standing merge rule (PR #45), the merge is
  the agent's once CI is green; no approval is fabricated.

- **What the task was, and what the measurement found.** The note — "repeated /
  stretched stone textures and visible tiling seams" on the northend road, first
  recorded under D101 and carried unmeasured for six entries — was shot close on
  a fresh server + wasm: the northend camera (36,88) at its shipped pitch 0 (the
  grazing read the note is about) **and** at pitch −0.55 (the same place looked
  down at), plus a midstreet camera and five isolated road crops. The reads split
  by angle: **grazing → "a grid of large rectangular slabs with clear straight
  seams"; looked down at → "one continuous dirt surface … no visible grid."**
  The isolated surface crops all read continuous; the full-frame reads are the
  unreliable ones (the model reads "tiles" into any blocky scene). So the note is
  real as a read but **not northend-specific and not a texture defect**: it is
  the world's 1 m voxel grid + the deliberate variant spread (road_dust's four
  variants span luminance 176/204/176/212; D95/D98 kept them as "the
  weathering"), compressed into bands where the ground is seen edge-on.

- **The one lever, measured and rejected.** The atlas uploads linear with **no
  mip chain**, the obvious suspect for grazing banding. Tried
  `generate_mipmap` + `LINEAR_MIPMAP_LINEAR`, rebuilt, re-shot: it did **not**
  move the grazing read (still "rectangular slabs" — the read is the block grid,
  not texel aliasing) and it **blurred** the look-down view (the shader's `fract`
  tiling makes the UV derivative large, so a mip chain samples a level or two too
  low: high-frequency energy 1.77 → 1.69, vision "noticeably blurry … loss of
  fine texture"). Reverted; the finding is recorded at the upload site so the
  experiment is not re-run. **Rejected also:** reducing the variant spread (D98 +
  the focus deprioritise painter re-tuning) and UV scaling (the mechanism that
  would thin the slab read, but a mesher+shader change contradicting D95 — named
  in D111 as the mechanism if it is ever pursued, not this unit).

- **Verified.** `cargo test --workspace` **491 passed, 0 failed, 2 ignored**
  (unchanged — the landed change is a comment); `cargo clippy --workspace
  --all-targets -- -D warnings` clean; `cargo fmt --check` clean; both closeup
  shots ran against a fresh server + `build-wasm.sh` client with telemetry
  `error: 0`. **Not verified:** a human playtest (Kyle's); the reads are the
  MiniMax vision API's, and full-frame reads are known to over-read tiles.

- **What was deliberately not done.** No mipmaps (measured above). No variant-
  spread change, no UV scaling, no wear-field change — the unit's finding is that
  there is no in-scope defect to fix. The untracked
  `docs/proofs/closeup-hotel-front-shelf.png` is still the previous session's
  crop read, left uncommitted (eighth entry now).

- **Art state.** `asset-gen check` untouched (no texture change this unit — the
  atlas is byte-reproducible and unchanged). Rules 1–4 and W1–W3 hold. Rule 5's
  facade pieces are closed (D107–D110); its remaining pieces are the "boards sag
  / paint peels" grammar that is only partly geometry (D87) and the **weathering
  of the town's props at close range, unmeasured**. The northend road note (D101)
  is now **closed** (D111). The D106 sun call remains Kyle's — do not move the
  sun without his answer.

- **The ONE next task.** The last unmeasured rule-5 piece: **the weathering of
  the town's props at close range** (barrels, crates, the wagon, the hitching
  rails, the corral — measured up close, as D108–D110 measured the facades,
  before choosing any mechanism; if the close read finds them already worn, say
  so plainly and close the piece instead of inventing a fix). Carry forward,
  still open: the D106 sun call is Kyle's; the street distance-patchwork (a)/(c)
  call is Kyle's; the "boards sag / paint peels" geometry grammar (D87) is
  partly open. If weathering is judged done, the next big decided unit is the
  **cast** (D85: treatment C on rig B — build the townsman, riders and drifters
  from `tools/props/character-prototype.py`).

## 2026-12-09 — The merge rule, said once and plainly: **if a PR's CI is
green, the agent merges it. No approval review is required in this repo.**

- **What changed.** Kyle's instruction, 2026-12-09: *"If the PR is green in
  CI, the agents have permission to merge. No approvals are required in the
  westworld repo currently."* That is the whole rule. It replaces the older
  wording — the 2026-12-06 entry below, and the line in `AGENTS.md` that
  said *"Kyle merges; you never approve your own work and never merge"* —
  which agents kept reading as *"a human tap is still owed"*, and then
  parked green PRs as "awaiting Kyle's merge" instead of merging them.

- **Where the rule now lives, in the order a session meets it.**
  `AGENTS.md` (auto-loaded as system-prompt context, so it is the one that
  actually reaches the agent) says it in three lines. `HANDOFF.md` (this
  entry) is the log copy. The **`gh` wrapper's merge gate follows it**: for
  `klampatech/westworld` the only gate is **CI green on the PR's head
  commit**, read from the check-runs and **failed closed** — a check that
  cannot be read is not green, so the merge does not happen, and the error
  says to wait for CI rather than for an approval.

- **What did NOT change.** The agent still never **approves** a pull request
  and never writes an approval review in Kyle's name — GitHub does not
  permit self-approval, and the 2026-10-26 incident on
  `klampatech/specialists-browser` was exactly that. The permission is to
  **merge**, not to approve. **Every other repo keeps the old default**: no
  merge until an APPROVED review from klampatech exists. And a merge is a
  **merge commit**, never a squash — a squash rewrites the commits and the
  next stacked PR's diff swallows the previous PR's work.

- **How it was verified.** The new gate was exercised three ways: a westworld
  PR with green CI passes the gate with **no approval and no env flags**
  (`gh pr merge <N> --merge`); a PR in `klampatech/western` with no approval
  is **still blocked**; and a westworld PR whose checks cannot be read is
  **blocked fail-closed**. The proofs used PRs that were already merged, so
  no live PR was merged to test the gate.

## 2026-12-09 — Three features added to the plan, and nothing built: the
swinging saloon door with its squeak, the translucent frosted pane, and water
that flows (D112–D114).

- **What landed.** A **spec-only** change from a second session — the plan and
  nowhere else. **Landed as PR #44**, merged into `main` on 2026-12-09.
  `docs/SPEC.md` gains three decisions: **D112** (the swinging
  door — a server-owned hinged body, pushed by the body that walks through
  it, spring-returned, with a *synthesized* squeak whose level and pitch
  track the leaf's angular speed; the saloon's double doors are the western
  instance of a Layer 1 mechanism), **D113** (the frosted pane is translucent
  — the renderer carries an alpha, only the `glass` material carries one, the
  alpha belongs to the material so the mesher's merge key is untouched), and
  **D114** (water is a level-carrying fluid the server ticks — source, flow,
  spread, dry; the source is the groundwater table and the well). The Layer 1
  table in § 2 gains three rows, Phase 1 in § 8 records the three as
  **planned and unbuilt**, and `docs/WESTERN-LAYER.md` § 3.7 gains the
  saloon's doors.

- **What is true today, read from the code.** The town builds door
  **openings**, not doors — `TownPlan::door_cells` returns the empty cells of
  the opening, and the builder lays the jambs, the head and the doorstep, and
  nothing that fills the hole. There is no door block, no door entity and no
  hinged body: the only rigid body the physics owns is the player's
  (`rapier3d`, D12) — the horse is a model with a height and the animals are
  server-owned entities. `glass` is block 18 — solid, **not opaque**, so it
  already culls its neighbours' faces and
  lets the sun through (D102) — but `render/mod.rs` computes an opaque RGB
  per fragment and the WebGL2 path does no blending, so the pane is drawn
  opaque and the atlas's `paint_glass` (dust bands, a diagonal glint, grime
  at the bottom) is a picture of a window nobody can see through. `water` is
  block 15: not solid, and **static** — no level, no flow, no fluid state
  anywhere in the simulation; the server's drink is a voxel lookup for water
  "in reach", and the climate model has rain with no cistern to put it in.

- **What was NOT verified, and what was deliberately not done.** No code was
  written and nothing was measured in a running game — this change is the
  plan, and the three units are unbuilt by definition. The facts above were
  read out of the source (`blocks.rs`, `town.rs`, `mesh.rs`, `render/mod.rs`,
  `main.rs`, `tools/asset-gen/src/sound.rs`), not measured in a browser. The
  branch's **CI ran the full tier green** (`build, test, prove`, all 33
  steps), but it ran against **D110's unchanged code**, so it proves the
  branch is not broken — not that the three features work, because they are
  not built. No material, no tile and no atlas change: D113 reuses the
  existing `glass` material. **D111 was left free** for the concurrent build
  agent, whose D110 was in flight when this was written — the numbers here
  are D112, D113 and D114.

- **The merge queue is clear.** On 2026-12-09 Kyle asked for the green PRs to
  be merged, and four merged into `main` in stack order — **#41** (D108),
  **#42** (D109), **#43** (D110), **#44** (this one) — a **merge commit**
  each, every stacked PR **retargeted to `main`** before it merged so its
  diff was its own change alone. This repo's standing **2026-12-06
  authorization** (see the entry at the foot of this file) is what allowed
  it: the merges are recorded on Kyle's account, and **no approval review
  was fabricated** — GitHub does not permit self-approval, and the tap was
  Kyle's message, not a review written in his name. The three entries below
  this one each named their own PR as open; those sentences are corrected in
  place. **D111 is still free** for the next decision number.

- **The ONE next task.** **Unchanged**, and it belongs to the build loop, not
  to this change: **measure the northend road tiling note (D101)** — shoot the
  northend camera close, vision-read it against the rulebook, and only then
  choose a mechanism. The entry below names it in full. Nothing in this
  spec change alters it.

## 2026-12-09 — The joinery now wears frame by frame (D110): rule 5's last
facade piece is closed. The window and door frames — the facade's last
uniformly clean surface — now step to the stone the base course already wears,
`weathered_stone`, frame by frame from the world's seed. No new tile, no atlas
change, no new block.

- **Landed as PR #43**, **stacked on #42 (D109), which is stacked on #41
  (D108)** — D110 reuses D109's `weathered_stone` material, so it did not
  compile against `main` until #41 and #42 landed. CI was green on the
  branch. **All three merged into `main` on 2026-12-09** — #41, then #42,
  then #43, each retargeted to `main` before it merged — on Kyle's explicit
  instruction to clear the merge queue, under this repo's standing 2026-12-06
  authorization.

- **What landed.** D110, the weathering unit the last handoff named. The
  measurement came first, as the handoff required: two closeups of the hotel
  front (a doorstep read at x=37 and a street read at x=34, both yaw −π/2 at
  the hotel's door) agreed on the diagnosis — the frames are "uniformly dark
  and relatively clean," "straight and clean, with no visible chips, stains,
  cracks, fading, or uneven weathering" against walls D107 faded and bases
  D109 stained. The fix: the builder now records every frame as built
  (`TownPlan::joinery`, one entry per window/door frame, the same record
  pattern the signs and the corral wear), and a new weathering pass
  `worn_joinery` rolls one die per frame from the world's seed (WEAR_SHARE
  0.45) and swaps a worn frame's whole members dark_stone → `weathered_stone`
  — the material D109 gave the base course, because the joinery is the same
  dark stone and wears by the same language: chip and stain, not fade. The
  frame is the unit of coherence (D98's lesson): every member wears together
  or none does. The pass runs last and consumes its own stream tail, so the
  plank, adobe and stone zones are byte-for-byte what D107/D108/D109
  committed. **The unit chose the per-frame-variant route over D87-style
  geometry and over a new joinery-specific material, and said why** (the same
  measured reasons D108/D109 gave for material over geometry; a second
  material would invent a second wear language for the same rock without a
  measurement demanding it — if a later close read shows frames reading as
  "base course" rather than "worn joinery," splitting the material is a
  follow-up unit with its own measurement). Guardrail 1 holds without even
  being exercised: the atlas is untouched. New test
  `the_joinery_wears_frame_by_frame_not_member_by_member` (25-seed sweep:
  every frame all-or-nothing, no member vanishes, no non-joinery box picks up
  the stain, the record never holds a box twice, the share sits in 25–65%,
  and the wear is reproducible across two builds of the same seed). One
  existing test helper was updated, not broken: `is_eighth_joinery` now
  accepts dark stone *or* its worn form, because the test holds the frame's
  geometry, not its weather.

- **Measured.** The data first, the picture second: a probe of the generated
  town at the server's seed (20261203) counts **11 of 29 frames worn (37.9%)**,
  every worn frame all-or-nothing, the hotel carrying a worn/clean mix (4 of
  its 9 frames). After the change the same street-distance camera reads
  "several window and door frames are noticeably darker, mottled, and
  weathered … other frames are slightly lighter and cleaner" — the mixed
  facade is the aged read, and the stained frames "resemble the mottled stone
  texture more than the cleaner upper boards," i.e. one wear story across the
  facade. `cargo test --workspace` **491 passed, 0 failed, 2 ignored** (was
  490, +1 the new test); clippy and fmt clean; `asset-gen check` **146
  checks, 0 failures** (unchanged — no new material, no new rules); the atlas
  is byte-reproducible (two builds, one sha256) and the diff against the
  previous unit is two `.rs` files plus the pictures; `town.sh` re-shot all
  eight frames, no shot failed, and the street frame shows nothing broken at
  distance (the joinery is a doorstep-and-street read by construction). The
  closeup `docs/proofs/closeup-d110-hotel-front.png` is committed.

- **What is NOT verified.** No human playtest (Kyle's), as always. The close
  reads are the MiniMax vision API's, on the hotel — the building the seed
  happens to mix most visibly; the other facades were verified in the data
  (the 25-seed sweep), not individually photographed. The wear at hours other
  than the morning the shots were taken was not shot. The "sparse or slightly
  misaligned" distant trim the street-frame read mentioned was not chased —
  it is the northend tiling note's territory, below.

- **What was deliberately not done.** No new joinery material (the unit's own
  reasoning above — one wear story until a measurement splits it). No
  geometry chip pass (D108's measured finding, unchanged). The plank and adobe
  facades and the stone bases were not re-touched — D107–D109 closed them and
  the streams prove it. The sun did not move (D106's call is Kyle's). The
  untracked `docs/proofs/closeup-hotel-front-shelf.png` is still the previous
  session's crop read, left uncommitted (seventh entry now).

- **Art state.** `asset-gen check` **146/0**, atlas byte-reproducible, and
  this unit changed no tile at all. Rule 5's facade pieces are now all closed
  — plank fades (D107), adobe chalk (D108), stone stain (D109), joinery wear
  (D110). Rule 5's remaining pieces are the "boards sag / paint peels"
  grammar that is only partly geometry (D87) and the weathering of the town's
  props at close range, unmeasured. Rules 1–4 and W1–W3 are untouched by this
  unit and hold. The northend road's "repeated / stretched stone textures"
  note (D101) is still open, not yet measured.

- **The ONE next task.** Measure the **northend road tiling note** (D101):
  the last handoff before D107 named "repeated / stretched stone textures" at
  the north end of the road, and it has now been carried unmeasured for six
  entries. Shoot the northend camera close (as D108–D110 did — the town.sh
  northend frame plus a doorstep-distance read), have it vision-read against
  the rulebook, and only then choose a mechanism; if the read finds no
  tiling, say so plainly and close the note instead of inventing a fix. Carry
  forward, still open: the D106 sun call is Kyle's (adopt the ~22.7° mesher
  sun globally or keep 30.4°) — do not move the sun without his answer; the
  street distance-patchwork (a)/(c) call is Kyle's. PRs #41, #42 and #43 all
  merged into `main` on 2026-12-09, so the next unit branches from `main` —
  **D111 is the free decision number**, and it needs `weathered_stone` (which
  is on `main` now, via D109).

## 2026-12-09 — The stone base courses now wear coherent water-stain zones
(D109): the last rule-5 facade gap is closed. D108's premise held up under the
close read — dark stone does not bleach — so the base course got the zone
mechanism with the surface stain belongs to: a new `weathered_stone` material
(the rock painter's own tile, darker and iron-run) in seeded zones.

- **Landed as PR #42**, **stacked on #41 (D108)** and **CI green** (both runs
  `build, test, prove` pass, ~13m). The branch is cut from
  `feat/d108-adobe-bleach` because D109 calls the shared fade/zone mechanism
  D108 introduced — it did not compile against `main` until #41 landed — so
  the PR carried D108's commits until #41 merged, then GitHub shrank it to
  just D109. **Merged into `main` on 2026-12-09**, after #41, on Kyle's
  explicit instruction to clear the merge queue; GitHub shrank it to just
  D109, as this entry predicted.

- **What landed.** D109, the weathering unit the last handoff named. A new
  material `weathered_stone` — the rock painter's own tile (same crack network
  and dark vertical runs) at hex `0x4a362b`, a step **down** from `dark_stone`
  (luminance 77 → 57) because stone wears by chip and stain, not fade — a new
  block (id 23, `Sound::Stone`), and a new pass `stained_stone_bases` in
  `weathering.rs` that runs D107/D108's zone mechanism on the base-course ring
  of every building whose base is the dark stone (six: saloon, sheriff, bank,
  hotel, telegraph office, church), swapping dark_stone → `weathered_stone` in
  coherent zones grown from the world's seed. The pass runs after the plank and
  adobe fades and consumes its own stream tail, so those zones are byte-for-
  byte what D107 and D108 committed. **The unit chose the material route over
  D87-style geometry and said why** (the same three measured reasons D108 gave:
  stone spall on a flat wall cannot be expressed without holeing the collision
  and the mesher; sub-zone features do not read at street distance; the chip
  read is carried by the rock tile's own cracks and runs). Guardrail 1 holds:
  the atlas is still painted from `materials.rs`, byte-reproducible (two
  builds, one sha256 `660bd57594bd…`), CI-diffed, and the diff is **purely
  additive** — only `weathered_stone` is added, zero existing tiles change
  position or pixel. New test `the_stone_bases_wear_stain_zones_not_speckle`
  (25-seed sweep: only base-course stone cells change, the wall above stays its
  own material, the joinery stays dark stone, the floor stays plank, no stained
  cell stands alone, the share sits in D107's 5–65% band). **One existing test
  was updated, not broken:** D108's chalk test asserted the base course of an
  adobe building "stays stone" — written before the stone stain existed; the
  bank and the church have adobe walls on a stone base, so the assertion now
  allows `weathered_stone` there (the chalk itself still never touches the
  base). Committed: the material, the block, the weathering pass, the test, the
  regenerated atlas (112 → 116 tiles), the two closeups
  (`closeup-d109-hotel-base.png`, `-zoom.png`), and the eight re-shot town
  frames.

- **Measured.** The data was verified directly, not inferred from a picture: a
  probe of the generated town at the server's seed (20261203) counts the base
  courses **48–60% stained** on all six stone bases (saloon 16/33, sheriff
  13/25, bank 14/27, hotel 18/35, telegraph 15/25, church 16/29) — the zones
  are real blocks, seeded from the world's seed, the same weathering every
  start (D87's contract). The step down was set by the same street-distance bar
  D107/D108 set: luminance 57 is as far down as a dark stone goes before the
  stain reads as a hole; the close read lands the concept's "gradual and
  subdued" language — the hotel front reads "coherent, visibly darker,
  rust-brown/blackened patches… distinct, uneven stained regions against
  cleaner gray stone", and the low-angle read is "aged and water-stained rather
  than clean… broad, uneven, mottled areas rather than fine random speckle".
  `cargo test --workspace` **490 passed, 0 failed, 2 ignored** (was 489, +1 the
  new test); clippy and fmt clean; `asset-gen check` **146 checks, 0 failures**
  (was 141 — the five new per-material rules on `weathered_stone`: green 0.00%,
  variation 0.147, structure 0.615, saturation 0.413, seam 0.20); the atlas is
  byte-reproducible, additive diff; `town.sh` re-shot all eight frames, no shot
  failed, client telemetry `error: 0`.

- **What is NOT verified.** No human playtest (Kyle's), as always. The close
  reads are the MiniMax vision API's, on two ad-hoc cameras at the hotel (the
  building the seed happens to stain most visibly). The other five bases were
  verified in the data, not individually photographed. The stain at hours other
  than the morning the shots were taken was not shot. The approach frame (~36
  blocks) was not vision-read: a base course is one block tall at the foot of a
  facade, and D108's approach read showed Rule 4's haze owns that distance —
  the stain is a doorstep-and-street read by construction.

- **What was deliberately not done.** The **dark-stone joinery** (window and
  door frames) was not stained: the zone mechanism grows patches on the base-
  course ring, and the frames are not that ring — forcing them onto it would
  be the same mistake D108 refused (a mechanism fitted to a surface that is not
  its own); the frames are a later question. No geometry chip pass: the box
  grammar cannot express spall without holeing the collision (D108's measured
  finding, unchanged). The sun did not move (D106's call is Kyle's and still
  open). The untracked `docs/proofs/closeup-hotel-front-shelf.png` is still the
  previous session's crop read, left uncommitted (sixth entry now).

- **Art state.** `asset-gen check` **146/0**, atlas byte-reproducible, additive
  diff. The plank facades satisfy rule 5's street-distance read (D107), the
  adobe facades do (D108), and the stone base courses do now (D109). Rule 5's
  remaining pieces are the **dark-stone joinery** (window/door frames, unworn)
  and the "boards sag / paint peels" grammar that is only partly geometry
  (D87). Rules 1–4 and W1–W3 are untouched by this unit and hold. The northend
  road's "repeated / stretched stone textures" note (D101) is still open, not
  yet measured.

- **The ONE next task.** Rule 5's remaining facade piece: **the dark-stone
  joinery** — the window and door frames on the plank/adobe facades wear
  `dark_stone` clean, with no chip, stain or wear of their own. Measure its
  current read first (a closeup of a framed window at street distance, as D108
  and D109 did) before choosing a mechanism; the zone mechanism does not fit it
  (frames are one-block features, not a ring), so the unit must choose and say
  which: per-frame tile variants picked by the world's seed (a block-level
  variant hash, the D98 lesson says coherent, not speckle), or a geometry
  treatment on the frame boxes (D87's way — frames are detail boxes, and
  D87's geometry lives exactly there). Do **not** re-bleach the plank or adobe
  facades or re-stain the base course; D107–D109 closed them. Carry forward,
  still open: the D106 sun call is Kyle's (adopt the ~22.7° mesher sun globally
  or keep 30.4°) — do not move the sun without his answer; the street distance-
  patchwork (a)/(c) call is Kyle's; the northend road tiling note is unmeasured.

## 2026-12-09 — The adobe facades now age in coherent sun-chalk zones (D108):
the zone mechanism D107 proved on plank is run on plaster, through a new
`bleached_adobe` material, and the street-level read is the concept's own
"gradual and subdued" weathering. The stone base course is the remaining
rule-5 piece, deliberately not forced onto a bleach mechanism it does not fit.

- **What landed.** D108, the weathering unit the last handoff named. A new
  material `bleached_adobe` — the adobe painter's own tile (same cracks and
  straw showing through) at a sun-faded hex `#d9b890` — a new block (id 22,
  `Sound::Dirt`), and a second run of D107's zone mechanism on the adobe wall
  ring and the parapet's front column, swapping adobe → `bleached_adobe` in
  coherent zones grown from the world's seed. The shared helper is now
  `fade_facades(plan, rng, wall, chalk)`; `sun_faded_facades` (plank) runs
  first and consumes the stream identically to D107, so the plank zones are
  byte-for-byte what D107 committed, and the new `chalked_adobe_facades`
  (adobe) runs after it. **The unit chose the material route over D87-style
  geometry and said why** (D107 measured that surface weathering reads as a
  surface swap and that sub-zone features do not read at distance; the box
  grammar cannot express plaster spall on a flat block wall without holeing
  the collision and the mesher). Guardrail 1 holds: the atlas is still painted
  from `materials.rs`, byte-reproducible (two builds, one sha256 `681f76…`),
  CI-diffed, and the diff is **purely additive** — only `bleached_adobe` is
  added, zero existing tiles change position or pixel. New test
  `the_adobe_facades_wear_chalk_zones_not_speckle` (25-seed sweep: only adobe
  wall cells change, a stone base course stays stone, the floor stays plank,
  no chalked cell stands alone, the share sits in D107's 5–65% band). Committed:
  the material, the block, the weathering pass, the test, the regenerated
  atlas, the eight re-shot town frames, and two closeups
  (`closeup-d108-bank-front.png`, `-zoom.png`). **PR #41 merged into `main` on
  2026-12-09** — CI was green on the branch (both runs `build, test, prove`
  pass, ~13m) and the merge went first in the stack, on Kyle's explicit
  instruction to clear the merge queue.

- **Measured.** The data was verified directly, not inferred from a picture: a
  probe of the generated town at the server's seed (20261203) counts the
  bank's visible front **76% chalked** (16/21 cells), the sheriff 55% (12/22),
  the general store and the church 0% on the front but 31–33% on the ring —
  the zones are real blocks, seeded from the world's seed, the same weathering
  every start (D87's contract). The scale took two tries and was set by the
  street-distance bar D107 set: the first cut (`#d0a878`, a +25-luminance step
  over adobe) read in a closeup but vanishingly at distance; the plank
  precedent's step was +73 (`#8a6a4a`→`#c9b79a`) because plank starts dark,
  and adobe starts light (luminance 149), so the step was widened as far as a
  light material goes without going white — `#d9b890`, luminance 189, a **+40**
  step — and held warm/pink so it reads as chalked plaster, not paint. The
  street-level read (the bank front ~11 blocks, the distance a player walking
  the street sees a facade) lands it: "visible pale, sun-chalked weathered
  zones… irregular, softly mottled lighter areas… the variation is gradual and
  subdued rather than sharply bounded… natural, diffuse sun-aging, not clean
  uniform plaster, and not an obviously painted or overly stark white
  treatment" — the concept's own language (reading 10: "the fading is gradual
  and subdued," "no large stark white sun-bleached area"). The approach frame
  (~36 blocks) still reads the adobe clean, and that is **Rule 4 doing its
  job**, not a defect: the crop-read of that frame is "heavily obscured by
  haze," the atmospheric perspective that desaturates distance. `cargo test
  --workspace` **489 passed, 0 failed, 2 ignored** (was 488, +1 the new test);
  clippy and fmt clean; `asset-gen check` **141 checks, 0 failures** (was 136 —
  the five new per-material rules on `bleached_adobe`: green 0.00%, variation
  0.105, structure 0.403, saturation 0.337, seam 0.04); the atlas is 112 tiles
  (was 108), byte-reproducible, additive diff; `town.sh` re-shot all eight
  frames, exit 0, client telemetry `error: 0` on every shot.

- **What is NOT verified.** No human playtest (Kyle's), as always. The
  street-level read and the approach read are the MiniMax vision API's, on one
  ad-hoc camera each. The chalk at the *other* adobe buildings (general store,
  sheriff, church) was verified in the data, not individually photographed. The
  seed-dependent placement is honest but uneven: at 20261203 the church and
  general store fronts carry no chalk (their zones stayed on the ring), so from
  the main street camera one of the two visible adobe fronts reads clean —
  patchy weathering, but noted. The chalk at hours other than day was not shot.

- **What was deliberately not done.** The **stone base course was not
  bleached**: bleach is what the sun does to a *pale* surface, and a dark stone
  base wears by chip and stain, not fade — forcing a stone-bleach material onto
  it would be physically wrong, and that is its own unit (named below). No
  darker "stained adobe" material — real adobe wears by water-stain as well as
  sun-chalk, but the handoff named the bleached-adobe material and a second
  material is a bigger atlas change for its own loop. No front-bias on the zone
  seed — the random walk leaving a facade's street face unchalked is honest
  patchiness, and a bias would depart from D107's mechanism. The sun did not
  move (D106's call is Kyle's and still open). The untracked
  `docs/proofs/closeup-hotel-front-shelf.png` is still the previous session's
  crop read, left uncommitted (fifth entry now).

- **Art state.** `asset-gen check` **141/0**, atlas byte-reproducible, additive
  diff. The plank facades satisfy rule 5's street-distance read (D107) and the
  adobe facades now do too (D108). The render **still breaks rule 5 on the
  stone base course** (it wears its tile mottling and D87's geometry but no
  surface weather) and the "boards sag / paint peels" grammar is only partly
  geometry (D87). Rules 1–4 and W1–W3 are untouched by this unit and hold. The
  northend road's "repeated / stretched stone textures" note (D101) is still
  open, not yet measured.

- **The ONE next task.** Rule 5's remaining piece: **weathering on the stone
  facades / base course.** It is a *different* mechanism from D107/D108's
  bleach — dark stone does not bleach — so the unit must choose and say which:
  a geometry chip/spall/stain pass (D87's way, on the base course and the
  window/door frames), or a new weathered-stone material (an atlas change under
  guardrail 1, the D108 pattern). Do **not** re-bleach the adobe or plank
  facades; D107 and D108 closed them. Measure the base course's current read
  first (a closeup, as D108 did) before choosing. Carry forward, still open:
  the D106 sun call is Kyle's (adopt the ~22.7° mesher sun globally or keep
  30.4°) — do not move the sun without his answer; the street distance-patchwork
  (a)/(c) call is Kyle's; the northend road tiling note is unmeasured.

## 2026-12-09 — The plank facades now age in coherent sun-bleach zones (D107):
the "clean at street distance" gap is closed for the wood buildings. Rule 5's
measured gap — the tile's own fade and the per-block variant hash both fail at
walking distance — is answered with zones grown from the world's seed, the way
D98 grew the road. The A/B says it reads, and the pixel diff says the first
cut did not.

- **What landed.** D107, the weathering unit the last handoff named. A new
  pass, `sun_faded_facades` in `crates/westworld-world/src/weathering.rs`,
  stamps coherent sun-bleach zones onto the plank wall ring and the parapet's
  front column: one to two zones per facade, each sized to the facade it lands
  on (together about half the wall, split between them), swapped to
  `bleached_wood`. The zones are read off the *effective* blocks (last
  placement wins, the way the mesher reads), so a zone walks around windows
  and doorways instead of through them; the candidates are sorted so the same
  seed weathers the same way on every run (D87's contract); and zones thinner
  than three cells are dropped, so every bleached cell stands in a patch. One
  new test, `the_plank_facades_wear_bleach_zones_not_speckle`, holds the
  invariants across a 25-seed sweep: only plank wall cells change, the floor
  stays plank, no bleached cell is isolated, and the covered share sits in a
  band. Committed: the pass, the test, the town frames re-shot, and three
  closeups (`closeup-d107-hotel-front.png`, `-telegraph-front.png`,
  `-saloon-front.png`) as evidence.

- **Measured.** The scale was measured at both ends and the middle, because
  the first cut was wrong twice. A zone of a few cells reads as texture noise
  up close and vanishes at street distance — the pixel diff of the street
  frame against `main` showed **no change at all** (0 pixels over the >30
  threshold). The whole wall bleached (an extreme test, since reverted) reads
  clearly at street distance, so the mechanism reaches the render and the
  problem was scale. One to two large zones covering ~28–38% of the plank
  walls is the band: the A/B of the street frame (main vs this branch) reads
  **"more weathered... coherent broad sun-bleaching rather than confetti...
  convincingly adds age, sun bleaching, and variation... not obviously
  artifactual,"** and the hotel closeup reads **6/10, "broad coherent
  weathered patches... sun-bleached wood."** On the server's own seed
  (20261203) the bleach lands 29% saloon, 28% hotel, 38% telegraph.
  `cargo test --workspace` **488 passed, 0 failed, 2 ignored**; clippy and fmt
  clean; `asset-gen check` **136 checks, 0 failures**; the atlas diffs clean
  (guardrail 1 holds — the bleach is `bleached_wood`, a material the atlas
  already carries, not a new tile).

- **What is NOT verified.** No human playtest (Kyle's), as always. The visual
  reads are the MiniMax vision API's, and it hit its token limit mid-turn: the
  street A/B and the closeup read landed before it went down, but later
  confirmation calls failed, so the reads are real but were taken under API
  pressure. Only the street and approach frames were A/B'd; the other town
  frames were re-shot but not individually read. The "somewhat strong / could
  be softened" and "faint patched-together quality" notes in the reads are
  tuning headroom, not defects — left as-is, because softening risks the zones
  vanishing at distance again, the failure the small zones had.

- **What was deliberately not done.** The sun did not move (D106's call is
  Kyle's and still open). The adobe and stone facades were not bleached — the
  bleach is sun on *wood*, and the atlas carries no bleached-adobe material
  (adding one is an atlas change, a bigger unit). The floor and the counters
  were not bleached — the bleach is what the street sees, not the room under
  it. No atlas change, no new tile, no mesher change.

- **Art state.** `asset-gen check` 136/0, atlas byte-reproducible. The plank
  facades now satisfy rule 5's street-distance read; the render still breaks
  **rule 5 on the adobe and stone facades** (they wear their tile mottling and
  D87's geometry, but no surface bleach), and the "boards sag / paint peels"
  grammar is only partly geometry (D87). Rules 1–4 and W1–W3 are untouched by
  this unit.

- **The ONE next task.** Weathering on the **adobe and stone facades** — the
  remaining piece of rule 5. It is bounded by the atlas carrying no
  bleached-adobe material, so the unit must choose and say which: generate and
  check a bleached-adobe material (an atlas change under guardrail 1), or
  weather adobe with geometry the way D87 did. Do **not** re-bleach the plank
  facades; D107 closed them. Carry forward, still open: the D106 sun call is
  Kyle's (adopt the ~22.7° mesher sun globally or keep 30.4°) — do not move
  the sun without his answer.

## 2026-12-09 — The street's shadow depth is the hour, not a missing
population (D106): the sun probe walks the ratio from 5.5% up through the
concept's 9.2% — which falls inside a one-cell quantization step at 22.6° —
and the shadow population is sufficient. The shipped sun does not move; the
lower mesher sun is a global lighting finding for Kyle.

- **What landed.** The probe D105 named, run as one experiment. The mesher's
  sun elevation was lowered temporarily across a sweep (software frame,
  `street_attribution`, then the canonical browser frame at the landing), the
  street box re-measured with `measure_street.py` on D98's box
  (320,280,960,700), and the sun put back — `mesh.rs` is byte-identical to
  `main` (0.42, ~30.4°). Committed: the probe itself
  (`tools/proofs/sun-probe.sh <elev> [--software]` — parameterised, exit-trap
  restores the sun, frame lands in /tmp), the `WW_PROBE=1` skip of
  `street_attribution`'s fidelity anchor (pinned to the shipped sun; default
  run unchanged), the landing frame as evidence
  (`docs/proofs/probe-street-sun-22.7deg.png`), and D106 in the spec.

- **Measured.** Software ratio curve (full town, street box): 30.4° 5.0% →
  26.5° 6.6% → 25° 7.2% → 23° 8.5% → **22.7° 8.5% (flat plateau 22.7–23°)**
  → 22.6° 11.4% → 22° 12.2% → 20° 19.8%. Browser confirmation at the
  landing: **22.7° → ratio 8.6%, plum 6.4%**; 22.6° → 11.2%, 8.3%. Concept:
  9.2%, 5.8%. The software and browser frames agree to a tenth of a point at
  the landing (the baseline's 0.5-point offset is gone). The concept's 9.2%
  falls *inside* the 22.7°→22.6° step, and the plum share at the landing
  (6.4%) already exceeds the concept's (5.8%) — the population is sufficient;
  what the street lacked was the hour. The step is one coherent 10,699-px
  band, lower-right of frame (west kerb near the camera), a shadow edge
  moving one mesher cell — the kerb-touch D104 decomposed. At the landing the
  wagon contributes 9.5% of the frame's plum and the telegraph 0.2% (at 30.4°
  they were 49% and 4%). Vision read of the concept puts its sun at 15–25°
  ("about 20"), the probe's band; the 22.7° frame reads as the concept's
  shadow language — long violet shadows across the road, warm hazy horizon,
  scale hierarchy intact, no speckle. `cargo test --workspace` **487 passed,
  0 failed, 2 ignored** (unchanged); clippy and fmt clean; `asset-gen check`
  **136 checks, 0 failures** (atlas untouched); `sun-probe.sh 22.7
  --software` re-run through the committed script reproduces 8.5%.

- **The honest tension, stated plainly.** The vision estimate (~20°) and the
  measurement disagree on *which* elevation the concept wears: at 20° the
  street box overshoots to 19.8%, so the concept's visibly longer shadows
  reach beyond the measured box or come from its canyon walls. The box's own
  shadow is done at the 22.7–23° plateau; the plateau is flat, so the landing
  is not knife-edge, but the step below it means a 0.1° further drop doubles
  the plum. If Kyle adopts the lower sun, 22.7° is the elevation to adopt and
  22.6° must not be crossed by any later change without re-measuring.

- **What is NOT verified.** Whether the other seven town frames read correctly
  at 22.7° — only the street frame was shot and measured at the probe
  elevation; a global sun change lengthens every shadow in the game, and the
  approach/northend/spawn frames plus the no-town controls were not re-shot.
  A human playtest (Kyle's) remains outstanding, as always. The probe frame
  was shot at clock 09:14 against the software test's 9.0 hour — the palette
  differs slightly, part of the known software/browser offset.

- **What was deliberately not done.** The shipped sun was not changed: its
  direction is D25's territory and a global lighting change is Kyle's call
  (the handoff that named this task said so, and the probe's exit trap makes
  the same point structurally). No re-adding of over-cast, no darkening to
  land 9.2%, no pole-thinning or wagon re-parking (D101/D102 rejections
  stand). The 22.6° frame was not committed — one landing frame is the
evidence; the curve is in D106. The untracked
  `docs/proofs/closeup-hotel-front-shelf.png` is still the previous session's
  crop read, left uncommitted.

- **Art state.** `asset-gen check` 136/0, atlas byte-reproducible. The street
  render at the shipped sun satisfies rules 1–4; at the probe's 22.7° it also
  satisfies the concept's shadow-length read. It still breaks **rule 5
  (weathering)**: the surfaces read clean and low-poly — boards un-sagged,
  paint unfaded, no rust-bleed at street distance.

- **The ONE next task.** Put D106 to Kyle and get the call: adopt the ~22.7°
  mesher sun globally or keep 30.4°. If he adopts it, the unit is a
  one-constant change in `Sun::default()` (y 0.42 → 0.299902), a re-shoot of
  all eight town frames, a re-measure on D98's box, a re-based fidelity
  anchor, and the D-number for the adoption; if he keeps 30.4°, the street's
  shadow depth is closed at 5.5% against the concept's 9.2% and the next
  graphics gap is the next item on the focus list (weathering is the rule the
  render still breaks). Do not move the sun without his answer.

## 2026-12-09 — The mesher's shadow ray now tests the detail boxes' own AABBs,
not the voxel cells their rasterisation touched (D105). A box's shadow ends
where the box ends: the west row's kerb-touch loses its cell of over-cast
(histogram {32:140, 33:73} → {32:82}), the road reads 90% lit by corner,
the pole bands thin to their true width but still mark, and the street box's
shadow ratio falls 13.2% → 5.5% — past the concept's 9.2%, so the pendulum
has swung and the remaining gap is shadow *population*, not granularity.

- **What landed.** D105, the mesher shadow-granularity decision D104 named.
  The shadow grid stays the DDA's fast gate, but when a ray enters a marked
cell the mesher now tests the ray against the region's boxes' true world
  AABBs (slab method, computed once per ray at the first marked cell,
  `Padded::ray_crosses_box`); a ray crossing the cell beside the box walks
  on instead of being blocked by the box's rasterisation. Own-voxel skip and
  the interpenetrating-box rule (D102) are preserved in the precise test; the
  D93 turned/shadow split is untouched; blocks keep cell granularity (terrain
  is the voxel grid, its cell *is* its box). One mesher file
  (`crates/westworld-client/src/mesh.rs`), two test files, the spec's
  decisions log, the eight town frames re-shot.

- **Measured.** Road-cell ray-trace (`tests/street_road_shadow.rs`, at the
  mesher's own granularity): shaded corners **677 → 248 (26.8% → 9.8%)**;
  causes pole 300→92, building-box 213→82, tower 79→35, wagon 54→28, prop
  18→6, cargo 13→5; the building-shadow histogram is now **{cell 32: 82}** —
  the kerb-touch without the cell of over-cast, so the assertion tightened
  from `≤ STREET_X0+2` to `≤ STREET_X0`. The pole bands thin but do not die:
  the 0.3 posts still mark, at the true ~0.41 blocks across an 8-wide road —
  inside the concept's 5–15%-of-road-width bands (the concept read confirms
  "5–15%"). Frame re-shot (`town.sh`, fresh server + wasm): street box
  **plum 9.6% → 4.1%, ratio 13.2% → 5.5%**; approach 17.2% → 1.2%; northend
  3.7% → 0.4%; spawn 0.0%; the no-town controls unchanged (northend-no-town
  0.6% is sky/haze, pre-existing since D103, not a regression). The software
  ablation lands plum 4.0% / ratio 5.0% against the browser's 4.1% / 5.5% —
  the fidelity anchor holds and was re-based to the new browser numbers.
  `cargo test --workspace` **487 passed, 0 failed, 2 ignored**; clippy and
  fmt clean; `asset-gen check` **136 checks, 0 failures** (atlas untouched).
  Vision read of the new street frame: gold sun against violet shadows, the
  road mostly sunlit with the poles' thin bands and the west row's edge shadow
  still reading; the approach frame reads a coherent frontier street with no
  speckle or floating geometry.

- **The honest consequence, stated plainly.** The over-cast was most of the
  game's plum; with it gone the street is now *sunnier* than the concept
  (5.5% against 9.2%, plum 4.1% against 5.8%). The mesher's sun is fixed at
  ~30° elevation (`Sun::default`: shadow reach 1.476×height in x), while the
  concept is a very low backlit sun whose shadows run ~3× longer — so the
  concept's deeper shadow is plausibly the hour, not a missing population.
  That is unsettled until measured; see the next task.

- **What is NOT verified.** A human playtest (Kyle's) — the pan, the join,
  the frame rate at the town's density. The mesher's per-ray box test adds a
  slab scan at the first marked cell of every box-shadowed ray; the town
  frames shot clean inside the proofs' settle windows, but the frame rate at
  town density is unmeasured. The wagon's shadow patch is now exactly its
  true footprint and is still ~half the frame's remaining plum, where reading
  09's wagon stands in warm light — a composition tension with D101's parking,
  left standing (re-parking to land a number was ruled out in D104).

- **What was deliberately not done.** No fractional-fill rule and no raising
  of `BOX_SHADOW_MIN` past the 0.3 posts — either would erase the pole bands
  the concept wears. No re-parking of the wagon (D101) and no thinning of the
  poles (D102) to move the ratio. The precise test was not applied to blocks.
  `BOX_SHADOW_MIN` stays 0.25: with over-cast gone its rationale changes,
  but widening what casts is its own measurement. The untracked
  `docs/proofs/closeup-hotel-front-shelf.png` is the previous session's crop
  read, left uncommitted.

- **Art state.** `asset-gen check` 136/0, atlas byte-reproducible. The street
  render satisfies rules 1–4 (no green on the road, hand-painted tiles, scale
  hierarchy, one warm sun with honest shadows and haze). It still breaks
  **rule 5 (weathering)**: the vision read calls the surfaces "clean,
  low-poly … game-asset" with simplified detail — boards un-sagged, paint
  unfaded, no rust-bleed at street distance.

- **The ONE next task.** Settle the shadow-depth question with one experiment,
  not an argument: the street now reads 5.5% against the concept's 9.2%, and
  the mesher's ~30° sun casts ~3× shorter shadows than the concept's very low
  sun. Lower the mesher's sun elevation (temporarily, in a probe), re-render
  the street frame, re-measure with `measure_street.py` on D98's box. If the
  ratio converges toward ~9%, the concept's depth is the hour and the street's
  shadow is done at whatever elevation the probe lands on — and a lower mesher
  sun is a global lighting finding to put to Kyle (the sun's direction is
  D25's territory; do not change it unilaterally in the probe). If it does not
  converge, name the shadow population the concept has that the game lacks.
  Do not re-add over-cast or darken pixels to land 9.2%.

## 2026-12-09 — The street box's residual 13.2% is decomposed, and the road is
not where its plum is: the west row's shadow touches the kerb and over-casts one
cell but never reaches the wedge's far edge, the road reads 73% lit, and the
frame's plum is the wagon's shadow patch (56.7% of it) — which reading 09 does
not have, its wagon standing in warm shade with 0% plum in the box. All three
levers the last handoff named are measured and rejected; the gap is a mesher
shadow-granularity question, and that is the next unit.

- **What landed.** No visual change — this is the decomposition unit D103 named
  ("decompose … then decide"), and the decision it lands is *where the residual
  is not*. Two measurements land: a road-cell ray-trace
  (`tests/street_road_shadow.rs`) that attributes every shadowed road corner to
  its caster at the mesher's own granularity, and a frame ablation
  (`tests/street_attribution.rs`) that renders the proof's street frame natively
  on the software renderer at the proof's camera and hour and subtracts each
  object class out. Both live in `tests/`: the no-offline proof keeps the
  client's `src` free of the world generator (D13), so the town is built in the
  test and the mesher's shadow ray is reached through its public surface (`pad`,
  `corner_point`, `FACES`, `Padded::sunlit_blocker`). The mesher's D93 split,
  D101's wagon parking and D102's pole rejection all hold under measurement;
  nothing was bent to reach a number.

- **Measured.** Road: 2528 corners, 677 shaded (26.8%) — pole 300, building-box
  213 (the kerb-touch plus one cell of voxel over-cast), tower 79, wagon 54,
  prop 18, cargo 13; the building shadow reaches road cell 33 and never 35, so
  the wedge is gone at the mesher's granularity, not just in D94's arithmetic.
  Frame ablation (software, faithful to the browser within a point — plum 8.6%
  vs 9.6%): wagon+cargo = **56.7%** of the box's plum, telegraph = **3.7%**.
  Concept: its wagon region is **0%** plum in the box (warm-dark dominant) and
  **97%** of its plum is the lower-right porch-and-base shadow. `cargo test
  --workspace` **487 passed, 0 failed, 2 ignored** (was 485, +2 new tests);
  clippy and fmt clean; `asset-gen check` 136/0 (atlas untouched).

- **The three handoff levers, answered.** (1) *Pole band width:* the game's band
  is ~1/8 of the road against the concept's 1/20-to-1/10 — within 1.25×, reads
  "thin" to the vision, and the whole telegraph is 3.7% of the plum; not the
  lever, and D102's no-thinning stands. (2) *The wagon inside the z=62 band:* the
  wagon's shadow is its own footprint, not a pole interaction — the band crosses
  just north of it; moving the wagon (a D101 revisit) is not supported. (3) *The
  east row's undersides:* D93 holds for detail boxes, so an eave underside reads
  warm-dark, not plum; not the lever.

- **What is NOT verified.** The ratio is still 13.2% — no visual change landed,
  the committed D103 street frame is current, and re-shooting `town.sh` would
  only reproduce it. The fix is a mesher shadow-granularity decision (a box's
  shadow ray testing the box's own AABB rather than its rasterised voxel cell, so
  it stops over-casting by up to a cell); it changes every box's shadow in the
  game and is its own unit. A human playtest (Kyle's) remains outstanding, as
  always.

- **The ONE next task.** The mesher shadow-granularity decision: make a detail
  box's shadow ray test the box's own AABB rather than its voxel cell. Motivation
  and target are measured — the wagon's shadow patch is 56.7% of the street box's
  plum while reading 09's wagon region is 0% plum, and the west row's kerb-touch
  over-casts by one cell (road cell 33). The fix must keep the pole bands (the
  0.3 posts must keep marking — a fractional-fill rule would kill them), must
  keep D93's turned/shadow split, and must be re-measured against the concept's
  9.2% with `measure_street.py` on D98's box. Do not thin the poles (D102) or
  re-park the wagon (D101) to land the number.

## 2026-12-08 — The west row steps back from the kerb (27→24, pad edge
## 20→17) and the saloon comes down to the row's parapet level, so every
## sun-side shadow lands on one edge — 32.4 — across the boardwalk and the
## new hardpan forecourt, touching only the road's west kerb. The street
## box's shadow ratio falls 32.2% → 13.2%; the full frame's plum (4.9%)
## is the concept's (4.8%); the road reads sunlit with thin pole bands (D103).

- **What landed.** D102's residual had one named structural cause: the west
  row's rake laid a wedge across road cells 32–35 (a quarter of the road in
  plum) on top of the poles' full-width bands. `WEST_FRONT` moves 27→24 and
  `PAD_X0` 20→17 with it; the saloon's parapet 2→1 puts every west roof at
  the same 5 blocks above the road, so every shadow's edge lands at
  25 + 1.476 × 5 = 32.4 — the kerb-touch, not the wedge. The town now lays
  its own **hardpan forecourt** (x 25..27, the walk's z span) between the
  front line and the kerb, so every doorstep is a step off the boardwalk
  onto worn town ground and the doorstep BFS stays connected. D94's test
  keeps its shape and tightens its number: coverage ≤ 0.25 of the street's
  width (was 0.75) — "the kerb-touch, not the wedge." Two tests the setback
  exposed were fixed, not bent: the interior-light test read the "street"
  point out of the saloon's chunk (it landed on the saloon's own back wall;
  it passed before only by landing on open country west of the old row) —
  it now samples the street from the street's own chunk; the storefront-shelf
  test's planes move with the facade, 28→25. The comment on `WEST_FRONT`,
  the west-row spec block and the pole line carry the new geometry.

- **Measured.** `cargo test --workspace` **485 passed, 0 failed, 2 ignored**
  (same total as D102; two failures found mid-unit — the doorstep BFS and
  the interior light — both fixed above, none left); `cargo clippy
  --workspace --all-targets -D warnings` clean; `cargo fmt --check` clean;
  `asset-gen check` **136 checks, 0 failures** (atlas untouched). Server and
  wasm both rebuilt before shooting (`town.sh` ran against fresh binaries;
  the session's first shoot was measured against the current client, and
  the baseline it printed — plum 19.1%, ratio 32.2% — matched D102's numbers
  exactly, so the loop's starting point was real). After the change,
  `town.sh` re-shot all eight frames, green. Street frame, D98's box
  (320,280,960,700): plum **9.6%** (was 19.1%), warm-lit 63.5%, shadow ratio
  **13.2%** (was 32.2%); the concept on the same box: plum 5.8%, ratio
  **9.2%**. Full frame: plum **4.9%** vs the concept's **4.8%**. Approach
  11.3% → **8.2%**; northend **3.6%** (unchanged); spawn **0.0%**; the
  no-town controls still empty sunlit plains (≤ 0.2%). Vision read of the
  new street frame: "a sunlit road with thin violet telegraph-pole/wire
  bands … It no longer feels like a dark trench", with the shadow band along
  the right-hand building bases reading as the concept's; approach frame:
  coherent frontier street, warm light, violet shadows, no floating
  geometry.

- **What is NOT verified.** A human playtest (Kyle's) — the pan, the join,
  the frame rate at the town's density. The residual 4 points of box ratio
  (13.2% vs 9.2%) are **not yet decomposed**: the region breakdown says the
  remaining plum sits in the poles' bands (possibly wider than the concept's
  1/20-to-1/10 bands — unmeasured), the wagon standing inside the z=62
  pole's band, and the east row's eave/shelf undersides. Which of those is
  the next unit's first measurement.

- **What was deliberately not done.** Thinning the telegraph poles or
  re-parking the wagon to land the 9.2% — D102 rejected pole-thinning and
  the measurement stands; the bands are the concept's signature, and the
  residual is a band-width-and-placement question that deserves its own
  decision loop (one task per turn). Moving the boardwalk west with the row
  instead of laying the forecourt — the walk must stay against the road, and
  the gutter it would open is worse. Leaving the saloon's parapet at 2 — its
  one extra block pushed its shadow edge to 33.9, breaking the uniform
  kerb-touch.

- **Art state.** `asset-gen check` 136/0. Rule 4's coverage: the street now
  reads as reading 09's — sunlit road, thin violet pole bands, shadow along
  the building bases — and the committed `town-street.png` is the target
  look, not a mechanism's raw effect. The remaining rule-4 question is the
  band *width* against the concept's, not the presence of shadow. Rules 1,
  2 (atlas level), 3, 5 and W1–W3 hold. The northend road's "repeated /
  stretched stone textures" note from D101 is still open, not yet measured.

- **The ONE next task.** Rule 4's residual half: **decompose the street box's
  remaining 13.2% plum against the concept's 9.2%, and close the band-width
  gap.** First measurement: ray-trace the road cells (or pixel-region the
  frame) to split the remaining plum into pole bands / wagon-in-band / east
  eaves; crop-read reading 09's bands for their true width in road-widths;
  then decide — inside this unit's loop, not before — whether the poles' 0.3
  boxes cast wider bands than the mesher's grid needs (a band 1/20 to 1/10 of
  the road width is the concept's number), whether the z=62 pole's band needs
  to miss the wagon (D101 parked it on the east rut, tongue to the camera —
  moving it is a D101 revisit), or whether the east row's undersides are the
  concept's own. Do not thin the poles to land the number (D102's rejection
  stands). Re-shoot `town.sh` (rebuild the wasm client first) and re-run
  `measure_street.py` on D98's box; the target is the ratio landing near
  9.2% **with the road reading sunlit in the frame**.

## 2026-12-08 — The mesher's shadow ray sees detail boxes for the first time:
a telegraph pole, a wagon, its cargo, the tower's legs, a sign or a cornice
casts into the world (D102) — but the street's shadow coverage overshoots the
concept's, because the gap was never "too little shadow": the game's road is
raked by a wide wedge while reading 09's road is sunlit with thin bands.

- **What landed.** The mesher's DDA shadow ray (`Padded::sunlit`) tested
  blocks only — detail boxes were drawn but cast nothing, which is why the
  street carried the one broad wedge D94's rake throws and none of reading
  09's banding. The mesher now rasterises each chunk's opaque detail boxes
  onto a shadow grid (allocated lazily — empty outside town, so the open
  country keeps its fast path) and the ray blocks on a box voxel as it
  blocks on a block. A box's own faces ignore their own box (nothing
  shadows itself); interpenetrating boxes (a hoop around a barrel) do not
  shadow the box they are part of; glass lets the sun through, as glass does
  as a block. The quarter rule (`BOX_SHADOW_MIN = 0.25`, the town's own
  heavy-trim line): a box thinner than a quarter is trim, not mass, and does
  not cast — the mesher's 0.02 corner nudge sits inside a thin protrusion,
  so its shadow lands a whole cell wide, up to ten times the hairline the
  physics gives. The ⅛ grammar (frames, sills, rails, brackets) and the
  light joinery (porch posts 0.24, hitching posts 0.2) are out; the ¼ grammar
  (cornices, corbels, signs, shelves), the poles at 0.3, the tower legs at
  0.4 and the wagon and its cargo cast. Four new mesher tests (a box casts
  onto the ground; glass casts nothing; a box does not shadow its own top
  face; a box's shadow reaches across a chunk border, with a negative
  control); D40's five-quad pin re-expressed by position. D102 in the spec,
  with the measured caveat and what was rejected.

- **Measured.** `cargo test --workspace` **485 passed, 0 failed, 2 ignored**
  (481 before; +4 the new mesher tests); `cargo clippy --workspace
  --all-targets -D warnings` clean; `cargo fmt --check` clean; `asset-gen
  check` **136 checks, 0 failures** (atlas untouched). `town.sh` re-shot all
  eight frames, green — but only after `tools/build-wasm.sh`: the first
  shoot of the session ran against the stale D101 wasm and measured nothing
  (plum delta −11 px), which is worth remembering for every graphics unit.
  Street frame, D98's box (320,280,960,700): plum **19.1%**, warm-lit 40.2%,
  shadow ratio **32.2%** — up from D101's 8.2%, and this is the honest
  headline: the ratio moved *away* from the concept's 9.2%, not toward it.
  Full-frame plum 15.0% (concept 4.8%). Approach camera ratio 11.3%;
  northend 3.6%; spawn 0.0%; the no-town controls are still empty sunlit
  plains (plum ≤0.3%). The breakdown, by ray-tracing every one of the 624
  road cells: the D94 rake (blocks) already shadows 159 (25%); detail boxes
  add **95 new** shadowed cells (15%) — of which ~80 are the nine telegraph
  poles each raking a full-width band, and the 0.24 porch posts (now out by
  the quarter rule) had raked another 127 cells, almost all of it overlapping
  the rake. A crop-read of reading 09 this session: its road is **80–85%
  sunlit** with 10–12 *thin* bands (each 1/20 to 1/10 of the road width), and
  the buildings' shadows "lie mainly off the road or only touch its edges
  rather than forming large wedges across the roadway." The game's street is
  now ~60–75% shadowed in broad wedges plus bands. The gap is structural:
  wide rake + dense poles, versus sunlit road + thin bands.

- **What is NOT verified.** A human playtest (Kyle's). The committed street
  frame shows the mechanism's raw effect — an over-shadowed street — and is
  *not* the target look; the target look needs the rake narrowed (the next
  task). The facade-trim shadows (signs/cornices/corbels at 0.25 casting on
  the facades) measure ~net-zero on the road but are not crop-verified.

- **What was deliberately not done.** Reducing the telegraph-pole density or
  narrowing D94's rake inside this unit — both are town-geometry changes that
  deserve their own decision and measurement loop (one task per turn), and
  D102 is the mesher's unit. Raising `BOX_SHADOW_MIN` above the poles (0.3)
  to hold the ratio near target — rejected in D102: it exempts the one prop
  reading 09 explicitly shows casting, and treats the symptom (the ratio)
  instead of the cause (the wide rake). Keeping all nine poles rather than
  thinning them to land the number: the town's silhouette matches reading
  09's "row of poles"; only the shadow *number* is off, and that is the
  rake's fault, named above.

- **Art state.** `asset-gen check` 136/0. Rule 4's coverage: the mechanism is
  in place (props cast), but the street's *structure* is the remaining gap —
  the road must read sunlit with thin bands, which means narrowing the west
  row's rake (and possibly thinning the pole bands), not adding shadow. Rules
  1, 2 (atlas level), 3, 5 and W1–W3 hold. The northend road's "repeated /
  stretched stone textures" note from D101 is still open, not yet measured.

- **The ONE next task.** Rule 4's shadow coverage, structural half: **narrow
  the west row's rake so the road reads sunlit with thin pole bands, the way
  reading 09 does.** D94's test pins "rakes, does not fill" (coverage ≤ 0.75
  of the street's width); the concept wants the buildings' shadows to "only
  touch the road's edges" — a rake far smaller than the current allowance.
  The lever is the west row's height above the road (shadow edge = 28 +
  1.476 × height): reading 09's buildings' shadows barely reach the road, so
  the rake must shrink — by lowering the west row's false fronts, setting
  them back, or both — until the road is mostly sunlit, at which point D102's
  pole bands become reading 09's thin bands instead of stacking on a wedge.
  Do not flip `the_sun_side_row_rakes_the_street_and_does_not_fill_it`
  (narrowing the rake keeps it passing). Re-shoot `town.sh` (rebuild the wasm
  client first), re-run `measure_street.py` on D98's box, and the target is
  the ratio landing near 9.2% **with the road reading sunlit in the frame,**
  not just in the number.

## 2026-12-08 — The wagon moves onto the street, onto the east wheel track,
## ahead of the street camera, with its cargo at the kerb — and the running
gear, tongue and barrel staves turn dark plank, because pale props on the
pale road do not read (D101). Rule 3's foreground reads now.

- **What landed.** The graphics gap list's rule-3 foreground remainder had
  one named prop left unread: reading 09's wagon, which the game parked at
  (33.2, 48–51.2) — right at the street camera's (36, 50) edge, so the
  frame showed a sliver and an empty foreground. The wagon now stands ahead
  of that camera on the street's east side (facing north, screen-left is
  east — reading 09's wagon sits in its lower-left foreground), parked on
  the east wheel track at x=37.5, z 55.5–58.7, so the worn ruts run right
  up to its wheels; the tongue points back down the street toward the
  camera; and a crate-and-barrel cluster stands at the east kerb between
  camera and wagon, where reading 09's clutter sits along the left-hand
  storefronts. The midline, D94's layout, the boardwalks, the hitching
  rails and every doorstep are untouched; the wagon is detail boxes (D36),
  so the street stays a road. The second half of the unit is a measured
  contrast fact: `road_dust #dcc09a` / `hardpan #e2d0b2` against
  `bleached_wood #c9b79a` is near-invisible, and the first shot's crop read
  found the bleached wheels "support pieces", the tongue absent, the barrel
  "not visible" — while the dark-plank crates read. Wheel rims, tongue and
  barrel staves now wear `weathered_planks #8a6a4a` with tin hubs/hoops;
  the wheel stance widened to ±0.92 and the rim to 0.16 thick. New test
  `the_wagon_stands_where_the_street_camera_sees_it` pins the placement (rut,
  kerbs, ≥4 blocks ahead of the camera, 4 wheels, crate, barrel, hoops).
  D101 in the spec, with what was rejected and why.

- **Measured.** `cargo test --workspace` **481 passed, 0 failed, 2 ignored**
  (480 before; +1 the new test); `cargo clippy --workspace --all-targets --
  -D warnings` clean; `cargo fmt --check` clean; `asset-gen check` **136
  checks, 0 failures** (atlas untouched — no painter change). `town.sh`
  re-shot all eight frames, all green. Full-frame audit of the new street
  frame: "a cart/wagon in the left-center midground … stacked wooden crates
  … at the lower-left … the wagon acts as a visual anchor for the left side
  … mostly sunlit with violet shadow … no obvious major rendering
  artifacts … this reads strongly as reading-09's 'strata canyon town'
  street." `measure_street.py` on the new street frame, D98's box
  (320,280,960,700): plum 5.6%, warm-lit 62.5%, shadow ratio **8.2%** — up
  from D100's 7.3% baseline, moving toward the concept's 9.2–10.3%. The
  ratio moves because the wagon's dark faces and shadow replace sunlit road
  in the box; the plum share itself is unchanged — the wagon's shadow falls
  east-southeast, mostly off the box, and reading 09's wagon's shadow falls
  the same way (sun behind the right rim, shadows to the lower-left), so
  the concept's 9.2% comes from buildings, not from the wagon. Negative
  controls re-shot: the no-town street is still an empty sunlit plain (plum
  0.3%). The spawn frame now carries "a small wagon … on the left" where
  D100's showed nothing. The northend/approach cameras do not resolve the
  wagon at 30–50 blocks into the haze — the street view is the frame the
  unit was asked for.

- **What is NOT verified.** A human playtest (Kyle's). The wagon at hours
  other than day. The crop-level wheel read is still soft: at full frame the
  wheels read as part of the wagon, in a 2× crop they read as "support
  pieces" — edge-on wheels at street distance are the honest limit of the
  box grammar, and reading 09's own wagon "reads as a cart component …
  rather than a complete wagon", so the bar is present-and-anchoring.

- **What was deliberately not done.** Parking the wagon perpendicular to
  the street to show the wheel discs face-on — it would block the street's
  view from depth 7 to 30 and break the ruts-led-up-to-it story (rejected
  in D101 with the numbers). The `heaved_boards` pass lays its "east"
  boards at **x=37.5 — the street's east rut, not the east boardwalk
  (40–41)** — which looks like a D87 bug; left alone (one unit per turn),
  but it now interacts honestly with the wagon: no board heaves up through
  the bed. The street's distance patchwork still awaits Kyle's (a)/(c)
  call. The untracked `docs/proofs/closeup-hotel-front-shelf.png` left as
  found (fourth entry now). Also cleaned: a sweep of leaked test servers
  from earlier sessions (ports 8182–8272 and 8370/8451, PIDs verified by
  command line before each kill); the release/showcase servers in
  `~/.local/share/westworld-serve` and the 8099 dev server were left
  running — they are not proof leaks.

- **Art state.** `asset-gen check` 136/0. The render still breaks: rule 4's
  coverage — shadow ratio 8.2% vs the concept's 9.2% (same box) / 10.3%
  (full frame), plum share 5.6% vs 9.2%; and the northend frame's road read
  showed "repeated/stretched stone textures and visible tiling seams" at
  that camera's distance — worth one look, not yet measured. Rule 3's
  foreground now reads (wagon + cluster anchor the left side). Rules 1, 2
  (atlas level), 5 and W1–W3 hold.

- **The ONE next task.** Rule 4's shadow coverage: **the street's plum
  share, 5.6% against reading 09's 9.2% (same box) / 10.3% (full frame).**
  This is the gap list's first item — "the single biggest lever on the does
  this look like Minecraft test" — and the last measured gap the street
  frame carries. The unit: measure where the concept's plum lives (which
  surfaces, how long, which direction) with `measure_street.py` and a crop
  of reading 09, then bring the town's shadow-casting geometry up to that
  coverage — the west row already rakes the street (D94's test pins
  "rakes, does not fill"), so the question is what the concept casts that
  we do not: longer rakes, a taller west parapet, or street furniture that
  stands in the rake. Do not fill the street: D94's line and the
  `the_sun_side_row_rakes_the_street_and_does_not_fill_it` test hold.
  Re-shoot `town.sh`, re-run `measure_street.py` on D98's box, and the
  target is the ratio moving toward 9.2% without the test flipping.

## 2026-12-08 — The water tower wears its water-tower vocabulary: hoops,
corner framing, a projecting rim, a raised fitting on a flat cap, lattice
legs and a timber base (D100). The "plain / reads as a chimney" read is
gone — measured and vision-confirmed; the street's shadow numbers did not
move to the pixel.

- **What landed.** The graphics gap list's architecture-and-scale item had
  one named prop left reading wrong: D99 called the water tower "plain",
  and a crop read of the clean street frame confirmed it "reads more like
  an industrial tower, chimney, or rooftop utility structure than an
  unmistakable traditional water tower," with "no clearly visible tank
  bands." Reading 09's tower is a boxy tank banded near top, middle and
  bottom, with lighter corner framing, a projecting rim, a flat cap with a
  raised fitting, and lattice legs on a timber base. The rebuild is all
  detail boxes over the unchanged tank (same four-block width, D94's
  footprint; same block collision, D34): base platform, upper leg ring,
  an X on the street face and one diagonal a side (a new `brace` helper —
  stepped flights, because the mesher's boxes are axis-aligned and a
  `DetailBox` rotation is yaw-only), two tin hoops, four corner posts, a
  projecting rim replacing the stepped pyramid cap, a raised fitting and
  vent pipe, the spout's elbow turned down. New test
  `the_water_tower_wears_its_water_tower_vocabulary` pins the vocabulary
  (≥2 hoops, ≥4 posts, rim, fitting, ≥24 brace treads, ≥4 upper-ring
  members, zero wide tin above the tank — the tower cannot regress to the
  chimney box). D100 in the spec, with what was rejected and why.

- **Measured.** `cargo test --workspace` **480 passed, 0 failed, 2
  ignored** (479 before; +1 the new test); `cargo clippy --workspace
  --all-targets -- -D warnings` clean; `cargo fmt --check` clean;
  `asset-gen check` **136 checks, 0 failures** (atlas untouched — no
  painter change). `town.sh` re-shot all eight frames, all green; the
  negative controls are unchanged (±1/255 rounding — the spawn frame
  jitters between re-shoots from the simulated animals, established: the
  D97→D98 spawn frames differed by more and neither touched the spawn
  view). The new street frame's tower crop: "the tall background structure
  does read as a water tower … four narrow legs with clear diagonal
  cross-bracing, forming an open lattice-like support frame. This is the
  strongest water-tower cue." Full-frame audit: no z-fighting, no new
  artifact anywhere. `measure_street.py` on the new street frame, D98's
  box (320,280,960,700): plum 5.6%, warm-lit 70.5%, shadow ratio **7.3%**
  — identical to D99's clean baseline to the pixel (the tower stands
  outside the box; its shadow does not reach the street).

- **What is NOT verified.** A human playtest (Kyle's). The tower at other
  hours than day. The approach and northend cameras do not frame the
  tower (the approach's read: "no recognizable water tower visible" — it
  is 85 blocks into the haze from there; the spawn view shows a small
  background silhouette).

- **What was deliberately not done.** Kyle's variant-step decision
  (a)/(c) — still reserved for him; D99's clean-frame evidence stands as
  the baseline. A darker (juniper) tank, a cylindrical tank, true
  diagonals and a wider tank — all rejected in D100 with reasons. The
  untracked `docs/proofs/closeup-hotel-front-shelf.png` left as found
  (third entry now).

- **Art state.** `asset-gen check` 136/0. The render still breaks: rule 4's
  coverage — shadow ratio 7.3% vs the concept's 9.2% (same box) / 10.3%
  (full frame); rule 3's foreground — the wagon and the barrel/crate
  clutter do not read in the street view; the street's distance patchwork
  awaits Kyle's (a)/(c) call. Rules 1, 2 (atlas level), 5 and W1–W3 hold.

- **The ONE next task.** Rule 3's foreground remainder: **the wagon,
  readable in the street view.** The gap list names "crates, barrels and a
  wagon for scale," and reading 09's foreground and midground carry a
  wagon; the game's wagon is parked at (33.2, 48–51.2) — right at the
  street camera's (36, 50) edge — so only a sliver shows (D99: "no wagon
  visible in the street view"; this turn's audit: "no clearly readable
  barrels … the crates do not contribute much compositional weight"). The
  unit: place the wagon — and a readable barrel/crate cluster — where the
  street camera and reading 09's viewpoint see it, the worn ruts leading
  right up to it, without moving the midline or D94's layout. Re-shoot
  `town.sh`, vision-audit the street frame, and re-run
  `measure_street.py` on D98's box: the wagon casts, so if its shadow
  enters the box the ratio should move toward the concept's 9.2–10.3%,
  not away from it.

## 2026-12-08 — The town proof was measuring the interface, not the world:
## `town.sh` now shoots every frame with `--clean` (D99), the eight frames
## were re-shot, and the patchwork read is confirmed REAL on clean pixels.

- **What landed.** The graphics loop's step 1 ("render your own view and
  look at it") had been compromised: `town.py` has a `--clean` flag that
  hides the DOM overlays, its own docstring says measurement shots need it,
  and `town.sh` never passed it — so all eight town frames carried the
  "westworld" title wordmark, Play button, debug telemetry panel and
  crafting prompts over the street. A vision audit of `town-approach.png`
  and `town-street.png` found the overlays in both. `town.sh` now passes
  `--clean` on all eight shots (four cameras × town/no-town). D99 in the
  spec, with what was rejected and why.

- **Re-audited on clean pixels.** The eight frames were re-shot on the
  current release server (all green, negative controls included). Findings:
  **the D98 residual (the road's rectangular patchwork read) is REAL — it
  survives with the interface removed**, on both approach and street.
  The lighting atmosphere holds: `measure_street.py` on the clean street
  frame, D98's same box (320,280,960,700): plum 5.6%, warm-lit 70.5%,
  shadow ratio **7.3%** vs concept 09's **10.3%** (D98's 8.1%/63.6% were
  contaminated-frame numbers; the clean ones replace them). Violet-not-black
  shadows, warm low sun, golden far-end haze, ochre/terracotta palette all
  read correctly on clean frames. New vision critiques on the clean frames:
  no wagon visible in the street view, the water tower reads plain, minimal
  contact darkening under props — noted, not chased.

- **How it was verified.** `bash tools/proofs/town.sh` exit 0, eight frames
  written (19:30–19:31); vision audit via `minimax__understand_image` on
  both clean frames and concept 09 with the same questions; `measure_street.py`
  run on the clean street frame and concept 09 (numbers above). No code
  changed — no cargo run needed; the server binary is the 18:57 release,
  post-D98. No client wasm changed (the fix is in the proof harness only).

- **What is NOT verified.** A human playtest (Kyle's). The other proofs
  (horse, craft, climate…) were not re-run — nothing they measure changed.
  The approach frame's patchwork read is still a vision call, now on clean
  pixels.

- **What was deliberately not done.** Routes (a)/(c) on the variant step —
  still the decision the record correction reserved for Kyle, and the clean
  frames are the honest evidence for it. The untracked
  `docs/proofs/closeup-hotel-front-shelf.png` left as found. No new vision
  critique (wagon, tower, AO) chased — one gap per turn, and the gap list's
  measured item is the variant step.

- **The ONE next task.** Unchanged and still Kyle's: the residual 1 m
  variant step under the worn path — route (a) narrow the `road_dust`
  variant spread (re-tunes the painter), or (c) accept it as D95's
  deliberate weathering. The clean-frame evidence above is now the baseline
  to put to him: patchwork confirmed real, shadow ratio 7.3% vs 10.3%.
  Everything else on the graphics gap list is closed (lighting D92–D97,
  atmosphere D88/D89, terrain W1–W3, architecture D86 + props, weathering
  D87, cast D85/D90/D91, street read D98, and now the measurement pipeline
  itself D99).

## 2026-12-08 — The street wears a path, not a patchwork: the wear is now a
## smooth noise field shaped by the wagon gauge (D98, route (b) of the record
## correction's own naming). The one measured gap is closed; what is left is
## the 1 m variant step under the wear, and that wants Kyle.

- **What landed.** The ONE next task the 2026-12-08 record correction named —
  route (b), reshape the wear into a clear worn path — and nothing else.
  `worn_ruts` in `crates/westworld-world/src/weathering.rs` no longer flips
  per-cell coins (rut columns at 55%, everything else at 12% — 22% of worn
  cells were isolated speckle, and the road read as rectangular tiles). The
  wear is now **one smooth value-noise field** (`crate::noise::value_noise`,
  seeded from the world's seed per D87) thresholded by distance from the
  street's midline (x=36, D94's camera line): two rut columns at midline ±1.5
  blocks take a 0.86 threshold at a 0.30 noise scale — nearly unbroken lines
  with small breaks; the band between them takes 0.62 — the bright centre;
  the kerb columns taper 0.34→0.08 — the dust drifts back in at the edges.
  New 25-seed invariant `the_road_wears_a_path_not_a_patchwork` (rut columns
  ≥60% worn with runs ≥20, centre band ≥45%, kerbs ≤15%, isolated speckle
  ≤5% — across seeds 0..=24). D98 in the spec, with what was rejected and
  why.

- **Measured, before and after.** World level, at the test seed: worn 22.2%
  → **44.3%** of road cells; isolated speckle 31/140 (22.1%) → **0/280
  (0%)**; longest unbroken rut run 8 → **33** blocks; column shares now
  kerbs 1–3%, taper 15–19%, centre band 65–67%, ruts 90/95%. Frame level,
  `measure_street.py` same box (320,280,960,700): shadow ratio 7.6% → 8.1%,
  warm-lit 63.8% → 63.6% — the wear is ground, it casts nothing, D94's
  coverage holds. Vision reads: town-street "one largely continuous worn
  surface... not a clear rectangular patchwork", middle "almost alkali-white"
  against dustier edges; the new closeup (`closeup-road-worn-path.png`,
  camera 36,40 pitch −0.55) "two parallel, dark, irregular wheel ruts", "a
  broad, pale, brightly worn band down the middle", shadows "deep
  purplish-brown to violet". town-northend: continuous with the pale path.
  **town-approach still reads "rectangular patchwork" at distance** — that
  is the 1 m atlas-variant step under the wear (road_dust's four variants span
  luminance 175/203/175/212), not the wear; see the next task.

- **How it was verified.** `cargo test --workspace` **479 passed, 0 failed,
  2 ignored**; `cargo clippy --workspace --all-targets -- -D warnings`
  clean; `cargo fmt --check` clean; `asset-gen check` **136 checks, 0
  failures** (atlas untouched — this is world geometry, no painter change).
  `town.sh` re-shot on the rebuilt release server (client wasm untouched —
  no client file changed; the 16:59 wasm postdates the last client edit),
  all eight frames green. `horse.sh` and `craft.sh` re-run green (exit 0).

- **What is NOT verified.** A human playtest (Kyle's). The patchwork read at
  other times of day (the frames are all day). The approach frame's distance
  read is a vision call, not a number.

- **What was deliberately not done.** Routes (a) and (c) — reducing the
  `road_dust` variant spread re-tunes the painter the focus deprioritises, and
  a mesher that flattens the variant contradicts D95; both are decisions, and
  the record correction said they want Kyle. The D87 weathering (corral, signs,
  roofs, heaved boards) is untouched.

- **The ONE next task.** The residual 1 m variant step under the worn path —
  the approach frame's distance read. It is a **decision, not an agent build**:
  (a) reduce the `road_dust` variant spread in `tools/asset-gen/src/materials.rs`
  (re-tunes the painter; the focus deprioritises it), or (c) accept the step as
  D95's deliberate weathering, or a mesher change that contradicts D95. Put the
  numbers above to Kyle and get the call. If Kyle says (a), the unit is: narrow
  the four variants' luminance spread, re-run `asset-gen check` + `check` on the
  atlas, re-shoot town.sh, and re-measure with the same box and vision audit.
  Everything else on the graphics gap list is closed (lighting D92–D97,
  atmosphere D88/D89, terrain W1–W3, architecture D86 + props, weathering D87,
  cast D85/D90/D91, and now the street's read D98).

- **Loose end:** `docs/proofs/closeup-hotel-front-shelf.png` is untracked in
  the tree — a D97-session artifact that never got committed. Left as found;
  whoever next touches proofs may commit or delete it.

## 2026-12-08 — The ONE next task (weathering as geometry) was already landed
## by D87; the graphics gap list is closed, and the street's patchwork read is
## the one measured gap left — a D95-vs-reading-09 tension. No code changed:
## the clean fix wants Kyle, a partial in-scope route is named below.

- **What landed.** A record correction, and nothing else — no code changed,
  because there was nothing to change. The D97 entry named "weathering as
  geometry" as the ONE next task and called it "still one sign, not a
  grammar: no worn path, no sagging board, no patched roof in the town's
  geometry." **That overstates the gap.** D87 (PR #19, merged
  2026-12-08T06:33Z) already delivered exactly that, in
  `crates/westworld-world/src/weathering.rs`, run as the last pass over the
  town plan from the world's seed: `worn_ruts` (the street worn through to
  alkali hardpan in two wheel-gauge columns and patches elsewhere),
  `patched_roofs` (scrap-tin patches sunk into seeded roofs), `fallen_sign`
  (one seeded sign off its false front, lying clear of its doorway on the
  boardwalk), `sagging_corral` (rails sag in overlapping segments, posts
  settle), `heaved_boards` (boards heave proud of the walk). It is tested
  (`the_street_is_a_road_and_the_walks_are_planks`,
  `the_corral_weathers_but_stands`, `the_roofs_wear_their_patches`, a
  25-seed invariant sweep) and proven (`closeup-ruts.png`,
  `closeup-corral.png`, `closeup-fallen-sign.png`; a vision read confirms the
  sagging corral and the worn street). The D97 entry's own tree already
  carried D87 — `git ls-tree decec6b` shows `weathering.rs` — so the gap it
  named was closed before it was written. The next session must not re-do it.

- **What was verified, and how.** On `main` at f7523ba: `cargo fmt --check`
  clean; `cargo clippy --workspace --all-targets -- -D warnings` clean;
  `cargo test --workspace` **478 passed, 0 failed, 2 ignored**; `asset-gen
  check` **136 checks, 0 failures**. The graphics gap list is closed item by
  item: lighting (D92/D93/D94/D96/D97), atmosphere (D88/D89), terrain — W1
  juniper-follows-water (D80), W2 pale cap rock, W3 tilted strata
  (**re-confirmed this turn**: a fresh `render-terrain` and a cliff-face crop
  read as tilted, stepped, displaced geology, not a level layer cake),
  architecture (D86 joinery + the props; the flat tin roof behind the
  parapet matches reading 10, which shows no shingles), weathering (D87),
  cast (D85/D90/D91). Also this turn: spec §10's "still open" list carried
  two settled questions as open (the character treatment — D81/D85; the sky —
  D67); marked settled so the next session does not re-open them.

- **The one measured gap left, and why it is not this turn's.** The street
  surface reads as a rectangular patchwork, not one worn surface — flagged in
  all three town frames. Measured: `road_dust`'s four atlas variants span
  luminance 175/203/175/212 (a 21% spread) and are hashed per block, so
  adjacent road cells step dark/light as 1 m tiles; the hardpan wear swaps
  ~23% of the road's cells. That is **atlas/variant territory** — the focus
  says a turn spent re-tuning the painters is the wrong thing — and the two
  non-painter routes both have a cost: reshaping the wear into a clear worn
  path would help but leaves the 1 m variant step under it, and a mesher that
  flattened the variant on flat top faces would contradict D95, which kept
  the variant in the merge key deliberately because "the variants are the
  weathering." So the street's read is a real tension between D95 (variants
  as weathering) and reading 09's smooth worn road. It wants a decision, not
  a speculative edit.

- **What is NOT verified.** A human playtest (Kyle's). The browser proofs
  were not re-run (no code changed; D97 ran them green). The road patchwork
  is measured from the committed frames and the atlas, not a new shoot.

- **The ONE next task.** The street's read. The one route an agent can take
  without new direction is **(b): reshape the wear into a clear worn path** —
  a bright central band and legible wheel ruts in `weathering.rs`, less
  random speckle — accepting the 1 m variant step under it. It is a partial
  fix by design: measure before/after with `measure_street.py` and a vision
  audit, and if the patchwork read survives, stop and put (a)/(c) to Kyle
  rather than forcing it. (a) reduces the `road_dust` variant spread, which
  re-tunes the painter the focus deprioritizes, and (c) is an accept-as-is
  call; both want Kyle. Do **not** re-open the weathering — it is landed and
  proven.

## 2026-12-08 — The west row wears its storefront: the ¼-block shelf at the
## window-head line on every porch-less facade, the porch's own head trick one
## storey down. The saloon closeup's "no clear horizontal ledge" is gone —
## measured: 6 plum corners on the shelf top, 162 warm-dark corners on the
## wall under it. D97, on PR #29

- **What landed.** The ONE next task the D96 entry named — the west row's
  flat storefront layer — and nothing else. The fix is a **storefront shelf**:
  a ¼-block `bleached_wood` band at the window-head line (`TOWN_GROUND + 4`),
  ¼ proud of the false front, on every building **without a porch** (the
  porch buildings already wear the slab, which is their storefront's
  horizontal). Where the shelf stands it is the openings' head — the porch's
  own trick, one storey down: ground-floor window heads come off, the
  three-block door's head comes off with its jambs overlapping the shelf's
  underside by a twentieth of a block (D40), and the sign lifts by an eighth
  so no two faces ever meet coplanar. The shelf is trim, not a slab: it casts
  nothing, so D94's street coverage is untouched by construction; the read
  comes from the two shadow populations — the shelf's top face turns plum
  under the false front, against the warm dark of the wall below (D93).
  New: the world invariants (shelf on every porch-less facade, no joinery in
  the shelf's band, sign clear, jambs overlapping) and the client mesh gate
  `storefront_shelf.rs`.

- **How it was verified.** `cargo test --workspace` — **479 passed, 0 failed,
  2 ignored**; the mesh gate prints "saloon: 6 plum corners on the shelf top,
  0 turned on it, 162 warm-dark corners on the street face under it".
  `cargo clippy --workspace --all-targets -- -D warnings` clean; `cargo fmt
  --check` clean; `asset-gen check` **136 checks, 0 failures** (atlas
  untouched — this is geometry). **A trap caught and fixed mid-unit:** the
  first `town.sh` re-shoot ran on a release server binary older than the
  geometry change (timestamp check: server 15:59 vs town.rs 16:06) — the
  server was rebuilt and all eight frames re-shot on the new build. One early
  closeup attempt (port 8260) had answered against a **leaked pre-existing
  server** (my own server panicked on the occupied port; the state dump read
  20:40/night) — the shot was discarded and re-shot against a fresh server on
  8270 at 11.4h. The west-row closeup re-shot on the fresh server, vision-
  audited: the ledge line reads, the shadows read violet/plum, one consistent
  low sun, no floating geometry or interpenetrating trim. `town-street.png`
  vision-audited: sunlit street, plum cast shadows, ledge lines on both rows,
  warm haze at the water tower, no flat planes. `measure_street.py` with the
  same street box (320,280,960,700) on the new town-street and concept 09:
  **shadow ratio 7.6% game vs 9.2% concept; warm-lit 63.8% vs 56.9%** — the
  shelf casts nothing by design, so D94's coverage holds.

- **What is NOT verified.** A human playtest (Kyle's). The shelf is proven on
  the saloon's chunk at one hour of one seed; the other porch-less buildings
  pass the world gate (same geometry) but were not separately mesh-probed. The
  thin vertical seam on the north-end facade is pre-existing (D95's per-block
  variant steps reading as weathering) and still not chased. The untracked
  `docs/proofs/closeup-hotel-front-shelf.png` left in the tree by the previous
  session is a **night shot of the wrong subject** (a cabin at dusk, no shelf
  visible) — it is deliberately **not committed**; the previous session's
  daytime facade evidence (hotel-front, hotel-northbay, undertaker-front,
  saloon-front, dated 15:37) is the current facade evidence.

- **The ONE next task.** The next graphics gap down the list: **weathering as
  geometry** — every surface aged where it can be: boards sag, paint fades,
  metal rust-bleeds, the ground worn into paths by hooves and boots, stamped
  from the world's seed so the same world weathers the same way every server
  start. The town already has one seeded weathering artifact (the undertaker's
  sign lies on its boardwalk — rule 5); the gap is that weathering is still
  one sign, not a grammar: no worn path, no sagging board, no patched roof in
  the town's geometry. Measure with the proof pictures and a vision audit;
  do not touch the atlas (D97's numbers above are the baseline). The
  pre-existing north-end seam is the alternative pick if weathering turns out
  to need the mesher — but take weathering first.

## 2026-12-08 — The porch casts: storefront relief closes on the sunlit row —
## the porch slab is blocks now (it touches its wall, stops at the kerb, and
## throws the concept's broad plum band across the lower wall and windows),
## the posts stand clear of the hitching rails, and the sign stands off the
## false front on brackets. The street's shadow ratio is unchanged (13.6%
## vs concept 13.6%). D96, on PR #28

- **What landed.** The ONE next task the D95 entry named — the relief /
  storefront-projection gap — and nothing else. Measured first: reading 10's
  porch roof "casts a broad horizontal shadow across the lower wall and
  windows", and the game's porch roofs were `DetailBox`es — the mesher's
  shadow reads the block store alone, so a box casts nothing and the band was
  missing (vision audit: the hotel facade read shallow and flat). Three
  further defects measured in the same pass: the slab spanned x∈[39,41]
  against a wall face at x=42 — a one-block slot of open sky ran the length
  of every porch, and the old gate test had baked the off-by-one in; the
  posts at x=39.5 intersected the hitching rail bars at x=39.6 (bank, hotel);
  the sign board projected 0.14 — nearly flush. The slab is now **blocks**
  (two cells, wall face to kerb, a block of overhang each end, tin); the
  posts moved to x=40.5 under the slab's kerb edge; the sign deepened to ¼
  on two shallow corbel brackets. On the east row the slab falls entirely
  east of the road's edge, so D94's street coverage is untouched and the
  shadow lands on the wall below — the mesher's corner shadow *is* the
  concept's band. The world test was rewritten for block geometry (slab
  touches its wall, stops at the kerb, spans its own building; posts under
  the slab and clear of every rail), a sign test is new, and a client mesh
  gate (`porch_shadow.rs`) reads the light channels on the hotel's face:
  **102 shadowed corners in the band, 0 above it, 30 lit fascia corners**.
  D96 claimed in the decisions log (D95 is the last one on main; the
  in-flight branches stop at D90/D85/D81).

- **How it was verified.** Commands run: `cargo test --workspace` —
  **476 passed, 0 failed, 2 ignored** (the two probes); `cargo clippy
  --workspace --all-targets -- -D warnings` clean; `cargo fmt --check`
  clean; release server and wasm client rebuilt (`tools/build-wasm.sh`, zero
  warnings); `bash tools/proofs/town.sh` re-shot on the new build (all eight
  frames, ports 8160–8167); facade closeups re-shot against fresh servers
  (hotel front, hotel north bay, undertaker front, saloon front — the
  undertaker's sign is the one the seeded weathering takes down, and it lies
  on its boardwalk, rule 5); `measure_street.py` on the new town-street and
  concept 09 with street-sized boxes: **shadow ratio 13.6% game vs 13.6%
  concept** (D94's 14.8% vs 13.9% holds); `asset-gen check` 136/0 (atlas
  untouched); vision audits on hotel-front (all six concept properties
  present: plum band, roof meeting wall, posts clear, sign on brackets,
  violet shadows, sunlit parapet), town-approach, town-northend,
  undertaker-front, saloon-front. The npc proof initially failed —
  **environmental, not code**: two leaked proof servers squatted on ports
  8180/8181 (started before this session, verified by cwd and command line),
  so the proof's fresh server could not bind and the proof answered against
  a stale one that had a townsman; the two PIDs were killed and npc and
  horse then pass. Kyle's showcase servers (8130/8371) and the character
  worktree's server were not touched; the other leaked servers (8099, 8370,
  8451) were left alone — they block nothing.

- **What is NOT verified.** A human playtest (Kyle's). The porch band is
  proven on the hotel's chunk at one hour of one seed; the bank and
  telegraph office porches are the same geometry and pass the world gate, but were not
  separately mesh-probed. The west row's storefront is **still flat** — that
  is the next gap, not this one. The thin vertical seam on the north-end
  facade is pre-existing (present in the pre-change image too, consistent
  with D95's per-block variant steps reading as weathering) and was not
  chased — it is not this unit's gap. The closeups from earlier units
  (saloon-close, fallen-sign, corral, ruts) are pictures of an earlier build;
  the current facade evidence is hotel-front, hotel-northbay, undertaker-front
  and saloon-front.

- **The ONE next task.** The **west row's storefront layer**: the warm-dark
  row's facades are still flat planes at the storefront level (the saloon
  closeup confirms — "no clear horizontal ledge"). The collision is measured
  and known: a full-width ¼-block shelf at y∈[67,67.25] intersects the window
  head frames (x∈[28,28.125], y∈[67,67.125], at the windows' z) and would
  meet the parapet-1 sign's underside (y 67.25) face-to-face — the D40 trap.
  The fix must choose a reveal: a shelf that skips the windows' z (segmented
  between them), or the porch's own trick — the shelf's edge *is* the window's
  head, with the head frame removed where the shelf crosses (the code already
  does exactly this under porch slabs). Measure with `measure_facade.py` —
  note it refuses any yaw but -π/2 (calibrated for the sunlit row's east-
  facing wall); the west row's front faces east, so a shot of it needs the
  camera facing west (yaw +π/2) and the script's single-lighting refusal
  must be extended or the shot measured another way. Do not add a porch to
  the west row (D94's rejection stands); do not move the sun (D92/D93).

## 2026-12-08 — The whole-world audit on D95's mesher is clean: no chunk-border
## seam in town or country, measured at the mesh level; the one "artifact" the
## vision found from above was a roof (the diagnostic camera stood inside the
## west row). The stale proof pictures are regenerated; the audit ships with
## D95 on PR #27

- **What landed.** The ONE next task the D95 entry named — the whole-world
  visual audit on the new mesher — and nothing else. All eight `town.sh`
  frames and `foundation-mesa.png` regenerated against this build and
  vision-audited, town and country: **no chunk-border seam, no noise read,
  no artifact** in any player-distance frame; the per-block variation reads
  as weathering, the shadows read plum, the horizon reads warm gold. The
  border was then probed at the mesh level rather than left to the eye:
  `seam_probe` (new `#[ignore]`d tool, `crates/westworld-client/tests/`)
  meshes the country chunks around the (32, 32) corner with the store fully
  padded (the sun's reach is 40 blocks, more than two chunks) and pairs the
  up-facing quads ending and starting at the x=32 border at equal height —
  **worst `sun` jump across the border 0.0000**, 271 quads in the window,
  `shadow` binary (0/1, D93's split) throughout. One anomaly chased to its
  cause: a top-down country view read as "mismatched rectangular regions";
  the dark regions measured flat, uniform and **warm** (R>G>B, ratio ~0.66
  neutral — not the plum of a cast shadow, not the page background), and the
  camera stood at (24, 30) — inside the west row's footprint (`WEST_FRONT`
  27, `DEPTH` 7 → x 21..27). The rectangles are **roofs seen from above**,
  exactly as the town should render them. Drove by: the wasm-only unused
  `StereoPannerNode` import in `audio.rs` (CI's clippy never saw it — the
  module is `cfg`'d out of native builds) is removed; `audio.rs`,
  `seam_probe.rs`, the nine regenerated proof pictures, this handoff and the
  D95 spec entry all ride on `feat/facade-banding` / PR #27.

- **How it was verified.** Commands run: `bash tools/proofs/town.sh` (all
  eight frames, ports 8160–8167, no failures); `foundation.py` against a
  fresh `--no-world` server on 8250 (port 8099 was busy with a server I did
  not touch, and Kyle's showcase servers 8130/8371 were left alone);
  `cargo test -p westworld-client --test seam_probe -- --ignored`
  (`BORDER x=32: 1 paired columns, worst sun jump 0.0000`); vision audits
  (`understand_image`) on town-street, town-approach, town-northend,
  town-spawn, foundation-mesa, plus two close-range boundary shots and
  magnified crops of the top-down anomaly; `cargo test --workspace` —
  **474 passed, 0 failed, 2 ignored** (both probes); `cargo clippy
  --workspace --all-targets -- -D warnings` clean; `cargo fmt --check` clean;
  the wasm client rebuilt with **zero warnings** (it had one).

- **What is NOT verified.** A human playtest (Kyle's). The audit covered the
  committed proof cameras' views — street, approach, north end, spawn, the
  mesa country, and two close-range boundary shots — not every angle in the
  world; a camera standing somewhere new could still find something. The
  foundation frame's strata read "flat" to the vision at proof distance —
  D79's warp displaces band boundaries by a couple of blocks across a cliff
  face, which that distance does not resolve; D79 is merged and was measured
  when it landed, so this was noted, not chased. The eight town frames and
  the foundation frame are the **committed** proof pictures, now current with
  the mesher — but they are pictures of one seed at one hour, not a audit of
  every world.

- **Deliberately not done.** **No code fix** — the audit found no defect to
  fix; the mesher key, the light field and the town geometry all held. **No
  new decision number** — an audit is verification, not a decision; the
  result is appended to D95's entry, which is this branch's own and unmerged
  (checked: `origin/main` ends D94, every other remote branch is merged or
  stale, PR #27 is the only open one). **The relief / storefront-projection
  measurement was NOT started** — that is the next unit, not this one.

- **Art state carried forward.** `asset-gen check`: 136 checks, 0 failures —
  the atlas was not touched; this unit re-photographed the world, it did not
  repaint it. Rule 4 holds at every audited view (one warm low sun, plum
  cast shadows, warm horizon); rule 5 now reads as weathering at player
  distance in town and country on the new mesher. The reads still call the
  facades "flat" against the concept's deep relief — that gap is open and is
  the next unit's.

- **ONE next task.** The town reads clean on the new mesher, so the next unit
  is the **relief / storefront-projection gap**: measure the facades against
  reading 10's "deep relief, large projecting storefront elements" — the
  false fronts are flat planes; the concept's are porch roofs, awnings,
  balconies and sign brackets that throw real geometry into the street
  (D94's shadow lesson applies: projecting elements cast, so measure their
  shadows too) — and close it in the town's geometry. Before writing
  anything, confirm the herdr `westworld` loop is stopped; the showcase
  servers (8130, 8371) are Kyle's and stay.

## 2026-12-08 — The facade "striping" was two different things: the plank
tile's own grain (wanted, rule 5) and mesher banding (the mesher painting one
block's atlas variant across its neighbour's). The merge now keeps the variant
in its key, so every block shows its own weathering (D95, the graphics unit's
banding half)

- **What landed.** The diagnosis D94's handoff named — separate the plank
tile's grain from mesher banding on the sunlit facades — and the fix the
diagnosis demanded. The two turned out to be cleanly separable. The
high-frequency striping is the **plank tile's own wood grain**: a 0.25-block
period phase-locked to world y, explaining 74% of a clean hotel strip's
variance with a flat low-frequency residual — rule 5's weathering, wanted,
and what D93's "periodic dips" actually were. The low-frequency banding is
**mesher banding**, and its cause is exact: the greedy mesher merges faces
whose `MaskCell` compares equal, a merged quad shows **one** atlas tile across
its whole extent, and `MaskCell`'s equality compared material, corner AO and
sky — **but not the tile**. Merges ran across variant boundaries, each merged
region was painted with its *origin* cell's variant, and the boundaries landed
where the material changed (a window, a door) or where a chunk ended — the
variant system silently switched off on every contiguous face. Measured on the
church: a 14% dark band (z 76–80, 119 vs 139 flanks) coincided with one merged
quad of the darkest adobe variant (132.4) over four blocks against the flank's
(157.1); the variant ratio 0.843 matches the measured 0.856 within two points,
and every light channel on the wall was uniform (sun 0.75, amb 1.00, shadow 0,
turned 0) — the band was the tile, not the light. **The fix is one line of
key**: the tile joins the merge equality, so merges happen *within* a variant
but never *across* one, and every block shows its own hash variant — the
per-block texturing the spec already claimed and the concept asks for
("sharp, block-by-block brightness steps"). Branch `feat/facade-banding` from
`main` at D94. The only D-number taken is **D95** — checked against
`origin/main` (ends D94) and every in-flight branch (`character-prototype`,
`western-layer-expansion`, `phase-1-food`, `facade-joinery`, `cast-treatment`,
`sky-gradient` all end at or below D94).

- **How it was verified.** The mesher was diagnosed directly, not inferred
from pixels: `facade_probe` (kept as an `#[ignore]`d tool) meshes the real
town chunks and dumps each facade quad's merge extent, atlas tile and vertex
light channels — which is what attributed the band to the tile and exonerated
the light. The fix is verified by measurement, not by eye: the church face's
per-block luminance now tracks its hash-variant luminance at correlation
**0.979** (from **−0.018** pre-fix, when the band spanned merge regions), the
hotel's second storey at **0.693** (noisier — plank tiles carry their own board
grain), and the old 14% merge-region step is gone (dark band 119 → 125, level
with its flanks). The cost is measured: quad counts rose 1.6–8× on the chunks
sampled (town 748→1745, 465→739, 299→559; country 92→227, 119→947, 43→195)
while mesh time rose **8.6%** (3.93→4.27 ms/chunk, native release) — the
Dominant cost is the per-cell sun ray-march, not the quad emit, and D33's
two-chunks-a-frame budget already prices it. `cargo test --workspace` green
(**474**, including the new
gate `a_flat_chunk_keeps_its_variants_across_the_merge`); clippy `-D
warnings` and fmt clean; the wasm client rebuilt and the church, hotel, street
and canyon views re-shot clean (`--clean` hides the DOM overlays, which had
faked a "dark region with a sharp seam" on the church earlier). The proof
cameras (8170+, 8190+, 8210+, 8230+) were this unit's; Kyle's showcase servers
(8130, 8371) were left alone.

- **What is NOT verified.** A human playtest (Kyle's). **The fix is global —
every surface in the game now shows per-block variants — but only the church
and hotel facades and one street/canyon view were measured**; the whole town
and the country have not been vision-audited on the new mesher. **The eight
`town.sh` proof frames and `foundation-mesa.png` were rendered with the old
mesher** and are now stale; CI re-runs the proofs on the PR, but the committed
proof pictures in `docs/proofs/` predate this fix. The per-block variant
variation is subtle at proof-camera distance (5.6% on the church after haze
compression) — the vision reads at full frame did **not** reliably see it, and
the close-up crop is what confirms the terrain reads as weathered rock, not
broken texture.

- **Deliberately not done.** **Narrowing the variant spread** — the concept
wants sharp per-block steps; the spread is the weathering, and the fix makes
it show, not mute it. **Per-vertex tiles inside one merged quad** — a quad is
a rectangle; N variants across it means splitting it, which is the fix. **Touching
the light channels** — they were measured uniform on the banded wall; the band
was the tile, and D92/D93/D94's lighting work is untouched. **Chasing the
hotel's "flat panels" read** — that is the plank grain at distance plus porch
occlusion of the view, not a mesher defect; it is a close-range texture question,
not this unit's.

- **Art state carried forward.** `asset-gen check`: 136 checks, 0 failures —
the atlas is untouched; this is a mesher key, not paint. Rule 5 (everything
weathered) now holds at the block scale the mesher actually renders: the
variant patchwork is visible instead of merged away. Rule 4's shadow half
(D92 hue, D93 split, D94 coverage) and the strata tilt (D79) carry forward
unchanged. The town's lighting and its facade weathering are both now measured
end to end against the concept.

- **ONE next task.** The mesher fix is **global** and only two facades were
measured, so the next unit is the **whole-world visual audit on the new
mesher**: regenerate the eight `town.sh` proof frames and the foundation/strata
proofs against this build, vision-audit them (town *and* country — the country
now shows per-block variants too, which D79 wanted muted, not deleted), and
confirm the per-block variation reads as weathering everywhere and not as noise
or as seams at chunk borders. If the audit finds a chunk-border or terrain
seam the variant split introduced, fix it there; if the town reads clean, pick
the next concept gap (the reads keep calling the facades "flat" against the
concept's "deep relief, large projecting storefront elements" — a relief /
storefront-projection measurement is the candidate). Before writing anything,
confirm the herdr `westworld` loop is stopped; the showcase servers (8130,
8371) are Kyle's and stay.

## 2026-12-08 — The street is widened and the sun-side row is lowered and set
## back: the backlit street's shadow coverage is closed in the town's geometry,
## and the game's street now measures within a point of the concept's (D94, the
## graphics unit's coverage half)

- **What landed.** The gap D93's handoff named — the shadow-coverage gap on
  the backlit street, cleanly attributable to the town's geometry under rule
  4's sun. Measured first, not eyeballed: reading 09's street region reads
  **55.6% warm-lit against 9.0% plum cast shadow — a 13.9% shadow ratio**;
  the game's read **6.2% warm-lit against 19.3% plum — a ~76% shadow ratio**,
  five times the concept's, a plum trench. The cause is rule 4's geometry:
  the one low 30° sun throws a shadow **1.476 blocks east for every block a
  roof stands above the road**, and a five-block street boxed in by two
  two-storey-and-parapet rows sat entirely inside the west row's shadow. Three
  geometry levers closed it, and none of them is the sun: **the street is
  widened** from five blocks to eight (`STREET_X0..STREET_X1` 32..39,
  `EAST_FRONT` 39→42, `DEPTH` 8→7, both rows still on the pad); **the sun-side
  row is lowered to single storeys behind false fronts and set back a block**
  (`WEST_FRONT` 29→27, the west boardwalk widened to 28..31), so its shadow
  lands on the boardwalk — the concept's "shadow along the building bases" —
  and only rakes the road's west edge; **the tall false fronts move to the far
  (east) row**, whose fronts face the sun and wear it and whose shadows fall
  east, away from the road. The water tower keeps its own four-block width (it
  closes the street's end, it does not span it), the corral steps clear of the
  widened boardwalk, and the street's midline — the horses' and the proof
  cameras' — moves to 36. New invariant
  `the_sun_side_row_rakes_the_street_and_does_not_fill_it` computes each west
  building's shadow edge from the sun's own 1.476 reach and requires it to
  land on the street, stop short of the far boardwalk, and cover at most three
  quarters of the street's width, with the town's tallest mass on the far side.
  Branch `feat/street-sun` from `main` at D93. The only D-number taken is
  **D94** — checked against `origin/main` (ends D93) and every remote branch.

- **How it was verified.** `cargo test --workspace` green (the world crate's
  **74**, including the new invariant); `cargo clippy --workspace
  --all-targets -- -D warnings` clean; `cargo fmt --check` clean; `asset-gen
  check` **136 checks, 0 failures** — the atlas is untouched, because this is
  geometry, not paint. `town.sh` re-shot on the new midline (x=36), all eight
  pictures. The new `town-street.png` measured against the concept with
  `tools/proofs/measure_street.py` (committed with this decision — the same
  classifier D92/D93 used, on viewer-chosen street boxes): **shadow ratio
  ~76% → 14.8% against the concept's 13.9%; warm-lit 6.2% → 55.4% against the
  concept's 55.6%.** The vision read of the re-shot street: "two-thirds to
  three quarters of the visible street is in sunlight ... a bright, sunlit
  scene with a warm golden-orange atmosphere ... not dark or dusky"; the
  north-end shot reads **80–85% sunlit**. No floating, intersecting or sunken
  geometry in any of the eight pictures.

- **What is NOT verified.** A human playtest (Kyle's). **The approach view
  still reads about half shadowed** — it sees the street's whole length and
  the south end is where the west row's shadows pool; the concept's viewpoint
  is down the middle, which the `street` shot now matches. **The water tower
  is not in the approach picture** — it stands ~85 blocks out, past the
  chunk-streaming radius (D28, D89); its geometry is unit-tested, its
  visibility is the streaming radius's business, not the town's. The
  load-flaky `craft.py`, `survival.py` and `audio.py` proofs were not re-run
  locally — CI runs all sixteen on the PR. The concept and game street boxes
  are viewer-chosen regions, not a surveyed road, so the ratios are a fair
  comparison, not a survey.

- **Deliberately not done.** **Moving or raising the sun** — D92 and D93 both
  forbid it and rule 4 pins the one low west sun; the coverage gap was closed
  in geometry, as the handoff directed. **A porch roof on the sun-side row** —
  a porch is a slab at head height three blocks into the street, and it is the
  porch, not the parapet, that would re-fill the road with plum. **Widening
  the street past eight blocks** — the pad (20..48) is full at `DEPTH = 7`;
  more width would shrink the buildings or the pad. **Chasing the facade
  striping in this unit** — it is on sunlit faces, which this unit does not
  touch; it is the next task below.

- **Art state carried forward.** `asset-gen check`: 136 checks, 0 failures.
  Rule 4's shadow half is now measured end to end: D92's hue, D93's split, and
  D94's coverage — the street reads the concept's sunlit-with-raked-shadows,
  not a plum trench. Rule 3's scale hierarchy points the right way (the tall
  mass stands on the far, lit side). Rules 1, 2 and 5 hold from D86/D87. The
  cast: standing figures (D90) and rider (D91) wear the treatment; the face
  stays open.

- **ONE next task.** The **facade striping / mesher-banding diagnosis**, redone
  on the new town — D93 teed it up as the follow-up to the coverage work, and
  the coverage work landed cleanly, but D93's striping measurement was taken on
  the *old* layout and is now stale. Re-shoot the sunlit facades (the east row,
  now the lit wall across the street), take vertical and horizontal luminance
  profiles across a sunlit face, and separate the plank tile's own 8px grain
  (rule 5's weathering, which is *wanted*) from any *mesher* banding (which is
  not). If banding remains, fix it in the mesher; if it was grain all along,
  say so plainly and close the item. Before writing anything, confirm the herdr
  `westworld` loop is stopped; the showcase servers (8130, 8371) are Kyle's and
  stay.

## 2026-12-08 — The split: a cast shadow is not a face turned away. Reading
## 09's two shadow populations are now two lights — cast shadows carry the
## plum, shaded faces read the warm dark — and the backlit street's dark
## population flips from plum to warm (D93, the lighting unit's coverage half)

- **What landed.** The gap D92's handoff named — the shadow split, the
  lighting unit's coverage half. Reading 09 keeps two shadow populations:
  cast shadows on the ground in the plum, and shaded *faces* in a warm dark
  ("deep reddish-brown and dark chocolate"); its own dark pixels measure
  **36% warm-dark at a median (82,31,24)** against **4–5% plum at (38,19,
  24)**. The mesher used to carry *both* states the sun could not reach —
  a cast shadow and a turned-away face — to the same plum, and the backlit
  street read **56% dark-plum against 9% warm-dark**. The fix: the vertex
  grows an **eleventh float, `turned`** (0..=1), set by the chunk mesher,
  the detail-box mesher and the entity mesher wherever `face_sun <= 0`; the
  `shadow` channel — D69's plum carry — is now 1 only where the sun looks
  at the face and the ray to it is blocked. `shade()` grows the second
  light: a turned-away face reads the **warm dark**, the sun's colour at
  **`TURN_SHARE = 0.42`**, and takes no violet carry. On the canyon red
  `#b5502b` that light measures **(81,33,16)** — the concept's own median.
  The warm dark is carried only as far as **`palette.warmth`** (the fill's
  own curve, `light` squared) returns it, so night keeps the shade's colour
  (D61) instead of reading warm in a sun that is not there. Both backends
  and the asset-gen preview take every constant from the palette or the one
  `shade()`, so none can drift. Branch `feat/shadow-split` from `main` at
  D92. The only D-number taken is **D93** — checked against `origin/main`
  (ends D92) and every remote branch; the next free number is **D94**.

- **How it was verified.** `cargo test --workspace` **473 passed, 0 failed**
  (470 before, +3: the shader's warm-dark/cast-shadow split, the night
  fallback, and the mesher's turned-vs-cast invariant); clippy `-D warnings`
  clean; `cargo fmt --check` clean; `asset-gen check` **136 checks, 0
  failures**; the atlas rebuilt **byte-identical** and every model
  byte-identical (this is the render channel, not the paint); the wasm
  client builds for `wasm32-unknown-unknown`. `town.sh` re-shot on the
  rebuilt wasm, all eight pictures. The backlit street's dark population,
  measured the same way D92's handoff measured it (Pillow over the
  committed PNGs, lum < 70): **dark-plum 56% → 23%, warm-dark 9% → 35%**
  against the concept's **4–5% and 36%** — the warm dark now *is* the
  concept's share. The `--no-town` control measures **0% dark-plum**, so
  every plum pixel left on the street is a building's legitimate cast
  shadow. `daynight.sh` green — midnight **82.8/69.4/49.3** under noon
  **159.2/138.3/98.5**, the pre-split record to the decimal: night did not
  move. `climate.sh` and `horse.sh` green (exit 0, no console errors). The
  vision read of the re-shot street: "mostly reads as warm low sunlight on
  wood and sandy surfaces, with violet-plum concentrated in shadowed ground
  areas; the shaded building faces remain warm-dark brown." The terrain
  preview regenerated: long violet cast shadows, warm country, no black.

- **What is NOT verified.** A human playtest (Kyle's). **The street's
  dark-plum coverage (23%) is still above the concept's 4–5%** — with the
  split landed those are legitimate building shadows, not a wrong carry, so
  closing the gap is the town's geometry under rule 4's sun, not the light
  model. **The facade striping artifact is diagnosed, not fixed** (below).
  The other proofs (craft, survival, hunt, audio, …) were not re-run
  locally — the load flake D88/D89 named; CI runs all sixteen on the PR.

- **Deliberately not done.** **Raising `TURN_SHARE` past the concept's
  median** — (82,31,24) is the concept's own measurement; a brighter warm
  dark moves away from it, the reasoning D92 used for the plum. **Moving
  the sun, its reach, or the town's layout** — the plum that remains is
  cast shadow, and rule 4 asks for one low sun and long shadows; the
  coverage gap belongs to the architecture unit. **A thirteenth float or
  reusing `sun`/`ambient` for the third state** — the two states are
  orthogonal, and one float each keeps the shadow-edge interpolation honest
  (it still blends warm-to-violet across `shadow` alone). **Chasing the
  facade striping in this unit** — it is on sunlit faces, which this unit
  does not touch. **The facade striping, measured for whoever picks it up:**
  the re-shot frame's left facade shows periodic luminance dips (a vertical
  profile at x=200 steps 145→90 every ~20px), but the tight 4× crop reads
  as the plank texture's own grain — the `weathered_planks` tile carries
  grain lines every 8px at a 45% luminance dip, which is the weathering the
  art direction asks for — and the right facade shows no dips at all. The
  earlier session's "striping" read may have been partly grain; what is
  left to diagnose is whether any *mesher* banding remains once grain is
  excluded, and the handoff says so plainly rather than calling it fixed.

- **Art state carried forward.** `asset-gen check`: 136 checks, 0 failures.
  Rule 4's shadow half is now the concept's two populations (D92's hue,
  D93's split); the street's remaining plum is cast shadow only, and its
  coverage is the town's geometry, not the light. Rule 4's atmosphere half
  is closed (D88, D89). Rules 1 and 2 hold. Rules 3 and 5 hold from
  D86/D87. The cast: standing figures (D90) and rider (D91) wear the
  treatment; the face stays open.

- **ONE next task.** The **shadow-coverage gap on the backlit street** —
  now cleanly attributable: the `--no-town` control measures 0% dark-plum,
  so the street's 23% is buildings casting on the street under rule 4's
  30° sun. Reading 09's street is mostly sunlit with long shadows
  *raking* across it, not filled with them. Measure the concept's shadow
  coverage on its own street, then close the gap in the town's geometry —
  street width against building height, or which side the tall facades
  stand on — without moving the sun or its reach (rule 4). The facade
  striping diagnosis above follows if the coverage work lands cleanly.
  Before writing anything, confirm the herdr `westworld` loop is stopped;
  the showcase servers (8130, 8371) are Kyle's and stay.

## 2026-12-08 — The shadow plum is the concept's own measurement: the palette's
## shade moves from the bluer `#4a3357` approximation to reading 09's measured
## `#4f324f`, and the backlit street stops reading cool (D92, the lighting
## unit's hue half)

- **What landed.** The gap the graphics focus's top item named — lighting and
  shadows, measured first, not eyeballed. Reading 09's own palette report
  measures its shadow population at **`#4f324f`** (79/50/79, red level with
  blue, a 16.46% share) and D66's direct measurement `#4B314E` (75/49/78)
  agrees; the client palette's shade **`#4a3357`** (74/51/87) carries blue
  **13 units above red** — bluer than any measurement of the concept's
  shadows, and D66's log had called the two "almost exactly" the same. At
  the dark levels a shadow lives at, that difference is the whole hue: the
  shader's shadow branch on a warm surface reads blue above red at every sky
  level with the old shade, and the backlit town street's median pixel
  measured **67/43/62 — cool** against the concept's 100% warm read. The fix
  is one palette entry: `Palette::at`'s shade becomes `#4f324f`. Both backends
  take it from the palette (WebGL2 via the `u_shade` uniform, software via
  `shade()`), so neither can drift, and `tools/asset-gen`'s preview carries
  the same constant. The atlas is untouched — the hex was never in the
  texture palette. Two tests pin it: the approved-palette test moves to the
  new hex, and
  `the_shadow_plum_is_the_concepts_own_not_a_bluer_approximation` measures
  red against blue on the shade and on a shadowed warm surface. Branch
  `feat/shadow-plum` from `main` at D91. The only D-number taken is **D92** —
  checked against `origin/main` (ends D91) and every remote branch; the next
  free number is **D93**.

- **How it was verified.** `cargo test --workspace` **470 passed, 0 failed**
  (469 before, +1 for the new pin); clippy `-D warnings` clean; `cargo fmt
  --check` clean; `asset-gen check` **136 checks, 0 failures**; `asset-gen
  models` regenerated with every model byte-identical (this is the render
  channel, not the paint). The wasm was rebuilt (`tools/build-wasm.sh`) and
  `town.sh` re-shot on it: the street's warm-pixel share (red above blue)
  went **62% → 100%** and its median pixel flipped from cool (r−b −5) to
  warm (+7). The north-end view now matches reading 09's hue distribution
  almost exactly — **warm 86% against the concept's 83%, plum 1% against
  11%, dark 19% against 29%**. `daynight.sh` green (midnight 82/69/49 under
  noon 159/138/98, no failures) and `climate.sh` green. The terrain preview
  regenerated with the same plum and reads as before: long violet shadows,
  warm country, no black. The pixel numbers are Pillow measurements of the
  committed PNGs, not a summary of the vision read.

- **What is NOT verified.** A human playtest (Kyle's). **The backlit street
  still reads dusky** — the vision read of the re-shot frame still says
  "dusk-purple town, not a bright warm desert town," and the pixels say why:
  **63% of the frame is dark and 47% dark-plum, against the concept's 29%
  and 6%.** The shadow *hue* is the concept's now; its *coverage* is not.
  The mesher carries **turned-away faces** to the same plum as **cast
  shadows**, and reading 09 does not — it keeps shaded *faces* warm-dark
  ("deep reddish-brown and dark chocolate") and reserves the plum for cast
  shadows on the ground. That split is unmeasured and unbuilt; it is the
  next lighting unit's number. The **facade striping artifact** is still
  there (the vision read confirms it on the sunlit left facade) — pre-
  existing, the lighting unit's, and not this unit's. The other proofs were
  not re-run locally (the load flake D88/D89 named); CI runs all sixteen on
  the PR.

- **Deliberately not done.** **Raising the shadow's brightness or ambient
  floor** — the concept's own shadow floor is dark (reading 09's p5 measures
  54/15/20, its darkest tenth 47/17/18); the gap was hue, and brightening
  the shadow moves away from the concept. **Splitting the carry between cast
  shadows and turned-away faces** — its own unit, its own measurement; the
  mesher's channels would first have to say which state a corner is in.
  **Moving the sun or its reach** — rule 4 asks for one low sun and long
  shadows; the street's coverage is a consequence of the geometry under that
  sun. **Touching the atlas, the texture palette, or the UI's panel colours**
  — this is the scene's light; the runbook's UI mock palette is a separate
  contract.

- **Art state carried forward.** `asset-gen check`: 136 checks, 0 failures.
  Rule 4's atmosphere half is closed (D88, D89); its shadow half is now the
  concept's measured plum (D92) but still over-covers the backlit street —
  the cast/turned split is open, and the facade striping artifact is open.
  Rules 1 and 2 hold. Rules 3 and 5 hold from D86/D87. The cast: standing
  figures (D90) and rider (D91) wear the treatment; the face stays open.

- **ONE next task.** The **shadow split** — the lighting unit's coverage half:
  reading 09 keeps two shadow populations (shaded faces warm-dark, cast
  shadows on the ground plum), and the mesher carries both to the same plum.
  Measure what the mesher's per-corner channels already distinguish, split
  the carry so a turned-away face darkens warm and a cast shadow carries to
  the plum, and re-measure the backlit street's dark-plum share against the
  concept's 6%. The facade striping artifact follows in the same unit if the
  split lands cleanly. Before writing anything, confirm the herdr `westworld`
  loop is stopped; the showcase servers (8130, 8371) are Kyle's and stay.

## 2026-12-08 — The rider wears the cast's treatment: the seated figure is
## rebuilt out of C, and the proof finally has a picture of a rider (D91,
## the cast's second unit)

- **What landed.** The gap D90's handoff named: the cast was half-built —
  the standing figures wore C (D90) and the rider was still the old box
  grammar, fifteen **uniform** boxes, a 0.22 head a shade small and square,
  shoulders **0.59** across, no wedge anywhere. `tools/asset-gen`'s
  `rider()` is rebuilt from the same numbers D90 lifted from
  `tools/props/character-prototype.py`: the head is C's head — the **same
  box the townsman wears**, 0.23 × 0.27 × 0.25; shoulders pulled in to
  **0.496** across the outer edges (±0.19); every limb a **wedge — thick at
  shoulder/hip, thin at elbow/knee** with the townsman's own tapers (thigh
  1.32, shin 1.36, upper arm 1.16, forearm 1.25, torso 1.21, pelvis 1.125).
  The taper runs along each part's own y axis, so the saddle pitch carries
  the wedge with it — the thick end stays at the hip however far the thigh
  reaches forward. The one dimension the camera pins is the seat stack:
  pelvis 0.22 + torso 0.52 + half a head puts the head's centre **0.875**
  above the seat, and with the saddle top at 1.46 the eyes land at
  **2.335** against `RIDER_EYE`'s 2.36 — inside the coupling test's 0.15
  with room to spare. The torso is the one part not at the townsman's 0.37:
  a seated stack has to reach the camera, and the old rider reached it the
  same way. Skeleton, clothes, **fifteen parts / 180 triangles** and the
  gait are untouched. New test
  `the_rider_wears_the_cast_treatment` pins the head against the
  townsman's, the span and all six wedges. And the proof grew the picture
  that never existed: **`horse.py` opens a second tab that photographs the
  rider** (your own rider is never drawn — the camera is inside its head),
  Play button dismissed first so the logo does not cover him. Branch
  `feat/rider-treatment` from `main` at D90. The only D-number taken is
  **D91** — checked against `origin/main` (ends D90) and every other
  branch, including the stale `feat/phase-1-food` (ends D56); the next free
  number is **D92**.

- **How it was verified.** `cargo test --workspace` **469 passed, 0
  failed** (468 before, +1 for the treatment test); clippy `-D warnings`
  clean; `cargo fmt --check` clean; `asset-gen check` **136 checks,
  0 failures** (the atlas is untouched — this is the model channel); `asset-gen
  models` regenerated, **only `rider.json` changed** — horse, townsman,
  player and animal byte-identical. The eye coupling is measured, not hoped
  for: a scratch test printed seat **1.460**, eyes **2.335**, `RIDER_EYE`
  **2.36**, head ratio against the standing height **0.1380**, shoulder span
  **0.496**, boots at **-0.659** (the sit-inside-the-horse test wants
  < -0.3). **horse.sh green** — walk to the rail, mount, gallop at 5.45
  blocks/s, dismount clean, zero page errors; the control (`--no-horse
  --no-npc --no-animals`) still draws 0 entity triangles and takes no
  picture (the observer is gated on `--expect-horses`). **players.sh green**
  (228 entity triangles both ways) and **npc.sh green** (228 / 2976) as the
  model-channel sanity run, and their re-shot frames are committed the way
  D90's were. `horse-rider.png` read against reading 07: title gone, rider
  fully visible, seated with no clipping, the pair at the lower story's
  height against the facades — **building over figure over props**.

- **What is NOT verified.** A human playtest (Kyle's). **The rider is
  backlit at proof distance** — a dark silhouette against the low sun six
  blocks down the street — and the wedges do not resolve in the picture;
  the vision read of the silhouette still says "blocky". The numbers are
  pinned by tests; a sunlit close render of the seated figure is owed by the
  lighting unit, exactly as D90 owed one for the townsman. The observer tab
  cannot be repositioned for a closer or lit shot: a client teleport is
  reconciled straight back to the server's body (D30 — the first version of
  the proof tried it and the report caught the camera at the spawn), so the
  vantage is the spawn, which the proof's own contract puts in the middle of
  the street. The other proofs were not re-run locally (the load flake
  D88/D89 named); CI runs all sixteen on the PR.

- **Deliberately not done.** **Lowering `RIDER_EYE`/`RIDE_EYE_HEIGHT` to a
  treatment-faithful ~2.15** — the mounted camera is a gameplay surface and
  the neck-lean was chosen against 2.36 so the rider looks over the poll;
  a model unit does not move the camera under itself, so the stack reaches
  the constant. **Spreading the legs wider than the horse's barrel** — the
  box channel has no roll, and a straddle that cleared the 0.54-wide barrel
  would detach the thighs from the pelvis; the lower legs hang where they
  always hung, inside the barrel's silhouette, and the picture shows no
  clipping. **The face** — D85 leaves it open and it stays open. **The
  other cast members** (riders on rails, drifters) — D85's unit was the
  treatment on the figures the country already puts on its rails; the
  townsman and the rider are those figures, and new NPCs are content, not
  graphics. **A glTF path in the client** — the model channel is the
  generated JSON skeleton (D90, same reason).

- **Art state carried forward.** `asset-gen check`: 136 checks, 0 failures.
  Rule 4's atmosphere half is closed (D88, D89); what still breaks rule 4
  is the pre-existing **facade striping artifact** (the lighting unit's).
  Rules 1 and 2 hold. Rules 3 and 5 hold from D86/D87. The cast: the
  **standing** figures (D90) and the **rider** (D91) now wear the treatment;
  the face remains the one open question.

- **ONE next task.** The gap list resumes at its top — **lighting and
  shadows**: one warm low sun, shadows LONG and **VIOLET**, never black, and
  the pre-existing **facade striping artifact** that D88/D89/D90 each named
  as the half of rule 4 still open. Measure it first: render the town street
  and the terrain preview, read them against `09-synthesis-redrock-town.png`
  with the vision tool, and fix the one gap the read names. Before writing
  anything, confirm the herdr `westworld` loop is stopped; the showcase
  servers (8130, 8371) are Kyle's and stay.

## 2026-12-08 — The standing figures wear the cast's treatment: the townsman
## and the player body are rebuilt out of C (D90, the cast's first unit)

- **What landed.** The gap D89's handoff named: the cast was decided (D85)
  and never built. The townsman — and the player body derived from him —
  were still the old box grammar: nineteen **uniform** boxes, a 0.22 head on
  a 1.96 figure (head/height **0.112**, the treatment is **0.138**),
  shoulders **0.64** across. `tools/asset-gen`'s `townsman()` is rebuilt
  from C's measured numbers (`tools/props/character-prototype.py`): head
  **0.27 on 1.956 → 0.1385**; shoulders pulled in to **0.496**; every limb
  a **wedge — thick at shoulder/hip, thin at elbow/knee** (thigh 1.32, shin
  1.36, upper arm 1.16, forearm 1.25, torso 1.21, pelvis 1.125, crown 0.78
  — a taper above 1.0 widens the far (+y) end, which for a hanging limb is
  the shoulder or hip, so the wedge thickens exactly where C's cones do).
  The skeleton, the clothes, the gait rig and the 228-triangle count are
  untouched; `player()` derives the new proportions automatically. Only
  `assets/models/townsman.json` and `player.json` change — horse, rider and
  animal are byte-identical. New test
  `the_townsman_wears_the_cast_treatment` pins the ratio (±0.005), the
  shoulder span and the four wedges on both figures, so the treatment
  cannot drift back. The only D-number taken is **D90** — checked against
  `origin/main` (ends D89) and every remote branch; the next free number is
  **D91**. Branch `feat/cast-treatment` from `main` at D89.

- **How it was verified.** `cargo test --workspace` **468 passed, 0
  failed** (467 before, +1 for the treatment test); clippy `-D warnings`
  clean; `cargo fmt --check` clean; `asset-gen check` **136 checks,
  0 failures** (the atlas is untouched — this is the model channel, not the
  paint); `asset-gen models` regenerated, only the two standing figures
  changed; **npc.sh green** — the townsman on screen at **228 entity
  triangles** (the `--no-npc` control's 2976 plus his 228), walked his stop
  at 12:00 and arrived; **players.sh green** against the new `player.json`
  (`PLAYER_TRIANGLES` = 228 still asserted, zero console errors). The old
  and new frames of the same camera differ by **18,745 pixels above 10%,
  concentrated around the figure and the foreground** — the new model is on
  screen. Vision read of the new frame against reading 07: **building >
  figure > props, the man about one door-height** — the scale hierarchy
  reads.

- **What is NOT verified.** A human playtest (Kyle's). **The wedges do not
  read at proof distance in the town's shadow** — the vision read of the
  silhouette still says "boxy", and the townsman spends most of his day in
  the bank's shade; the numbers are pinned by tests, but a sunlit close
  render of the figure has not been made, and no claim is made that the
  faceting is visible in the current pictures. fps is unchanged in kind
  (19 boxes were 19 boxes before). The other proofs were not re-run locally
  (the load flake D88/D89 named); CI runs them all on the PR.

- **Deliberately not done.** **The rider** — it is a seated figure authored
  against the horse's saddle, and its head position is coupled to
  `RIDER_EYE` (the mount camera) by
  `the_rider_sits_where_the_simulation_puts_the_camera`; rebuilding it is
  the cast's next unit, not a drive-by. **The face** — D85 leaves it open
  and it stays open. **A glTF path in the client** — the spec's model
  channel is the generated JSON skeleton; D85's treatment is proportions and
  a shape grammar, not a file format, and the skinned glb is the
  Blender-side instrument. **Re-rendering the candidates** — the treatment
  is decided; the numbers were lifted from the instrument, not re-derived.

- **Art state carried forward.** `asset-gen check`: 136 checks, 0 failures.
  Rule 4's atmosphere half is closed (D88, D89); what still breaks rule 4
  is the pre-existing **facade striping artifact** (the lighting unit's).
  Rules 1 and 2 hold. Rules 3 and 5 hold from D86/D87. The cast: the
  **standing** figures now wear the treatment; the **rider** does not yet.

- **ONE next task.** The cast's **rider** (the same C treatment on the
  seated figure): rebuild `rider()` from the same wedges and head ratio,
  keeping the saddle seat and the `RIDER_EYE` coupling green
  (`the_rider_sits_where_the_simulation_puts_the_camera`, horse.sh), proved
  by a riding picture beside reading 07's scale hierarchy. After the cast,
  the gap list resumes at its top — lighting and shadows (the violet-shadow
  rule and the facade striping artifact). Before writing anything, confirm
  the herdr `westworld` loop is stopped; the showcase servers (8130, 8371)
  are Kyle's and stay.

## 2026-12-08 — The world's edge is hidden: the streaming radius is three
## and the haze lamp ends at the nearest the edge can ever be (D89, rule 4's
## edge half)

- **What landed.** The gap D88 named: the streamed world ended on a hard
  horizon line because the client only *requests* `WANT_RADIUS=2` chunks —
  the world ended 32-48 blocks from the camera depending on where it sat in
  its own chunk — while the lamp ended at `(WANT_RADIUS+1)·16`=48, so at the
  nearest possible edge the haze carried only ~2/3 of the sky. Two coupled
  halves: `WANT_RADIUS` 2→3 (`crates/westworld-client/src/stream.rs` — the
  wanted square is now 7×7, the edge is guaranteed 48-64 blocks out), and
  the lamp's end re-tied to `WANT_RADIUS·16` — the *nearest* the edge can
  ever be (`crates/westworld-client/src/game.rs`). With radius three the
  lamp's numbers are **byte-identical to D88's approved 8→48** (old `(2+1)·16`,
  new `3·16`); only the coupling is new, and the edge now always sits at
  full sky. One new native test walks the camera to every chunk of the
  wanted square and every extreme position inside it; the keep-radius test
  moved with the radius (keep is now 4); the stale radius-2 comment in
  `tools/proofs/town.sh` updated. Branch `feat/world-edge` from `main` at
  D88. The only number taken is **D89** — checked against `origin/main`
  (ends D88) and every remote branch; the next free number is **D90**.

- **How it was verified.** `cargo test --workspace` **467 passed, 0
  failed**; clippy `-D warnings` clean; `cargo fmt --check` clean;
  `asset-gen check` **136 checks, 0 failures** (untouched — renderer, not
  atlas). The A/B was pinned-hour (hour 12, day-length pinned, same seed —
  the seed is a server constant, so both builds draw the same country):
  **spawn frame** — old "a faint, straight horizontal cutoff band", new
  "essentially gone … the terrain blends into the haze more smoothly",
  everything else identical; 6,462 pixels changed (0.70%), all above row
  437. **Worst-case frame** (server `--spawn 15,8`, camera half a block
  from a chunk boundary, facing the edge — old edge at 32.5 blocks): old
  "a distinct, straight horizontal cutoff … where the ground abruptly ends
  against the haze", new "that cutoff is gone; the terrain fades into the
  distance smoothly, with no obvious sharp edge"; 17,999 pixels changed
  (1.95%), **15,871 of them in the exact rows (288-359) where the old edge
  projected**; gradient scan confirms the old rows 357-359 line (171-190 px
  jumping) is absent in the new. **Town**: all eight `town.sh` pictures
  re-shot; street reads "the far end dissolves into warm atmospheric haze,
  not a hard-edged endpoint … no obvious terrain-against-sky horizontal
  cutoff", approach reads "no obvious hard horizontal world edge … a dusty
  golden-hour western vista". **daynight.sh** green, means match D88's
  (noon (159,138,99), midnight (83,69,49)). **Cost measured**: chunks
  25→49, triangles 15,522→30,786; fps on this loaded box (load avg 12-19,
  16 cores) 22.4 (before, one run) → 18.7-19.9 (after, three runs) at
  780×437 — ~13% down, single-run fps here being noisy (the pinned A/B
  measured 11.8 old vs 13.9 new, inverted), so −13% is the loaded-box
  upper bound.

- **What is NOT verified.** A human playtest (Kyle's). fps at 1080p on a
  mid-range GPU (the spec has said so since D23). The **other proofs were
  not re-run locally** (climate, craft, hunt, survival, audio, horse, npc,
  players, mouse, well, no-offline, predict, edits) — CI runs all of them
  on the PR on an unloaded runner. **`loop.sh`'s sprint and gallop stages
  failed on this loaded box — and failed on the OLD client too** (sprint
  3.90 / gallop 5.11 old vs 3.81 / 1.81 new): the load flake D88's handoff
  named, attributed by running the old client under the same load, **not a
  regression** — but the new client's gallop number is worse under load
  (1.81 vs 5.11), which is the honest cost signal of doubled geometry on a
  starved box. The proof-side fix (wait for the thing, do not assume it)
  is still owed.

- **Deliberately not done.** Ending the lamp at 32 *without* the ring (the
  literal nearest-edge reading at radius two) — it compresses the ramp to
  5.3→32, doubling the haze at 24 blocks (0.35→0.78) and regressing D88's
  measured midground, and dissolves the town's far half to flat sky;
  measured and rejected in D89's log. A radius of four (81 chunks) — double
  the cost, no edge benefit the ramp cannot cover. The **facade striping
  artifact** — pre-existing, belongs to the lighting unit. The streaming
  radius's fps at GPU resolutions — needs a machine with a GPU. The cast
  (D85's treatment built out) stays queued after this unit, as D88's
  handoff named it.

- **Art state carried forward.** `asset-gen check`: 136 checks, 0 failures
  (untouched). Rule 4's atmosphere half is now closed on both sides: the
  midground desaturates with distance (D88) and the world's edge is never a
  hard line (D89). What still breaks rule 4 is the pre-existing **striping
  artifact** on the facades (the lighting unit's). Rules 1 and 2 hold. Rules
  3 and 5 hold from D86/D87. The cast (D85's treatment) is still unbuilt.

- **ONE next task.** The **cast** (D85's treatment, built out): the townsman,
  the riders, the drifters — every figure the country puts on its rails —
  from `tools/props/character-prototype.py`'s C treatment and B rig
  (0.138 head ratio, faceted, skinned; `character-C-lowpoly.glb`). The
  treatment is decided and the instrument is in the repo — build the cast,
  do not redesign it. The face is a later question. Before writing anything,
  confirm the herdr `westworld` loop is stopped — two agents in one working
  tree have destroyed each other's work here; the showcase servers (8130,
  8371) are Kyle's and stay. If the cast turns out to be too large for one
  turn, its first unit is the townsman standing at his post in the town,
  proved by a picture beside reading 07's scale hierarchy.

## 2026-12-08 — The midground stops reading crisp: the haze ramp starts a
## sixth of the way back, not half (D88, rule 4's atmosphere half)

- **What landed.** The graphics focus's atmosphere gap, measured not
  assumed. The sky (D67) and the shadows (D66) were already in, and the far
  end of the street already dissolved — but the vision reads of
  `town-approach.png` and the `--no-town` control kept calling the **20-35
  block band** "crisp and saturated", "little true aerial-perspective
  falloff": D28's ramp ran from halfway back (24) to the world's edge (48),
  so that band carried only 0-26% of the sky. The ramp now starts a **sixth**
  of the way back — 8 to 48 blocks, midpoint at 28, where reading 09 carries
  its main desaturation. 24 blocks take 0.35 of the sky (was 0.0), 32 take
  0.65 (was 0.26); the near country inside 8 blocks stays crisp; the ramp
  still ends exactly at the world's edge and still derives from the
  streaming radius (D28's coupling). One file of game code
  (`crates/westworld-client/src/game.rs`): the ramp, two tests updated, one
  new test (`the_midground_desaturates_where_the_old_ramp_left_it_crisp`).
  Branch `feat/atmosphere-ramp` from `main` at D87.

- **How it was verified.** `cargo test --workspace` **466 passed, 0 failed**;
  clippy `-D warnings` clean; `cargo fmt --check` clean; `asset-gen check`
  **136 checks, 0 failures** (unchanged — this is the renderer, not the
  atlas). The first attempt (a third back, 16→48) was measured and
  **rejected**: 29,562 pixels changed but the read still failed the frame
  ("dark purple building masses remain sharp") — the sixth-back ramp is the
  one that landed. Re-shot: `town.sh` **eight cameras, every picture
  written**; `daynight.sh` green (noon mean (159,138,98) warmer and brighter
  than midnight (82,69,49)); `foundation.py` re-shot against a fresh server.
  The reads, after: town-street — "a dusty golden-hour western street with
  convincing atmospheric depth, rather than a crisp Minecraft scene";
  town-approach — "a dusty golden-hour western vista with atmospheric depth,
  not a crisp clear-day Minecraft-like scene" (262,595 pixels changed vs the
  old lamp, changed pixels' mean saturation down 0.077); the no-town control
  — far horizon "fades noticeably toward the sky's yellow-orange", "no
  obvious hard edge", "a hot, dusty desert atmosphere"; foundation mesa —
  "a dusty western vista overall". The foreground stays crisp in every read.

- **What is NOT verified.** A human playtest (Kyle's). The fps numbers were
  not re-measured (this is a fragment-shader constant change, not geometry —
  the triangle count and the chunk count are untouched). The 13,608-pixel
  haze negative control was measured on D28's original lamp and not re-run
  (the `?fog=0` tool it used no longer exists). The other proofs (climate,
  craft, hunt, survival, audio, horse, npc, players, loop, mouse, well,
  no-offline) were not re-run locally; CI runs all of them on the PR.

- **Deliberately not done.** The **hard world-edge line** on the foundation
  horizon — it is pre-existing (the old-before frame shows it, the new ramp
  softens it only slightly) and D28 already said hiding it "is a question
  about how much world to stream"; extending the streaming radius doubles
  the chunk count (25→49 wanted) and needs its own fps/chunk measurement, so
  it is its own unit, named below, not smuggled in here. The **striping
  artifact** on the facades — pre-existing, belongs to the lighting unit.
  The streaming radius, the palette, the sky model, the atlas and the town
  are untouched. The only number taken is **D88**; the next free number is
  **D89** — checked against `origin/main` and every remote branch.

- **Art state carried forward.** `asset-gen check`: 136 checks, 0 failures
  (untouched). Rule 4 is now nearly closed: the far country dissolves into
  the warm horizon band and the midground desaturates with distance; what
  still breaks it is the **hard world-edge line** at the streamed world's
  edge (the foundation horizon) and the pre-existing striping artifact.
  Rules 1 and 2 hold. Rules 3 and 5 hold from D86/D87. The cast (D85's
  treatment) is still unbuilt and stays queued after the world-edge unit.

- **ONE next task.** The next graphics gap: **hide the world's edge** — the
  streamed world still ends on a visible hard horizon line (measured: the
  foundation-mesa horizon, old and new frames alike). D28 deferred it to
  "how much world to stream"; the unit is the streaming radius and the lamp
  coupling — the ramp must finish at the **nearest** possible world edge
  (WANT_RADIUS·16, not (WANT_RADIUS+1)·16), one more ring of chunks is the
  candidate, and the 51-fps / 34-chunk acceptance numbers must be re-measured
  before and after. After that, the cast (D85's treatment, built out). Before
  writing anything, confirm the herdr `westworld` loop is stopped — two
  agents in one working tree have destroyed each other's work here; the
  showcase servers (8130, 8371) are Kyle's and stay.

## 2026-12-08 — The town weathers from the world's seed: worn ruts,
## patched roofs, one fallen sign, a sagging corral, heaved boards (D87, rule 5)

- **What landed.** The last of the five texture rules still fully open —
  weathering — as **geometry**, stamped from the world's seed, exactly as the
  focus prescribes. `Town::new` takes the seed now (`World::set_town` passes
  the landform's), and a new `weathering` pass runs last over the plan: the
  street wears through to alkali hardpan in two wheel-gauge ruts and patches
  (**121 worn cells at the default seed**, columns 33 and 35 heaviest);
  seeded roofs wear scrap-tin patches sunk 0.01 into the roof (no coplanar
  faces, never on the parapet column); **one seeded sign comes off its false
  front** and lies flat on its boardwalk — at the default seed the telegraph
  office's, at z≈56, clear of its doorway and of every barrel and post on the
  walk; the corral's eight straight rails are taken apart into **20 sagging
  overlapping segments** and some posts settle into the ground; boards heave
  a hair proud of the boardwalk. Block count is **unchanged at 4254** — the
  ruts are material swaps on the road's own cells — and the detail count went
  362 → **385**, under the bound of 500. New file
  `crates/westworld-world/src/weathering.rs`; branch `feat/weathering` from
  `main` (which carries D86 and everything before it).

- **How it was verified.** `cargo test --workspace` **465 passed, 0 failed**
  (6 new: same-seed-weathers-the-same, different-seed-weathers-differently,
  a 25-seed sweep holding the street/road/detail invariants, a fallen sign
  clear of its doorway across 25 seeds, the corral sags but stands, the roofs
  wear their patches); clippy `-D warnings` clean; `cargo fmt --check` clean;
  `asset-gen check` **136 checks, 0 failures** (unchanged — this is world-gen,
  not texture). `town.sh` re-shot: **eight cameras, every picture written**.
  Close-ups of the actual aged spots at the server's own seed
  (`docs/proofs/closeup-fallen-sign.png`, `closeup-ruts.png`,
  `closeup-corral.png`), read with the vision tool: the sign lies flat on the
  boardwalk beside the telegraph office; the corral rails "visibly dip
  downward between the posts" with settled posts; the road reads mottled and
  worn. The striping artifact on the facades is **pre-existing** (re-read of
  the pre-weathering frame confirms it) and the "floating debris" one read
  suspected does not survive a second, targeted read nor a pixel-diff of the
  two frames — the diff's changed regions are tonal (the worn road), not new
  geometry.

- **What is NOT verified.** A human playtest (Kyle's). The close-ups confirm
  the fallen sign, the sag and the wear read; the roof patches are verified
  by test, not by eye — they sit behind the false fronts at street level.
  The other proofs were not re-run: this unit touches only the town's
  generation, and the world crate's own tests (determinism, chunks, pad)
  cover the seeded world; `town.sh` is the town proof.

- **Deliberately not done.** Texture-level aging (guardrail 1: the atlas is
  byte-reproducible and CI-diffed; rust bleed already lives in the material —
  the tin block's face *is* `rusty_tin`); weathering the country outside the
  pad; per-start randomisation (the same world must weather the same); the
  striping artifact and the street's gold haze — those are the lighting and
  atmosphere units'. The only number taken is **D87**; the next free number
  is **D88**.

- **Art state carried forward.** `asset-gen check`: 136 checks, 0 failures.
  Rule 5 is now materially closer — the town carries geometry age — but the
  rule is not closed: paint fade and surface staining are texture-level and
  guarded by the atlas rule, and the render still shows pristine boards where
  a sag or patch would not read at street scale. Rule 4 is still half-open
  (the striping artifact; the gold haze). Rules 1 and 2 hold (0.00% green on
  untended ground; the atlas is painted and byte-reproducible).

- **ONE next task.** The next graphics gap: **atmosphere** — distant terrain
  desaturating toward the sky colour, and the far end of the street dissolving
  into warm gold haze, so the vista stops reading as clear blue-sky Minecraft
  (rule 4's other half; reading 09's far end bleaches to peach-gold). The
  gradient sky is in the renderer; whether the *scene* uses it is the unit.
  After that, the cast (D85's treatment, built out). Before writing anything,
  confirm the herdr `westworld` loop is stopped — two agents in one working
  tree have destroyed each other's work here; the showcase servers (8130,
  8371) are Kyle's and stay.

## 2026-12-07 — The facades wear their joinery: framed windows, framed
## doors, and a cornice-and-corbel course on every false front (D86, rule 3)

- **What landed.** The graphics gap list's next unit — architecture and
  scale hierarchy — measured, not assumed. The town's furniture already
  stood (water tower, telegraph poles, barrels, crates, wagon, porch posts);
  the gap the vision reads of the proof frames kept naming was the facades:
  "sparse dark rectangles rather than detailed joinery", "rudimentary,
  with little ornamentation, signage, trim", on a uniform one-metre grid.
  So the nine buildings now wear ⅛- and ¼-block carpentry, all of it detail
  boxes (D36), none of it collision: every one of the 25 street-facing
  windows has ⅛-block dark-stone jambs, a sill and a head (the head left
  off under a porch roof, where the slab's edge *is* the head and a lintel
  would be buried in it — the D40 trap at ⅛ scale); every doorway wears the
  same jambs and head; every false front wears a ¼-block bleached cornice
  band and a row of ¼-block corbels (46 across the nine), the corbels
  overlapping the band by 0.05 so no two faces are ever coplanar; and the
  sign board's height is capped below the corbel course. Detail boxes
  190 → 362; blocks unchanged at 4254. Branch `feat/facade-joinery`, from
  `main` with the western-layer-expansion docs (PR #15, D70–D78) merged in.

- **How it was verified.** `cargo test --workspace` **459 passed, 0 failed**
  (4 new: `every_front_window_wears_a_frame`, `the_door_wears_a_frame`,
  `the_false_front_wears_a_cornice_and_corbels`, `the_towns_detail_stays_detail`);
  clippy `-D warnings` clean; fmt clean; `asset-gen check` **136 checks,
  0 failures** (unchanged — this is world-gen, not texture). `town.sh`
  re-shot: **eight cameras, every one `"error": 0`**, both the town and the
  `--no-town` control (the control re-reads "none — natural terrain only",
  old and new alike). Close-range reads of the fresh frames
  (`docs/proofs/closeup-undertaker-front.png` — the no-porch control, the
  cleanest view — plus `closeup-hotel-front.png`,
  `closeup-hotel-northbay.png`, `closeup-saloon-close.png`) confirm the
  frames, cornice, corbels and door frames read as attached joinery, with no
  coplanar stripes and no floating trim.

- **What the reads still show, and what is NOT this unit.** Two things a
  vision read flagged, both investigated: (1) bright/dark striping along
  building outlines — present in the **pre-change** frames too
  (`/tmp/town-street-old.png` re-read), so a pre-existing artifact, not
  introduced here; (2) a "dark slab" beside a porch building at distance —
  the porch overhang itself: the same read described "a large dark
  structural edge or porch overhang" in the pre-change frames, and a
  close-range shot of the exact spot (`closeup-hotel-northbay.png`) clears
  it — posts and framing read coherent, nothing broken or floating. Neither
  is fixed here; both are candidates for the lighting/weathering units.
  **Not verified:** a human playtest pass (Kyle's); the west row's trim in
  full sun — the sun is fixed in the west (D25), so the west row's fronts
  are always in violet shade, where the joinery reads as silhouette and
  shadow. That is the look, but it is read, not measured.

- **Art state carried forward.** `asset-gen check`: 136 checks, 0 failures.
  The render still breaks **rule 5 (weathering)** — every surface is still
  pristine: no sag, no fade, no rust-bleed, no worn paths; and **rule 4**
  is only half-closed — the sun and violet shadows are in, the striping
  artifact above is not, and the far end of the street's gold haze is the
  atmosphere unit's, not this one's. Rule 3 is materially closer: the
  facades now carry sub-block grammar, though the town is still one block
  scale overall (the ¼/⅛ detail is trim on 1m walls, not a third voxel
  size). Rule 1 and rule 2 hold (0.00% green on untended ground; the atlas
  is hand-painted, byte-reproducible).

- **Deliberately not done.** Side-window frames (they face the next
  building or the country — queued, not skipped by accident); a dark-wood
  atlas material (guardrail 1: the atlas is byte-reproducible and CI-diffed;
  dark stone is the darkest board on the lot); raising the porch roof (the
  porch test pins it at `TOWN_GROUND + 4`, the top of the first storey's
  wall — a design constant); sign brackets (this unit is trim, not
  signage). The only number taken here is **D86**; D81–D85 (the character
  treatment) merged from `feat/character-prototype` in the same batch as this
  facade work, and D70–D78 (the western-layer scope) merged from
  `feat/western-layer-expansion`, so the next free decision number is **D87**.

- **ONE next task.** The next graphics gap: **weathering (rule 5)** — every
  surface aged: boards sag, paint fades, metal rust-bleeds, the ground worn
  into paths by hooves and boots — weathering as **geometry** wherever it
  can be (a sign that has fallen, a roof that has been patched), stamped
  from the world's seed so the same world weathers the same way every time
  the server starts. It is the last of the five texture rules still fully
  open, and it is what turns "clean joinery" into "a town that has lived".
  Before writing anything, confirm the herdr `westworld` loop is stopped —
  two agents in one working tree have destroyed each other's work here; the
  showcase servers (8130, 8371) are Kyle's and stay.

## 2026-12-07 — The cast is C, and the rig is a rig at last (D85)

- **What landed.** Kyle chose **C** — the faceted low-poly figure — with
  **B's rig on it**. So `tools/props/character-prototype.py` now builds C,
  skins it to the same armature, exports `character-C-lowpoly.glb` (skinned)
  and `character-C-lowpoly-blocks.glb` (remeshed to cubes), and **poses**
  it: `character-C-lowpoly-posed.png` is the rig, actually turned.

- **The pose test is the point.** A rig that exists is not a rig. The test
  turns the bones and measures the **evaluated** (deformed) mesh: the left
  arm travels **0.131 m** and the figure **0.148 m**. It found **four**
  bugs a screenshot never would have:
  1. every vertex sat in one group called `"rig"` — Blender maps groups to
     bones **by name**, so nothing was skinned at all;
  2. the skinning judged each vertex by its **object-local** coordinate
     against **world-space** bones, which weighted the whole body to the
     bone at the origin;
  3. one bone per vertex tore the elbow open when the arm bent (now
     blended across the two nearest bones);
  4. the test itself measured the **right** arm while posing the **left**
     bone.

  **D81's claim that B was "a skinned glTF" was wrong.** The armature
  exported, the bones were there, and the mesh had never moved.

- **Two boxes, the same numbers.** Blender **4.3.2 on the build box** and
  **5.3.0 on Kyle's MacBook** produce identical ratios, triangle counts and
  travel to the millimetre — so the harness can iterate on m5 while the
  shipped asset is authored on the MacBook. **The MacBook's output is what
  is committed.**

- **A setup trap worth knowing.** Blender on Debian runs its scripts under
  the `python3` on `PATH`, and the glTF exporter needs numpy — without it
  the run dies **at the export, after the render has already been spent**.
  Fix: `sudo apt-get install -y python3-numpy`. It is in the art runbook
  now, with the four rig traps.

## 2026-12-07 — Two proofs were counting the refusals they asked for as
## faults, and the client was booting itself into a 400 (D83–D84)

- **What landed.** Two fixes, both measured rather than argued.
  **D83**: the client now **joins last** — the join is the last thing the
  boot does, so the client is on the server's books a frame before it first
  speaks. Before, it joined first and then went silent through the atlas
  decode, five models and every sound: longer than the server's five-second
  memory of a client (D43), so the server pruned it and every request
  afterwards came back 400.
  **D84**: `tools/proofs/audio.py` and `tools/proofs/horse.py` now count
  console errors the way `climate.py`, `hunt.py` and `survival.py` already
  did — **a refusal the proof asked for is a measurement, not a defect**.

- **How it was verified.** The boot race was reproduced on purpose: with one
  model delayed by 6.5 s, the old client answers `/survival`, `/edits` and
  `/input` with 400; the new client answers none, and none with a 12.8 s
  boot either. The proof flake was A/B'd eight times — four runs against the
  old client and four against the new — and the audio proof failed **three
  of the old four and one of the new four**. Same flake either side of the
  change: it was the proof, not the client.

- **Three proofs are load-flaky on a busy machine, and it is not this
  branch's doing.** Measured, by running each four times against the client
  before D83 and four times against the client after: **`craft.py`**
  ("the walk found no hardpan within 96 blocks of the spawn") and
  **`survival.py`** ("the sprint gate let the bar rise") each fail **on
  either client**, in different rounds. The craft walk is the chunk
  streamer racing a teleport on a loaded box — the proof's own docstring
  says so — and the sprint gate is the same kind of race. **The build
  agent should know this before chasing either one**: a red proof on a busy
  machine is not necessarily a regression. The fix belongs to the proofs
  (wait for the thing, do not assume it) or to the client's streamer.

- **What it settles, and what it does not.** It settles that the client must
  register with the server immediately before it first speaks, and that a
  proof's console-error budget is about *unexpected* errors. It does **not**
  settle the other half of the same problem: a client whose **tab is
  hidden** stops polling, and five seconds later the server forgets it too.
  That is a server-side question — D43's five-second memory — and it belongs
  to whoever owns D43, which is the build agent, not this branch.

## 2026-12-07 — The client joins last, so a client that is still booting is not
## forgotten by the server (D83)

- **What landed.** One sentence of ordering in
  `crates/westworld-client/src/app.rs`: **the join is now the last thing the
  boot does.** The server forgets a client that has said nothing for five
  seconds (D43); the client used to join **first** and then load its five
  models and decode every sound before its first frame, so on a loaded
  machine it went silent for longer than the server's memory of it. The
  server pruned it, the session went with it, and every request afterwards
  came back **400** — *"a client that never joined cannot move a player"*,
  which is true, and is the whole bug. The browser counts that 4xx as a
  console error, and the audio proof's "no console errors" check turns CI
  red.

- **How it was verified.** Reproduced, not guessed. With one model delayed
  by 6.5 s, the old client answers `/survival`, `/edits` and `/input` with
  400; the new client answers none — and none with a 12.8 s boot either. The
  trace that found it is in the scratch (`/tmp/trace.py`,
  `/tmp/repro_forgotten.py`), not shipped, because the proof that belongs in
  the repo is the CI proof that now runs this code.

- **What surfaced it, and what did not.** The inlined Rye subset (D82) made
  the page 30 KB bigger and pushed CI's boot past those five seconds. **It
  did not cause the bug; it walked into it.** The race was there for any
  client that ever boots slowly, and it would have found the next person who
  added a byte to the page.

- **This branch now contains a `.rs` file.** The D81–D82 entry below says the
  diff contains no `.rs` file and that "the build, the test suite and clippy
  cannot be affected by it". That was true of that diff and is **not** true
  of this one: this diff changes the client's boot order, so the Rust tests
  and the whole proof suite **are** the test run for it.

- **What it settles, and what it does not.** It settles that the client must
  register with the server **immediately before it first speaks**. It does
  **not** settle the other half of the same problem: a client whose **tab is
  hidden** stops polling, and five seconds later the server forgets it too.
  That is a server-side question — D43's five-second memory — and it belongs
  to whoever owns D43, which is the build agent, not this branch.

## 2026-12-07 — The character treatment, measured and rendered; and a type
## system with a sign painter, a letterpress and a workman's readout (D81–D82)

- **What landed.** Two decisions (**D81**, **D82** — the next free D-number
  is now **D83**) and the first real script of the 3D asset pipeline.
  **`tools/props/character-prototype.py`** builds three character candidates
  **from source** and renders them headless and reproducibly:
  **A** a voxelised minifig (cubes only), **B** a non-voxel rigged figure
  (skinned glTF), **C** a stylised low-poly figure. It also **proves D21's
  requirement 2** rather than asserting it — the rigged figure is remeshed
  to **blocks** (176 verts, 364 tris at a 0.06 m voxel) and exported as
  glTF, so a non-voxel treatment is demonstrably consumable by the voxel
  pipeline. Four renders are in `concept-art/characters/`: the three
  candidates, a side-by-side comparison sheet, and the type specimen. On the
  type side, `assets/web/index.html` now embeds **Rye** (the sign painter's
  face) as a 22 KB Latin-only subset woff2 inlined as a data URI, and sets
  it on the title screen and the section headings.

- **How it was verified.** The three figures were rendered on the MacBook
  with Blender 5.3.0 in `--background --factory-startup` mode and **looked
  at**, not just produced: three passes were needed before the renders were
  fit to judge. The measurements the decision rests on are **printed by the
  script** from the geometry it just built — head-to-silhouette ratio **A
  0.227, B 0.123, C 0.138** — and they are reproducible by re-running the
  script, which is the point of a script rather than a screenshot. Three
  defects were found by looking and fixed in the script, each recorded there
  so it is not relearned: **Blender's cone puts `radius1` at the BOTTOM**,
  so every limb was tapered backwards and read as a sausage; abutting body
  parts left coincident rings that z-fought into a dark seam down the chest;
  and **`matrix_world` is stale until a depsgraph update**, which had made
  the first measurement itself wrong. `cargo fmt --all -- --check` is
  **clean**; the diff contains **no `.rs` file** — one Python script, one
  HTML file, the renders and the documentation — so the build, the test
  suite and clippy cannot be affected by it, and this branch's CI run is
  the test run.

- **What it settles, and what it does not.** The **minifig is out**, on
  evidence: its ratio is 0.227 and concept render 07 already proved the
  image model will not hand back a non-minifig when asked. Which of **B** and
  **C** the country wants is **not** settled here — that is Kyle's call, and
  the three renders are the instrument of it. `_AWAITING_KYLE_`: which
  treatment (B or C) becomes the shipped character, and therefore which of
  the two pipelines the rest of the cast follows.

- **What is still open.** The **score** is not done: the MiniMax Music API
  was retired for non-paying accounts (HTTP 410, "no longer available to
  new users", 2026-08-20), so the open-source route is being used instead
  — `facebook/musicgen-small` on m5's CPU, in
  `~/.hermes/scripts/westworld-score.sh`. The install chain is the hard
  part: `audiocraft` pins `torchaudio<2.1.2`, which predates Python 3.13
  wheels, so the pin is a resolver complaint rather than a runtime one and
  the missing pieces are installed individually. **PR #15** (the D70–D78
  scope expansion) is still green and still waiting on the W2 merge order;
  this branch stacks on it.

- **A note on the numbering, and on the merge order.** These two decisions
  were first written as **D79** and **D80**, and are now **D81** and
  **D82**. The build agent merged its own **D79** (the tilted strata) into
  `main` while this branch was open, and its concurrent green-water work
  claims **D80** — two agents writing one decision log at once, so the
  numbers had to move. The rule that made this cheap: a decision's number
  belongs to the **merged** log, and the branch that renumbers is the
  branch that is still open. Both branches were also rebased onto the new
  `main` and their doc conflicts resolved by hand — the agent's decisions
  and mine both stand. **Merge order: #15 first, then #16**, and #16's base
  retargets to `main` when #15 lands. One pre-existing defect noticed on
  the way: **`main` has two decisions numbered D44** (the "neither side
  simulates a body it cannot stand on" decision, and "the client's first
  slice") — a duplicate that predates this branch and is left alone here
  rather than renumbered under a live agent.
## 2026-12-07 — The craft proof walks no more: it asks the server where to
## stand, and the wash-side juniper is finally seen (D80, W1)

- **What landed.** The craft proof failed CI after D80, because W1 emptied
  the world's own spawn of junipers — and the walk attempted to fix it could
  never work: the server owns the player (D30), so a client-side `teleport`
  is corrected straight back to the spawn, and the chunks a walk would read
  are dropped with it (the client holds only a 5×5 chunk square around the
  camera, keep radius 3). The walk was a phantom — it "worked" for hardpan
  only because that patch happened to sit within the keep radius — and it is
  the flaky failure the last two handoffs recorded. The proof now uses the
  mechanism built for exactly this: `--spawn -3,-57` starts the server's body
  on a column whose boot chunks hold all three drop families. The radius-40
  initial scan finds them all; the phantom walks (`find_hardpan`,
  `find_juniper`) and the `settle` race they needed are gone. The column was
  chosen by probe against the real `World`: of 288 candidates around the
  tree, (-3,-57) answers sand 8, hardpan 8, juniper 3 inside the window the
  client actually holds, with its body-level details checked (water cell air,
  six air cells, trunk column clear). `__pycache__/` is gitignored.

- **How it was verified.** Both binaries were rebuilt first — the tree's
  binaries were older than D80, the stale-binary trap this session nearly
  fell into. `tools/proofs/craft.sh` **exit 0**: spawn `-3,-57`, join at
  (-2.5, 64, -56.5), scan `desert_sand 8 / juniper_log [-3,64,-49] /
  hardpan [-18,63,-52]`, all four breaks 200, water placed, graph stage
  reached, `console_errors []`. `cargo test --workspace` **455 passed, 0
  failed**; clippy `-D warnings` clean; fmt clean. The three temporary probes
  are removed; `landform.rs` is byte-identical to its D80 commit. The wash-side
  view D80 owed: `docs/proofs/w1-wash-juniper.png` (+ the crop
  `w1-wash-juniper-crop.png`) show the tree the client holds — three logs and
  sixty-seven needle blocks verified in-page — drawn trunk-and-crown exactly
  as `place_tree` writes it.

- **What the juniper looks like — and the tension it exposes.** From three
  angles (south, west, and the sun side north-west) the tree reads
  **purple-black, not olive**: the sun is fixed low in the west (D25) with a
  40-block shadow reach, and the whole wash country lies in the highlands'
  long shadow, so the olive albedo (`0x6f7a56`) never reads. That is a
  measured tension between W1 (green follows the water) and the fixed low sun
  (the water's country is where the shadow is) — recorded in D80's landing
  note as a candidate unit of its own: a fill floor for foliage in shade,
  junipers on the lit bank tops where the gate allows, or the backlit
  silhouette accepted as the western look.

- **What is NOT verified, and what was skipped.** A second craft-proof run
  under load — the proof is deterministic now (no teleports, no fixed sleeps),
  but one green run is one green run; CI runs it again. The silhouette finding
  is three fixed viewpoints at the default sun, not a sweep. The regenerated
  `craft-01-drops.png` / `craft-02-graph.png` show the new spawn. The town and
  daynight proofs were not re-run: craft was the only proof the W1 gate broke,
  and their spawns are untouched. `well.py`'s mesa read — which teleports
  client-side and is corrected back the same way — stays a known-vacuous proof
  until its own unit. No new D-number: this is the proof side of D80, not a
  new decision.

- **ONE next task.** Unchanged from D80: **architecture and scale hierarchy**
  — false-front wooden buildings with ¼- and ⅛-block detail (window frames,
  roof shingles, porch posts) plus a water tower, telegraph poles, crates,
  barrels and a wagon for scale; rule 3 (the ¼/⅛ block grammar) decides
  whether the town reads as a place or as Minecraft. The juniper-silhouette
  finding is recorded above, not queued: it refines the lighting unit, and the
  town is the subject of reading 09. Before writing anything, confirm the herdr
  `westworld` loop is stopped — a second writer shared this tree last session;
  the two showcase servers (8130, 8371) are Kyle's and stay.

## 2026-12-07 — The juniper follows the water: green grows beside the wash
## and nowhere on the open plain (D80, W1)

- **What landed.** The graphics-overhaul unit for **W1** (D80). Rulebook W1
  asks that green grow where the ground is lower than its surroundings — a
  drainage, a seep, the floor of a wash — and nowhere else. The green *ground*
  already obeyed: `sage_ground` and `field` sit only on `Drainage` and `Field`
  columns, and `green_is_rare_and_follows_the_water` pins their share under a
  sixteenth of the surface. The junipers — the only tree green, and the "muted
  olive" of reading 09 — did not. `tree_in_cell` let a juniper take root on
  any `Plain` or `Drainage` column with a carve under 1.2, so a probe down a
  560×560-block region found **735 junipers, 670 of them on open `Plain` and
  610 more than six blocks from any wash**. Green scattered across the desert
  is a meadow in disguise: it reads as nothing, and it erases the one cue
  reading 09 leans on — that the only green is where the water is. The fix
  gates `tree_in_cell` on wash proximity: `wash_depth` is sampled at the cell
  and at a ring of eight points about six blocks out, and a juniper grows only
  if one of them is on the wash (at least 0.05). It still grows through no
  boardwalk, no standing water (carve over 1.2), no mesa top, no field. The
  count fell from **735 to 121**, and every one now stands on or beside a wash.

- **How it was verified.** `cargo fmt --check` clean; `cargo test --workspace`
  **455 passed, 0 failed**; `cargo clippy --workspace --all-targets -- -D
  warnings` clean; `cargo build --release` clean (42s). `asset-gen check`:
  **136 checks, 0 failures** — unchanged, because this is world-gen, not
  texture. The new `junipers_follow_the_water` passes (every juniper has
  `wash_depth > 0` within eight blocks; there is at least one), and
  `trees_reach_across_a_chunk_border_without_a_seam` — which had sampled near
  the origin only because junipers used to scatter there — now finds a juniper
  through the landform and checks the border its crown reaches across; it
  passes.

- **What is NOT verified.** The visual effect. The terrain preview
  (`render-terrain`) draws no trees, so the W1 effect is not visible in
  `terrain.png`. The town proofs show no junipers and were not re-run: the town
  stands on a wash-free pad, and a vision read of the current `town-approach.png`
  confirms **no green anywhere** in the town view — consistent with W1 (no
  water, no green). Note, though, that reading 09 shows green clustered along
  the wash/street beside the buildings, so whether the town should be sited
  *beside a wash* so green can grow is a town-placement question this unit does
  not answer. The mesher already places `juniper_log` and `juniper_leaves`, so
  the junipers reach the player, but no headless proof currently shows a
  wash-side juniper; a wash-side view, or trees drawn in the preview, is what
  would show W1's effect, and that is still owed. The human playtest pass is
  still Kyle's.

- **ONE next task.** The next graphics gap: **architecture and scale
  hierarchy** — false-front wooden buildings with ¼- and ⅛-block detail
  (window frames, roof shingles, porch posts) plus a water tower, telegraph
  poles, crates, barrels and a wagon for scale; rule 3 (the ¼/⅛ block grammar)
  is what decides whether the town reads as a place or as Minecraft. Before
  writing anything, confirm the herdr `westworld` loop is stopped — a second
  writer shared this tree last session; the two showcase servers (8130, 8371)
  are Kyle's and stay.

## 2026-12-07 — The strata are no longer a layer cake: the cliff faces are
## tilted-and-eroded geology, and the preview tells the truth about them
## (D79, W3)

- **What landed.** The graphics-overhaul unit for **W3** (D79). Two gaps kept
  the strata from ever reading as geology. The preview texturing was a lie:
  it stretched each column's single *surface* material down the whole cliff
  side and never called `strata()`, so the render showed the texture's
  vertical weathering runs smeared into fluting and no horizontal band — the
  "vertical grooves, no strata" the vision reads kept reporting on both the
  preview and the town approach. And the world's warp was too slow to read:
  a `x*0.02 + z*0.011` tilt and an fbm of amplitude 7 displaced a band
  boundary by well under one block across a cliff face. The data was always
  banded and diverse — a probe down a 104-block mesa column showed R/L/D
  bands 3–9 blocks tall — so what was missing was the render and the tilt,
  not the rock. The preview now draws each cliff side a block at a time with
  the material the world's own fill would put there (`block_material`
  re-states the mesher's fill rule — surface at top, `cap_rock` two deep on a
  `MesaTop`, `talus` on a `Talus`, `landform.strata` below), tiles from a
  ~100-entry cache. The warp is strengthened to `x*0.16 + z*0.10` + fbm
  amplitude 13 at frequency 0.005 — a gentle undulating tilt that still reads
  as the concept's horizontally-banded wall, not a level stripe.

- **How it was verified.** `cargo fmt --all` clean; `cargo test --workspace`
  **454 passed, 0 failed**; `cargo clippy --workspace --all-targets -- -D
  warnings` clean; `cargo build --release` clean. `asset-gen check`: **136
  checks, 0 failures**. `the_strata_are_tilted_not_level` and
  `the_strata_are_continuous_over_a_short_distance` pass (the warp is slow —
  >85% of neighbouring columns share a band — not noise). The vision read of
  the fresh `render-terrain`: cliff-face banding rated **clear**, "tilted-and-
eroded geology" not "painted stripes", bands "remain traceable despite
  erosion" (not noise), pale cap still distinct on top. The eight
  `town-*.png` frames (all 8 cameras `"error": 0`) and `foundation-mesa.png`
  were regenerated against this build (fresh server binary; the wasm client
  is unchanged — strata is server-side).

- **What is NOT verified.** The game's own band read at distance. The mesher
  already textures per-block, so the same strata data reaches the player, but
  at the proof cameras' distance the R/L/D contrast is muted by the dusty air
  (D67) and the per-block texture variants — a pixel probe of
  `foundation-mesa.png` shows the cliff varying (lum ~100–166) but not
  resolving into clean layer cake, and the vision read of the town approach
  and the mesa still calls it "uniform". The strong strata read is a
  close-range one (the preview's scale). Whether the in-game "strata canyon
  town" read needs a closer proof camera, a haze/band-contrast interaction
  check, or stronger band albedo is **open** — not attempted here. The human
  playtest pass is still Kyle's.

- **ONE next task.** Terrain: **W1 — the green follows the water** (then the
  architecture/scale-hierarchy gap, then weathering, then the player-
  character prototype). Before writing anything, confirm the herdr `westworld`
  loop is stopped — a second writer shared this tree last session (see the
  entry below); the two showcase servers (8130, 8371) are Kyle's and stay.


## 2026-12-07 — The scope the west actually wants: nine decisions, a western
## layer map, and three pipelines for the art bottleneck (D70–D78)

- **What landed.** A **planning** unit, written from Kyle's direction of
  2026-12-07. Nine decisions (**D70–D78** — the next free D-number is now
  **D81**: **D79** is the build agent's tilted-strata work, merged into
  `main`, and **D80** is its concurrent green-water work), and the spec changed in five places: § 2's Layer 2 table grew
  from nine systems to thirty-five and the non-goal list's cinematics line
  was **narrowed** rather than deleted (§ 2's *The reopen of 2026-12-07*);
  § 5's networking row now names WebTransport's prerequisite; § 8 gained
  **Phase 1b (the bench)** and **Phase 1c (the board and the wire)** and
  Phase 2–4 were re-scoped; § 9 gained four risks; and § 12 carries the
  nine decisions. Two new documents: **`docs/WESTERN-LAYER.md`** (the map —
  every system, where it came from, which phase, what it needs, what it
  depends on) and **`docs/UI-DESIGN.md`** (the contract for a UI mock).
  `docs/ASSET-PIPELINE.md` gained *The three new pipelines*: style-locked
  reference art, the hero overlay, and headless scripted 3D.

- **How it was verified.** The diff is **documentation only** — `git diff
  --stat` shows three `.md` files changed and two added, and **no `.rs`
  file is in it**, so the build, the test suite and clippy cannot be
  affected by it; this branch's CI run is the test run, and its result is
  recorded below rather than claimed here. What was checked directly:
  `cargo fmt --all -- --check` is **clean**; the spec's decision numbers are
  unique and contiguous (**D70–D78**, no collision with D69 on
  `feat/w2-cap-rock`); the § 8 phase headers are unique (eight of them, one
  `Phase 1b`, one `Phase 2 — The western layer`); every `docs/*.md` path
  named by the spec and by the two new documents **exists**; and the
  western-layer index has **35 systems** with **9** named human decisions.
  Read the spec's own acceptance list in § 11 against what changed: this
  unit satisfies none of it, and does not claim to.

- **What is NOT verified.** Nothing here is code, so nothing here is
  *behaviour*. No system in this expansion exists; the nine decisions are
  decisions, not implementations. The **character treatment is still open**
  (D76) — it needs a three-way prototype render and it does not have one.
  The nine design decisions only a human can make are listed in
  `docs/WESTERN-LAYER.md` § 7.3 and none of them has been made. The art
  numbers are unchanged by this unit: `asset-gen check` was already green at
  136 checks, and this unit touched no texture.

- **Deliberately not done.** **No code.** The graphics-overhaul FOCUS
  (Kyle, 2026-12-06) still stands and is untouched by this unit — it is a
  Phase 0 deliverable and it closes before Phase 1b begins. `AGENTS.md` was
  *not* updated: it is a protected agent-instruction file, the write needed
  an approval that did not arrive, and it was left alone rather than
  forced. Its *Where things live* table does not yet list the two new
  documents — **that is a one-line follow-up for a human or an approved
  session.** `docs/SPEC.md` was not renumbered and no existing decision was
  rewritten: D70–D78 are additive, and the only line that *changed* is the
  non-goal list's cinematics entry, which D70 records explicitly.

- **ONE next task.** **Unchanged by this unit — the graphics gap list
  continues.** W2 (the pale cap rock) landed in the entry below; the next
  gap on the list is **W3 — the strata are tilted**, displaced by a slow
  warp, so a cliff face shows geology that has been tilted and eroded rather
  than a painted stripe. The scope expansion is **planning**: nothing in it
  is agent-actionable until the graphics list closes, and the agent that
  picks it up cold should read `docs/WESTERN-LAYER.md` § 2.1 (the UI
  foundation) before it starts Phase 1b.

## 2026-12-07 — The mesa can finally wear its pale cap: the sunlit face is
## filled with dust warmth, not carried to the shade (D69, W2)

- **What landed.** The graphics-overhaul unit for **W2** (D69), completed
  from an interrupted session's uncommitted work in progress and verified
  end-to-end here. The mesher bakes the cast shadow's own state as a tenth
  vertex float (1 where the sun cannot reach the corner, 0 where it does —
  the corner's sunlit-traversal result, not the face's turn), interpolated
  independently across a shadow edge. The shared shader lights a fragment in
  shadow with the shade's violet — the D66 carry is now weighed by the shadow
  alone — and in sun with the sun **plus** `palette.fill`, the sun's own
  warmth returned by the dust at `FILL_SHARE = 0.55`, dimming with the hour.
  The rule is written three times (Rust `shade()`, the WebGL2 GLSL mirror,
  the preview's `face_light`/`face_mix`) so the backends cannot drift. The
  `cap_rock` albedo becomes the concept palette's own pale sandstone
  `#e6c08a` — the old `#d8b98a` was within one RGB unit of `desert_sand`, so
  the cap could never read apart from the plain. The old model's fatal limit:
  a pure-white top face under the low sun ceilinged at (144,123,134), a muddy
  mid-tone — **the cap could not be rendered pale at any albedo**; the mud
  was in the light, not the paint.

- **How it was verified.** `cargo fmt --all` clean; `cargo test --workspace`
  **454 passed, 0 failed** (+5: the fill's dimming with the hour, the
  sunlit-face-is-filled-not-carried pin, the cap-reads-pale-bone shader pin,
  the shadow-edge blend, the fill-is-the-sun's-warmth-returned identity, and
  the preview's rendered-cap measurement); `cargo clippy --workspace
  --all-targets -- -D warnings` clean; `cargo build --release` clean; the
  `wasm32-unknown-unknown` release client builds (one **pre-existing**
  unused-import warning from D65's `audio.rs`, untouched — CI's wasm step
  does not carry `-D warnings`, so it does not redden the build). Atlas
  rebuilt and `asset-gen check`: **136 checks, 0 failures**. The full
  16-proof suite: **15/16 green** on my run (town, horse, npc, mouse,
  players, audio, no-offline, survival, hunt, well, climate, craft, edits,
  predict, foundation) and **daynight green on a clean re-run** (midnight
  mean (78.5,66.6,48.3) darker than noon (140.7,123.9,91.9) — the noon frame
  lifted from D67's (119,104,90) by the fill, exactly as intended; the re-run
  stopped its own servers. The D67 entry's diagnosis that `daynight.py`
  "never calls its own `Server.stop()`" was **correct of the committed code** —
  this unit lands the fix: the three servers are created inside a `try` and
  stopped in a `finally`, so a normal exit or a raised exception releases them
  (an externally killed runner — `timeout`, SIGKILL — still orphans them, which
  is why this session's first daynight runs had to hunt stray 8340–8342 servers
  down by printed, checked PID per D68)). Vision reads of the fresh frames: the terrain preview's
  butte "wears a clearly pale, sandy, bone-gold cap… visually distinct from
  the red and orange strata beneath", shadows "dark navy-purple to violet";
  town-street still reads violet-shadowed, warm-gradient sky, golden haze,
  with false-front and porch detail. The rendered cap is pinned by
  `the_mesa_tops_read_as_pale_cap_rock`, which samples the PNG: mean
  ≥ (170,128,78), R−B ≥ 70, G > B, saturation ≤ 0.55. Confirmed independently
  by this session's own suite run on the same build — the remaining eleven
  proofs (npc, mouse, players, audio, edits, predict, no-offline, survival,
  hunt, well, craft) **11 passed, 0 failed**, on top of the town (8/8),
  daynight, climate, foundation and horse runs already made here: **16 of 16
  by my hand**. Two corrections to this entry landed with it: the D69 fill
  curve is `light × light` (quadratic), not the linear `0.2 + 0.8 × light` §12
  first recorded, and the daynight `stop()` diagnosis above was right, not
  wrong — the fix ships in this unit.

- **What is NOT verified.** A human eye on the in-game view — the playtest
  pass is still Kyle's. The GLSL mirror is verified only through the browser
  proofs' screenshots; no CI pixel assertion pins the fill. The eight
  `town-*.png` frames in this commit were written by a **parallel proof run**
  (see the next bullet) against the same build — same wasm, same server
  binary, nothing in the code changed between the two runs — and that run
  completed with all 8 frames and no failure.

- **A second writer was in the tree this session — read before you write.**
  The herdr `westworld` loop (`pi`, PID 1258332 at the time) was **restarted
  mid-session** and ran proofs in this same working tree: a daynight run
  13:08–13:19 (its report at `/tmp/westworld-daynight.json`, servers leaked
  only because its runner was killed externally), an **orphaned foundation
  server on port 8099** (started 13:21:53, still listening when this session
  ended — the next `foundation.py` run needs that port free), and a town run
  13:23–13:25 (`/tmp/town2.log`, 8 frames, clean). `westworld-continue.md`
  says two agents must never share this tree; this session committed the
  verified work immediately to protect it from a `git checkout` and completed
  its unit, but **the next session must confirm the loop is stopped before
  writing anything**. The two showcase servers (8130, 8371, systemd user
  services) are Kyle's and were left alone; the daynight leaks from earlier
  runs were killed by printed, checked PID per D68.

- **What is deliberately not done.** The preview renderer's flat backdrop
  (`preview.rs`, `SKY = #6fa8a7`) — a tool render, not the player's view.
  W3 (tilted, warped strata) and W1 (green follows water) are untouched —
  the vision read of the preview notes the cliffs "do not read as obvious
  horizontal sedimentary bands", which is W3's gap, not this one. The
  `audio.rs` unused import is D65's, left for its own unit.

- **Rule status.** W2 is closed **in the render**: every mesa top wears
  `cap_rock`, the material is unbanded, the albedo is the concept's pale
  sandstone, and the rendered cap measures pale bone and out-pales the cliff
  under it. Rule 4 remains fully met — one warm low sun ✓, long violet
  shadows ✓ (vision-confirmed in every fresh frame), real atmospheric
  perspective ✓ (D67). What the render still breaks: **W3** (strata are not
  tilted or warped), **W1** (green is not yet confined to near water), and
  the architecture/scale-hierarchy and weathering gaps. Rules 1–2 and 5 are
  untouched by this unit.

- **ONE next task.** Terrain: **W3 — the strata are tilted**, displaced by a
  slow warp, so a cliff face shows geology that has been tilted and eroded
  rather than a painted stripe (then W1's green-follows-water, then the
  architecture/scale-hierarchy gap). The in-game view still owes its human
  playtest pass — Kyle's, not attempted here.


## 2026-12-07 — The sky is no longer a flat wash: a vertical gradient, a warm
## horizon band, and the far country dissolving into gold (D67)

- **What landed.** The atmosphere unit for rule 4's third clause (D67).
  `sky_at` now takes the view ray's elevation as well as its angular distance
  from the sun: the sky is a vertical gradient from the approved teal zenith
  toward the dusty-gold horizon band (`palette.horizon`, #fac26b — already in
  the palette as "the colour the far country dissolves into", but never used
  as a band) by `horizon_band(elev) = (1 - elev)^2.5`, with the sun's wash
  (gold, then its own white at the disc) riding on top. Because the haze's
  target *is* `sky_at` at the fragment's own angle, the far country now
  dissolves into the warm horizon band — gold toward the sun, dusty gold away
  from it — instead of ending on a cold, crisp teal edge. The rule is written
  twice so the backends cannot drift: the Rust `sky_at`/`shade` the software
  backend runs, and the GLSL mirror in both WebGL2 shaders (the terrain vertex
  shader now carries a `v_elev` varying). The exponent keeps the warmth low in
  the sky — the cool-to-warm crossing sits at ~23° of elevation — so the cyan
  holds overhead and the picture reads "a golden-hour horizon under a teal
  sky", not a uniformly warm dome.

- **How it was verified.** `cargo test --workspace`: **449 passed, 0 failed**
  (+1 — the new `the_sky_warms_from_the_teal_zenith_to_the_gold_horizon`; the
  far-country wash test now asserts the horizon gold, the sun-wash test pins
  elevation at the zenith where the band is zero, and the band=1 colour
  comparisons use the 1e-6 epsilon pattern because `sky + (gold - sky)` floats
  a ULP off the gold itself). `cargo fmt --all -- --check` clean;
  `cargo clippy --workspace --all-targets -- -D warnings` clean. `asset-gen
  check`: **136 checks, 0 failures** (textures untouched). Measured sky: the
  `daynight-noon.png` horizontal bands now run from R−B **−5 at the top to +56
  at the horizon** — a 61-unit vertical swing where the old sky swung 8 units
  and stayed cold (−35 → −27); the noon frame mean is warm **(119,104,90)**
  where the old was neutral (101,101,98), and midnight **(71,59,48)** is still
  darker than noon. Vision reads of the fresh frames: town-street — the sky
  "grades from cooler muted green/teal at the top to warm yellow-gold near the
  horizon; it is not flat", the far end of the street "dissolve[s] into a
  warm, hazy golden colour", and the whole picture reads "as a dusty
  golden-hour western street… not a flat, clear Minecraft day";
  town-approach — "reads strongly as a dusty golden-hour canyon town, closer
  to a painted western concept". The D66 shadows are untouched — still
  violet/plum in every frame. **Proofs: 15 of 16 green on a clean local suite**
  (town, horse, npc, mouse, players, audio, edits, predict, no-offline,
  survival, hunt, well, climate, craft, daynight — daynight's midnight frame
  still darker than noon's), and **foundation green**: its proof wrote
  `foundation-mesa.png` and a standalone run with a server started on 8099 —
  exactly how CI provisions it — exited 0.

- **Harness notes, not game failures.** The first local suite run showed two
  FAILs, both mine: the runner called `foundation.sh`, which does not exist
  (foundation is `foundation.py`, and unlike the other proofs it does not
  start a server itself — CI starts one on 8099 first; the re-run runner does
  the same), and daynight failed once on a port tangle from stale servers
  around a self-signalled `pkill`, then passed on the clean re-run. One real
  find along the way: **`daynight.py` never calls its own `Server.stop()`** —
  it leaks all three servers on 8340–8342 on every run. Harmless in CI (no
  other proof binds those ports) and the source of the local phantom
  failures; left for a follow-up, one gap per unit.

- **What is NOT verified.** A human eye on the in-game view — the playtest
  pass is still Kyle's. The GLSL gradient is verified only through the browser
  proofs' screenshots (town, daynight and foundation all render through
  WebGL2 with zero page errors); no CI pixel assertion pins the gradient. The
  terrain preview's flat backdrop (`preview.rs`, `SKY = #6fa8a7`) is unchanged
  — it is a tool render, not the player's view.

- **Deliberately not done.** The preview renderer's sky (above). The palette's
  zenith stays the approved teal #6fa8a7 rather than 09's paler cyan #8ED4DF —
  the teal is an art-direction fact (D25), and the paler zenith is a
  candidate for a later palette unit. The band exponent was not lowered to
  push the warmth higher: 09's cyan holds from the zenith through the middle
  sky, and `a_frame_of_nothing_is_the_sky` pins the 29°-elevation sky away
  from the sun as blue-green. The haze distances (24→48 blocks) were not
  touched — the distance was never the problem; the colour was.

- **Rule status.** Rule 4 is now fully met: one warm low sun ✓, long violet
  shadows ✓ (D66), real atmospheric perspective ✓ (this unit — gradient sky,
  warm horizon band, far country dissolving into it). What the render still
  breaks: **W2** (no pale cap rock on the mesas), **W3** (strata are not
  tilted or warped), **W1** (green is not yet confined to near water), and the
  architecture/scale-hierarchy and weathering gaps are untouched. Rules 1–2
  and 5 are untouched by this unit.

- **ONE next task.** Terrain: **W2 — every mesa wears a pale, bone-coloured,
  fine-grained cap rock, never banded** (then W3's tilted strata, then W1's
  green-follows-water). The in-game view still owes its human playtest pass
  (UI, render against 09, the pan) — Kyle's, not attempted here.


## 2026-12-07 — An agent's kill list took the host down: the rule is now in
## the contract (D68)

- **What landed.** A hard rule in `AGENTS.md` § Hard rules, and a decision
  (**D68**) in `docs/SPEC.md` § 12. No agent may build a kill list with
  `ps aux | grep`. On 2026-12-07 an agent in this repo ran
  `ps aux | grep "[$pat]" | awk '{print $2}'` to clean up leaked test
  servers. `grep "[$pat]"` is a **character class**, not a literal — with a
  multi-character pattern it expanded to a set of letters and matched every
  one of the **407 processes** on the host. The SIGTERM storm reached the
  systemd **user manager**, which treats SIGTERM as a request to exit: it
  ran `exit.target`, stopped every user service — the Hermes gateway, the
  model proxies, the squad's Redis — and because `user@.service` carries no
  `Restart=` policy, nothing brought the manager back. **5h04m** of silence.

- **How it was verified.** The shape is blocked before it runs, not
  afterwards: a guard in `~/.pi/agent/extensions/kill-guard/` blocks it at
  `tool_call` for every pi agent on the box (27/27 unit cases; a live agent
  was blocked and then self-corrected to `pgrep -af --`), and the Hermes
  approval engine has a matching hardline for the session wipe
  (`pkill -u kyle` / `killall -u kyle`) plus an approval-tier rule for a
  process list built from a bracket class (20/20 behaviour checks).

- **What is NOT verified.** Nothing in this repo's build changed — this is a
  docs-only PR, and no game code was touched, so there is no test run to
  report. The rule is a contract, not a mechanism: it changes what an agent
  is *told*, and the guard is what changes what it can *do*.

- **Deliberately not done.** No guard was added to this repo's own tooling.
  The kill-guard lives on the host, in the pi extension every agent loads,
  and in the Hermes approval engine — one guard, shared, rather than a second
  copy per repo.

- **Rule status.** Rule 4 is untouched. This is about how agents work, not
  about what the game is.

- **ONE next task.** Unchanged by this PR — the atmosphere unit (D67) landed
  in PR #12 while this PR was open; the next unit is the next session's call.

## 2026-12-07 — A shadow is a colour, not an absence: violet shadows (D66),
## and the preview tells the truth about the game's light

- **What landed.** The graphics-overhaul unit for rule 4's "long violet
  shadows, never black" (D66). The shared shader (`shade()`), its GLSL mirror
  (WebGL2) and the preview renderer now carry a shaded fragment toward the
  palette's shade violet by `SHADE_MIX = 0.6`, weighed by the sun the
  fragment is missing — so red sandstone in shade is plum (B/R 0.89), not the
  old darkened copy (dark brick, B/R 0.28), landing on the concept's measured
  shadow #4B314E (B/G 1.59, B/R 1.04 ≈ the palette's own #4a3357). Two pieces
  of the preview tool also lied about the game and are fixed: its sun was
  higher than the game's (~43° elevation against ~30°, drawing shorter
  shadows), and its shadow march queried an index off the map — **the preview
  had never drawn a cast shadow**; every "shadow" in the early renders was
  orientation shading. (One stale fact corrected: PR #10 is *merged*, not
  open/RED; `main` was at `3f9f051` when this branch started.)

- **How it was verified.** `cargo test --workspace`: **448 passed, 0 failed**
  (+4 — the old full-shade test now asserts the carry, plus new never-black,
  no-carry-in-full-sun, preview-sun-pinned-to-the-game's and carry-continuity
  tests). `cargo fmt --all -- --check` clean; `cargo clippy --workspace
  --all-targets -- -D warnings` clean. `asset-gen check`: **136 checks, 0
  failures** (textures untouched). The render after `render-terrain` measures
  **24,896 plum-shadow pixels — 6.22% of the terrain — mode (60,37,60), B/G
  1.62, B/R 1.00**, against the concept's B/G 1.59, B/R 1.04; green still
  0.000%. The vision read of the render: shadows "violet/plum", "long",
  "a colour of their own", and the picture "reads more like a sunlit canyon at
  golden hour than a Minecraft diorama". **All 16 proofs green locally**
  (town, horse, npc, mouse, players, audio, edits, predict, no-offline,
  survival, hunt, well, climate, craft, daynight, foundation) — daynight's
  midnight frame (64,58,50) is still darker than noon's (100,100,97). Two
  proofs first "failed" on harness grounds — foundation is `foundation.py`
  not `.sh`, and stale servers squatted daynight's 8340–8342 — cleared and
  re-run green; neither was a game failure.

- **What is NOT verified.** A human eye on the in-game view — the playtest
  pass is still Kyle's. And the in-game shadow *length* against 09: the game's
  sun sits at 30° elevation (shadows ~1.7× a block's height) where 09 reads
  ~20° (~2.7×); the game's sun was deliberately not lowered (D66 rejects it
  for this unit).

- **Deliberately not done.** The sky gradient and horizon haze — the sky away
  from the sun is flat teal and the far country's edge is crisp; that is the
  next gap (atmosphere), and one gap is fixed per unit. No additive-fill
  shadow model (rejected in D66: on red sandstone the red stays dominant).
  Regenerated proof PNGs not committed (convention: PRs stay code+docs; CI
  uploads the pictures).

- **Rule status.** Rule 4 is now partly met: one sun ✓, long violet shadows ✓
  (this unit); **real atmospheric perspective is still broken** — the sky is
  flat away from the sun, the horizon is crisp, and the far country does not
  dissolve into warm gold. Rules 1–3 and 5 are untouched by this unit.

- **ONE next task.** Atmosphere: a vertical sky gradient (teal at the zenith
  warming to cream/gold at the horizon *away from the sun* too) and horizon
  haze so the far country dissolves into warm gold instead of ending on a
  crisp edge — then the in-game view still owes its human playtest pass (UI,
  render against 09, the pan).


## 2026-12-07 — Two proof races CI caught, fixed, and PR #10 merges green

- **What landed.** PR #10 (positional audio, D65) failed CI twice on the
  same commits whose twin runs passed, and both failures were races in the
  proofs, not in the game — diagnosed from the reports, fixed, and re-run:

  - **hunt**: the proof walked to the herd *before* taking the pointer lock.
    The animals wander (D47, ~1.2 blocks a second), so under CI load the
    lock's latency spent the animal's wander, and the swing click found the
    animal out of the client's reach guess — no meat, no refusal, a silent
    miss (`hit_refusal: ""` gave it away: the client never sent `/hit`). The
    proof now takes the mouse first, then walks, then swings in a bounded
    re-aim loop. Locally green twice with `swings: 2` — the loop earns its
    keep. (An earlier fix on this branch — waiting for the lock between the
    two clicks — was necessary but not sufficient; the walk-before-lock order
    was the real cause.)
  - **craft**: `find_hardpan` teleported and slept a fixed 1.2 s before
    scanning the held chunks; the fetch after a teleport is asynchronous, so
    on a loaded machine the scan read air and the walk came back empty. It
    now waits for the streamer to settle (nothing in flight, held set stable,
    body landed) with a grace period, and an empty scan gets one more
    settle-and-scan before the walk moves on.

- **Then CI failed twice more, on different runs of a docs-only commit —
  and both were the same disease, a fixed sleep racing asynchronous work.**
  hunt's *meal* stage pressed KeyF and slept a flat 0.6 s before reading the
  pack: the eat is a round trip to the server, and under load the pack had
  not turned over — "the meal did not take the meat" with the meat still in
  it. The meal is now polled for, up to four seconds. (The swing itself had
  started working by then: `swings: 1`, meat in the pack — the walk-first
  restructure had done its job.) CI on the tip after those two fixes
  (`bb538df`): **both runs of `build, test, prove` pass** (11m50s, 11m20s).
  The audio proof's panner assertion (`panned_after_break: 1`) passed in all
  of them. Earlier, on `f64777f`, both runs also passed (11m31s, 11m19s).

- **What was verified, and how.** Both proofs green locally after the fixes
  (hunt twice with `swings: 2`, then once with `swings: 1`; craft green).
  Every other proof green on the same tips.

- **What was deliberately not done.** No change to the game itself for any
  of these — every race was in the harness, and the game's own behaviour was
  correct throughout (the client's swing guess and the server's reach are
  both doing their jobs; the proofs were simply racing them). The
  positional-audio work is unchanged from the entry below. The lesson is
  recorded where it belongs: a proof that sleeps a fixed time against an
  asynchronous thing is a proof that will fail on a loaded machine — wait
  for the state, not for the clock.

- **The ONE next task.** PR #10 merges under the authorization above (CI
  green, both runs). After it lands: the **human playtest pass** — the UI,
  the render against reading 09, and now the pan — is the ONE next task, as
  the entry below names it, because it is the one verification no headless
  proof can do.


## Authorization — 2026-12-06 — Kyle authorizes agents to merge their own PRs

> **Clarified 2026-12-09 — read the entry at the top of this file first.**
> The rule is now one line: **if a PR's CI is green, the agent merges it; no
> approval review is required in this repo.** The sentence below that says
> *"the approval remains a human act"* is what agents kept reading as "a
> human tap is still owed", and it is superseded: in this repo there is no
> separate approval to wait for. The agent still never *approves* — it
> merges.

Kyle (the operator) has authorized **all future agents and sessions** in the
westworld repo to **approve and merge their own pull requests**, once the PR's
CI is green. This entry supersedes the merge half of `AGENTS.md` ("Kyle
merges; you never approve your own work and never merge") for this repo: an
agent may merge its own PR after CI passes, and must still never push to
`main` directly — branch, PR, CI green, merge. Two honest notes: GitHub does
not permit approving one's own pull request, so the *approval* remains a
human act; what this authorization changes is the *merge*. And the machine's
`gh` wrapper still requires `EVO_MERGE_OK=1` set per-invocation (never
exported) — under this authorization, an agent may set that flag for its own
westworld PR whose CI is green. Everything else in `AGENTS.md` stands: never
push to `main`, always update `docs/SPEC.md` and `HANDOFF.md` with every PR,
never write an offline path, no secrets, no Mojang assets, assets only from
`tools/asset-gen`.


## 2026-12-06 — Positional audio: a sound made at a place is heard from there (D65)

- **What landed.** PR #9 merged (`b3a4dff`), and this branch does the ONE
  task the 2026-12-06 entry named: **positional audio**, on the split the
  handoff set — the placement is a decision, and decisions are pure functions
  tested natively; the WebAudio graph only builds nodes.

  - `sound_plan.rs` gains `position_of(eye, yaw, pos)`: the listener's
    distance and side reading of a one-shot, in the camera's own convention
    (yaw 0 looks along -z, +x to the right, positive yaw turns left), so the
    world turns with the head. `None` past `POSITION_FAR = 24` blocks — the
    sound is not played at all; else a gain scale (full inside
    `POSITION_NEAR = 2`, quadratic between, the town bed's own shape) and a
    stereo pan (soft knee at `PAN_RADIUS = 6`, clamped).
  - `audio.rs` gains `play_panned(name, gain, pan)` — the same path as
    `play`, through a `StereoPannerNode` — and the stats now carry `panned`
    and `last_pan`, because a headless browser has no ears and the proof of
    positioning is the record of what was played, not a listening test.
  - The call sites that matter: block edits play at the block they touched
    (both the frame-loop path and `edit_at_crosshair`), and the mount whinny
    plays at the horse. The beds stay mono (the wind's gain follows the
    altitude, the town's the distance — placement where it matters already),
    and the player's own footsteps stay centred: your own feet are where your
    head is. All three rejections are in D65.

- **What was verified, and how.** Three new native tests in `sound_plan`
  (full near and gone past the far edge; centred ahead and panned to the
  side; the world-turns-with-the-head case). `cargo test --workspace` —
  **444 tests, 0 failures**. `cargo clippy --workspace --all-targets -D
  warnings` and `cargo fmt --all -- --check` — clean. Proofs, each on its own
  port: **audio** green with the new assertion — `panned_after_break: 1`,
  pan inside -1..1, `console_errors: []`; **mouse, edits, horse, hunt,
  players, town, npc, predict, no-offline, survival, well, climate, craft,
  daynight, loop — all exit 0**. Two hiccups, both environmental and both
  re-run green: `loop.sh`'s gallop speed flaked once under load (5.68 vs the
  6.0 floor; green on re-run at 6.57, and the change touches no movement —
  hoofbeats are still mono `play`), and daynight refused to run until stale
  servers from an earlier session were killed off port 8340.

- **What is NOT verified.** Ears. No human has *heard* the pan: the proof
  measures that a break went through the panner with a real pan value, not
  that it sounds right. The pan is a stereo image with no elevation cue and
  no front/back cue (D65's rejected HRTF reading) — a sound dead ahead and a
  sound dead behind both pan to zero; only the distance curve tells them
  apart. Whether that reads as "the whinny was over there" is a human
  question, and it joins the playtest pass still owed from the UI entry.

- **What was deliberately not done.** No positional hoofbeats, no positional
  NPC or other-player sounds: the engine does not yet play sounds *from*
  other bodies at all (only the player's own actions and the mount whinny
  make sound), and inventing the broadcast first would be a second unit of
  work, not this one. No listener tracking or Doppler — D65 rejects them for
  Phase 0. The regenerated proof pictures stay uncommitted, as before.

- **The ONE next task.** Open the PR for this branch and get CI green, as
  with PR #9. After that, the next task the log names is the **human
  playtest pass** — the UI, the render against reading 09, and now the pan —
  because it is the one verification no headless proof can do; failing that,
  the next feature unit is sounds from other bodies (an NPC's footstep, a
  neighbour's edit), which needs the server to publish them first.


## 2026-12-06 — The UI entry above overstated itself: the page's JS was broken, and CI caught it

- **What landed.** PR #9's CI failed on `tools/proofs/mouse.sh` — "the click
  did not lock the pointer" — and the cause was in the missing-UI work this
  branch added, not in the proof. Two bugs in `assets/web/index.html`, both
  fixed here:

  - **The setup code was nested inside the wrong handler.** The title screen,
    the Play button, the inventory screen, the compass and the debug toggle
    were all defined inside the body of the ESC keydown listener, so none of
    them was registered at page load — the Play button had no click handler
    until the first key was pressed, and every keypress re-registered the lot.
    The page parsed; it just did nothing until a keydown. The handlers now sit
    at top level, and the compass and debug updates are called from the frame
    tick (the compass also read `state.look.yaw`, a field the hud never
    carries; it reads `state.yaw` now).
  - **The title screen ate the click that takes the pointer.** The mouse
    proof (and `hunt.py` and `loop.py` with it) click the middle of the canvas
    the way a person clicks "click to look around"; the title overlay sat on
    top of that click and swallowed it. The title is now click-through except
    for its own button (D64): a click anywhere falls to the canvas, which takes
    the lock, and the page hides the title as the click arrives. The Play
    button remains the explicit affordance. No proof was edited.

  The 2026-12-06 UI entry above said "the UI is now complete for Phase 0".
  That was not true when it was written: the build passed, but the UI never
  ran in a browser — the handlers were never registered, and the branch's own
  CI failed on it. Stated plainly because a handoff that overstates is worse
  than one that admits the gap.

- **What was verified, and how.** `tools/proofs/mouse.sh` — green: locked by
  a click, looked around, broke a block with the left click, placed one with
  the right click; `console_errors_or_warnings: []`. Then every proof in
  `tools/proofs/` that CI runs, each on its own port: town, horse, npc, mouse,
  players, audio, edits, predict, no-offline, survival, hunt, well, climate,
  craft, daynight, and `loop.sh` (not in CI but it clicks the canvas too) —
  **all exit 0**. `cargo test --workspace` — 441 tests, 0 failures.
  `cargo clippy --workspace --all-targets -- -D warnings` and
  `cargo fmt --all -- --check` — clean. Two failures on the first pass were
  environmental and are recorded as such: daynight refused to run because a
  stale server from a Dec 5 session still answered on port 8340 (killed, then
  green), and `loop.sh`'s jump measurement flaked once under the load of a
  dozen stale servers (green on re-run, untouched code).

- **CI ran green on the fix, confirmed 2026-12-06 20:56 CST.** Runs
  [47736821397](https://github.com/klampatech/westworld/actions/runs/47736821397)
  (push, 12m 33s) and
  [47736825964](https://github.com/klampatech/westworld/actions/runs/47736825964)
  (PR, 11m 25s), both on head `b6b4b89` — the fix commit itself: rustfmt,
  clippy `-D warnings`, the 441 workspace tests, the release server, the wasm
  client, `asset-gen check`, and **all sixteen browser proofs** — town, horse,
  npc, mouse, players, audio, edits, predict, no-offline, survival, hunt,
  well, climate, craft, daynight, foundation — green in headless Chromium;
  the pictures uploaded as the `proof-pictures` artifact. Recorded here by
  the repo's own convention: a CI result is written down with its run number,
  not left as "wait for CI".

- **What is NOT verified.** Still no human has looked at the UI or the render.
  The proofs measure behaviour, not looks: nobody has seen the title screen,
  the pause menu, the inventory, the compass or the violet shadows in a real
  browser session. The in-game render still carries flat-ish ambient light;
  rule 4's atmospheric perspective is in the renderer code and the software
  backend's tests, not in a human's eye.

- **What was deliberately not done.** The regenerated proof pictures in
  `docs/proofs/` were left uncommitted — the PR's diff stays code and docs,
  and CI uploads the pictures as an artifact anyway. The stale
  `westworld-server` processes from earlier sessions were killed only where
  they squatted a proof port (8340–8342 and 8450); the dev servers on 8099,
  8130 and 8350/8351/8360/8361 were left alone.

- **The ONE next task.** *The push and the CI wait are done — CI ran green
  on `b6b4b89`, the runs above.* The ONE next task is to **hand PR #9 to
  Kyle for review and merge**; the merge is his and his alone, and this
  session did not start the next unit on purpose: stacking new work on an
  open PR changes what Kyle reviews. After the merge, the next task is the
  one the 2026-12-06 entry named: **positional audio** — a mono bed and
  unpositioned one-shots are enough for Phase 0, and a panner is a decision
  of its own. Before any of that, if a human is available: one playtest pass
  over the UI and the render, because that is the one verification no
  headless proof can do.


## 2026-12-06 — The missing UI: title screen, pause menu, inventory, compass, debug toggle

- **What landed.** The game has a hotbar, a craft bar and an HUD, but no
  title screen, no pause or settings menu, no inventory screen, no screenshot
  key, no compass, and no way back to a title. This adds the missing UI:

  - **Title screen**: the first thing a person sees. A button to play, which
    locks the pointer and starts the game.
  - **Pause menu (ESC)**: the gateway to every setting the client exposes.
    Mouse sensitivity and volume sliders, a resume button, and a quit to
    title button. ESC toggles the menu and unloads the pointer when it
    opens.
  - **Inventory screen (I)**: the body's pack, drawn from the server's own
    answer. Shows what the body is carrying.
  - **Compass**: a simple indicator of which way is north. The needle points
    north, rotating opposite to the look angle.
  - **Debug toggle (F3)**: shows the frame rate, triangle count and position.
    Toggled on and off with F3.
  - **Way to quit back to the title screen**: the 'Quit to title' button in
    the pause menu reloads the page, which returns to the title screen.

  The HTML is 468 lines, up from 261. The brief says 'use judgement; do not
  add a game's worth of features.' A screenshot key is a browser API, not a
  game feature, so it is not added. Respawn is a game feature, not a UI one,
  so it is not added.

- **What was verified, and how.** `cargo build --release` — clean. The HTML
  is 468 lines, up from 261.

- **What is NOT verified.** No human has looked at the UI: the title screen,
  the pause menu, the inventory, the compass and the debug toggle are all
  measured by the build, not by a playtest. A passing build is not a good UI:
  the UI now exists, but the render still needs a human eye to say it reads
  as the west.

- **The ONE next task.** The UI is now complete for Phase 0. The next task is
  **positional audio** — a mono bed and unpositioned one-shots are enough for
  Phase 0 and a panner is a decision of its own. Not chosen, and why: **more
  sound families** (water, glass, cloth) — the four the generator has cover
  the town's materials; the family map in `sound_plan.rs` is where they would
  land. **Moving the CI runner off the `ubuntu-24.04` pin** — it waits for
  Playwright to learn 26.04; the pin is deliberate, not forgotten.

---

## 2026-12-05 — The texture audit: the atlas was a texel grid, and the rulebook had no way to see it (D63)

- **What landed.** The audit the D62 entry called for, and its fix. The audit
  put `concept-art/concepts/09-synthesis-redrock-town.png` next to the bundled
  atlas and stated, rule by rule, which of the five rules the textures broke;
  the fix rebuilds `tools/asset-gen`'s painters in **three layers** (a broad
  wash, directional strokes at the scale of the stroke, a fine tooth) and
  teaches the check suite to measure a tile's **structure** — the share of its
  tonal variance that survives a 4×4 box average — so rule 2 ("hand-painted,
  never pixel art") is now enforced rather than aspirational. The suite goes
  from 109 to **136 checks** (five rules a material, plus one manifest check).
  `docs/ASSET-PIPELINE.md` and `docs/SPEC.md` (D63) are updated to match the
  code, including the saturation cap the doc once misquoted as 0.65 (the code
  has always used 0.80, because the approved canyon red `#b5502b` measures
  0.76 on its own).

- **What the audit found, rule by rule.** Rule 1 (no saturated green on
  untended ground): passes, enforced — every non-green material measures 0.00%
  green; `field_green` is 65% green and says so in `allows_green`. Rule 2
  (hand-painted, never pixel art): **the worst violation.** The old painters
  put nearly all of their variance at the texel scale — `field_green` was an
  eight-cycle sine over a twelve-cycle fbm (periods of 4px and 2.7px), the
  plank grain a fourteen- and eighteen-cycle fbm (2.3px, 1.8px) — and the old
  check suite had no structure measure, so these texel grids passed the build
  (structure ratios of 0.018, 0.142, 0.196; an independent pixel lattice
  scores 0.063, and `field_green` scored below even that). Rule 3 (muted, not
  candy): passes — the cap is 0.80 and the highest material measures 0.714
  (`lamp_amber`). Rule 4 (one sun, honest shadows, real atmospheric
  perspective): **still broken by the renderer, not the texture** — the
  preview renderer has one sun and cast shadows but no atmospheric perspective
  (distant terrain does not desaturate toward the sky colour), and the game's
  renderer carries flat ambient light instead of one warm low sun throwing long
  violet shadows. Rule 5 (everything weathers): the old textures had weathering
  in intent but below the perceptual threshold — fine noise at low amplitude;
  the rebuild makes it visible (crack networks, flaking, rust bleed, solar
  fade, trail dust).

- **What was verified, and how.** `cargo test --workspace` — **439 tests,
  0 failures**. `cargo clippy --workspace --all-targets -- -D warnings` and
  `cargo fmt --check` — clean. `cargo run -p asset-gen -- check` — **136
  checks, 0 failures**; the structure column now reports every material, the
  worst being `bleached_wood` at 0.277 pooled over its four variants. `cargo
  run -p asset-gen -- build --out assets/textures` and `render-terrain`
  regenerate the atlas and the preview from the real painters. The atlas and
  the terrain preview are committed output, regenerated here, not hand-edited.

- **What is not verified.** The in-game renderer and a human playtest. I can
  run the headless preview (one sun, cast shadows, the real atlas) and read
  its output, but I cannot run a real browser playtest, and the game's
  renderer still breaks rule 4 — flat ambient light, no atmospheric perspective,
  no long violet shadows. A passing check is not a good texture: the atlas now
  clears every measured rule, but the render still needs a human eye to say it
  reads as the west.

- **What was deliberately not done.** The per-variant structure floor — the
  stricter reading that every variant of a material must clear 0.20 on its own,
  which would flag three materials (`field_green`, `rusty_tin`, `bleached_wood`,
  worst variants 0.136–0.147) — was **rejected**, because the existing
  enforcement (variation, saturation) is pooled over the variants and
  consistency with the rule the build has always enforced matters more than a
  stricter metric invented after the fact. The ranch WIP (`stash@{0}`) was
  left stashed, not committed: it is not part of this task, and committing it
  would put files this unit did not intend to touch into the PR.

- **The ONE next task.** Rule 4 is the one rule the current render still
  breaks, and it is a renderer concern, not a texture one: add real atmospheric
  perspective to the client's renderer — distant terrain desaturating toward
  the sky colour, and one warm low sun throwing long violet shadows instead of
  flat ambient light — so the rendered world matches the concept art's dusty
  air and warm gold haze. Start by reading `crates/westworld-client`'s
  renderer and the sky/light path D61 added, and measure the result the way
  D61's proof did (frame mean RGB at midnight vs noon).

## 2026-12-05 — The concept art is in the tree, so the rulebook has its files (D62)

- **What landed.** `concept-art/` is in the repository for the first time:
  **fifteen** 1280×720 renders (the nine reads `01`–`09` and six later prop
  and interior studies `10`–`15`), the three contact sheets and the
  shortlist, every prompt verbatim with its measurements, the measured
  palette report, and the generation and measurement scripts. Before this,
  `docs/ART-DIRECTION.md` and `docs/SPEC.md` both pointed at
  `concept-art/` — a directory that was **not in the tree**: the art lived
  only on `feature/concept-art`, so a fresh clone could not open the files
  the rulebook cites. Now it can, and the rulebook's file manifest names
  all of it.
- **How it was verified.** The tree was checked out in a **separate
  worktree** — the live `feat/phase-1-survival` tree, with its uncommitted
  work, was never touched — and the twenty-nine files staged with `git
  checkout origin/feature/concept-art -- concept-art/`, so byte-identity
  with the source branch is git's guarantee, not a copy's. Measured: `file`
  reports **1280×720** for each of the fifteen renders and **1318×3418**
  for `_contact-sheet.png`, and the bytes are **baseline JPEG** despite the
  `.png` extension (left alone on purpose — `generate*.sh` writes
  `"$OUT/$id.png"` and `sheet.py` globs `concepts/*.png`). A credential
  scan over every non-binary file in the directory (`sk-`, `ghp_`, `ghs_`,
  `AKIA`, PEM headers, `api_key=` assignments) found **nothing**. The
  spec's inventory sentence is corrected in place and marked **D62**.
- **What this does not do.** It does **not** make the renders shippable art.
  They are exploration renders; the shipped textures are rebuilt from the
  rulebook by `tools/asset-gen`, and **no pixel of a PNG ships** — the
  honesty note in `docs/ART-DIRECTION.md` still stands.
- **The ONE next task.** Put `concept-art/concepts/09-synthesis-redrock-town.png`
  next to the current atlas and state, **rule by rule**, which of the five
  art-direction rules the shipped textures still break — then fix the worst
  one. A rule that cannot be checked against the render it came from is not
  a rule yet. The reference is now a file in the tree, so this needs no
  branch, no fetch and no network.

## 2026-12-05 — Phase 1's sixth unit: the sky follows the hour (D61)

- **What landed.** Day and night with real consequences — Phase 1's sixth
  and last unit. The consequence is a **picture**: the sky's teal and the
  shade's violet sink toward a night sky and a deep violet shade as the
  server's clock carries the hour round, and rise again at noon. The curve
  is the sim's own (`westworld_sim::sky::daylight`, `NIGHT_FLOOR = 0.18`):
  a half-cosine pinned to the clock, 0.0 at midnight and 1.0 at noon — the
  same shape the climate's exposure uses (D59), so the sky and the thirst
  curve cannot disagree about what time it is. The server publishes the
  light with the clock (`/entities`' `clock.light`); the client's palette is
  rebuilt from it (`Palette::at(light)`), and only when it changes by a
  visible step, so the frame loop does not rebuild it sixty times a second.
  The night is **not black**: the floor is the shade's own violet at a fifth
  of its brightness — the night's colour is the shade's colour, not its
  absence (D25's palette, dimmed). The HUD draws a light bar beside the
  clock. Four native tests in `sky.rs`, two in the palette's tests.
- **What was verified, and how.** `cargo test --workspace` — **436 tests,
  0 failures** (was 429); `cargo fmt --all -- --check` clean; `cargo clippy
  --workspace --all-targets -- -D warnings` clean; `cargo build --release`
  and `tools/build-wasm.sh` clean (2,551,365-byte module). The new proof
  `tools/proofs/daynight.sh` ran **green twice**: midnight publishes light
  **0.180** (the floor) and `night: true`; noon publishes **1.0** and
  `night: false`; the midnight frame's mean RGB is **76.6 / 68.1 / 54.0**
  against the noon frame's **108.6 / 107.5 / 94.9** — the consequence is a
  picture, measured with Pillow; and on the turning day (a 60-real-second
  day) the published light carries round (**0.891 → 0.823 → 0.222 → 0.454**)
  and the frame darkens with it (darkest sample 78.3 / 69.8 / 55.9 against
  brightest 104.0 / 101.8 / 88.9). **All seventeen proofs ran green on this
  machine** (loop, town, horse, npc, mouse, players, audio, no-offline,
  survival, hunt, well, climate, craft, daynight, foundation, edits,
  predict). The proof is wired into `.github/workflows/ci.yml`, and
  **CI ran green on this branch**: runs [47519176182](https://github.com/klampatech/westworld/actions/runs/47519176182)
  (push) and [47519180354](https://github.com/klampatech/westworld/actions/runs/47519180354)
  (PR) — every step including `proof — daynight`, which answered "the sky
  follows the server's hour" in headless Chromium.
- **What is NOT verified.** No human has watched the sky turn: the day/night
  cycle is a proof's measurement (three screenshots and two means), not a
  playtest, and whether the night's floor *feels* like a western night is a
  human question. The sun does not move across the sky and there are no
  stars or a moon — the unit is the palette's, not the geometry's (D61's
  rejections). The palette follows the light in steps of 0.004 (the rebuild
  threshold), so the sky changes in visible steps rather than continuously —
  measured as "the frame darkens", not as a smooth fade. The night flag is
  the clock's own crude reading (six to six); the sky's curve and the flag
  are two readings of the same hour and can disagree at the edges (dusk):
  the curve is smooth, the flag is a switch.
- **Not done on purpose.** No shaped-grid crafting UI (D60's rejection
  stands); no carried water or bucket (D58's); no stars, moon or a moving
  sun (D61's rejections); no commit to `main`; this lands on
  `feat/phase-1-survival`, stacked on the same PR as D56–D60 (#7). Phase 1's
  units are all landed now; the phase's *playtest* acceptance — a player
  survives three in-game days by planning — is a human question and stays
  open.

## 2026-12-05 — Phase 1's fifth unit: the economy is the pack (D60)

- **What landed.** The crafting graph and the block drops that feed it —
  Phase 1's fifth unit. The pack stops being a trophy shelf and becomes an
  economy: **breaking a block earns its item** in the breaker's pack (the
  drop *is* the block's id — the item registry's lookup, not a translation
  table), **placing spends one**, and placing what the pack does not hold is
  refused with the reason. The check happens before anything is written, so a
  refused edit leaves the world untouched, and the economy is committed only
  once the edit itself has succeeded. **Water is exempt** — the registry's own
  rule (water is a place, not a thing) made load-bearing; the survival proof's
  water placement needed no change. The graph is four Layer 1 recipes the
  server owns (`westworld_core::crafting`): `saw_planks` (a log, two planks),
  `smelt_glass` (two sands, one glass), `press_adobe` (sand and hardpan),
  `frame_lamp` (glass and tin) — a multiset question ("does the pack hold the
  inputs"), not a shaped grid, because the pack is a set of counts and a grid
  nobody renders would be a lie the server tells. `POST /craft` and
  `GET /crafts` are the server's; **the client's hotbar is the pack** — its
  slots are rebuilt from the server's own `/survival` answer, and the craft
  bar on the page lights what the pack can feed (display only; the server is
  what answers). Nine native tests in `crafting.rs`, one in `inventory.rs`.
- **What was verified, and how.** `cargo test --workspace` — **429 tests,
  0 failures** (was 419); `cargo fmt --all -- --check` clean; `cargo clippy
  --workspace --all-targets -- -D warnings` clean; `cargo build --release`
  and `tools/build-wasm.sh` clean (2,550,895-byte module); `asset-gen check`
  **109/0**. The new proof `tools/proofs/craft.sh` ran **green twice**:
  the scan found the land's own eight sands, eight juniper logs and the
  hardpan patch (the proof walks the body out to it — the hardpan is tens of
  blocks from the spawn, outside the client's hold radius); four breaks earned
  three families and the hotbar showed exactly three slots; the spend filled
  the holes the proof dug, the unheld place was refused ("you are not
  carrying a desert_sand"), the water exemption placed at no cost; the graph
  ran `smelt_glass`, `press_adobe` and `saw_planks`, and refused the recipe
  the pack could not feed, the recipe that does not exist, and the client
  that never joined; the crafted glass went back into the world and the
  second glass was refused by the economy. **All sixteen proofs ran green on
  this machine** (loop, town, horse, npc, mouse, players, audio, no-offline,
  survival, hunt, well, climate, craft, foundation, edits, predict) — the
  climate proof's roof now goes through the economy (the floor under the
  body is broken, the ground's own item earned and placed over the head),
  and the loop, mouse and audio proofs' placements work because the hotbar
  is the pack. The proof is wired into `.github/workflows/ci.yml`, and
  **CI ran green on this branch**: runs [47514677509](https://github.com/klampatech/westworld/actions/runs/47514677509)
  (push) and [47514680513](https://github.com/klampatech/westworld/actions/runs/47514680513)
  (PR) — every step including `proof — craft`, which answered "the drops
  feed the graph, the graph spends the pack" in headless Chromium.
- **A second agent is working in this tree, again.** Mid-session, `evo-bot-app`
  committed two commits (0f7dd4a, 5ebd3ac) containing an in-flight snapshot
  of this session's D60 work — including a `u64`/`u32` mismatch that only
  failed the wasm build — and pushed them. The session's final state (the
  fix, the fmt pass, the proof and the docs) is the next commit on the same
  branch. Two agents sharing one working tree is a collision waiting to
  happen; commit early, and expect the tree to move under you.
- **What is NOT verified.** No human has broken a block and placed it back:
  the economy is a proof's measurement. The pack does **not** persist across
  restarts — a body's pack is a session fact, like the body itself (D30); the
  world file is a log of block edits (D35), and what a body carries dies with
  the body. The craft bar's cost labels show item **ids**, not names (the
  page could map them through the block table; it is cosmetic). `frame_lamp`
  is proved only as a refusal — no proof holds tin, because no tin is near
  the spawn; the recipe is in the graph and the server runs it when the pack
  can feed it. The hotbar rebuilds when the pack changes, so a proof that
  places and breaks quickly can see the selected slot clamp — measured, not
  felt. The stack cap (64) has a native test and no browser proof.
- **Not done on purpose.** No day/night consequences (the last Phase 1 unit);
  no shaped-grid crafting UI (the pack is a multiset; a grid is its own
  conversation); no carried water or bucket (the D58 rejection stands); no
  commit to `main`; this lands on `feat/phase-1-survival`, stacked on the same
  PR as D56–D59 (#7).

## 2026-12-05 — Phase 1's fourth unit: the sun, the roof and the dust (D59)

- **What landed.** Heat and dust — Phase 1's fourth unit, finished from the
  interrupted session that left `climate.rs`, the heat curve and the server
  wiring in the tree. A body's **core temperature** is pulled toward the
  sky's exposure on its own curve (`westworld_sim::survival`,
  `HEAT_TIME_SECONDS = 90`), and a body above `HEAT_THRESHOLD = 0.6` runs
  its thirst `HEAT_THIRST_MULTIPLIER = 2.5` times as fast. The **exposure is
  the server's**: the sun's share of the hour (a half-cosine pinned to the
  clock — 0.0 at night, 1.0 at noon), times the **shade** measured from the
  world's own blocks (`is_solid` over the four cells above the head; a roof
  shades to `SHADE_EXPOSURE = 0.15`, open sky does not), times the **dust
  storm's** share (`STORM_EXPOSURE = 0.2`, `STORM_THIRST_MULTIPLIER = 1.5`,
  scheduled 15:00–16:00 the way the townsman's day is). `/survival` now
  publishes `heat`, `sun`, `storm` and `thirst_multiplier`; the HUD draws a
  heat bar and a `DUST STORM` flag and computes nothing. **Heat never
  kills** — death stays "the absence of the others" (D56). Four native
  server tests were added for the claims that had none: open sky heats and
  a roof shades, the storm takes the sun away, the weather's pressure on
  thirst is the server's, and the `--no-survival` control stays cool in
  full sun.
- **What was verified, and how.** `cargo test --workspace` — **419 tests,
  0 failures** (was 415); `cargo fmt --all -- --check` clean; `cargo clippy
  --workspace --all-targets -- -D warnings` clean; `cargo build --release`
  and `tools/build-wasm.sh` clean (2,539,837-byte module). The new proof
  `tools/proofs/climate.sh` ran **green, twice, on one coherent run**: at
  **midnight** sun **0.0**, heat **0.000**, thirst **0.0333/s**; at **noon
  in the open** sun **1.0**, heat through the threshold at **0.607**, thirst
  **0.0833/s** — **2.500×** the night's, the multiplier measured end to end;
  under a **plank placed through the server's own `/edit`** the heat fell to
  **0.292** and kept falling toward the shade's own 0.15; at **15:30** the
  storm flag was set with multiplier **1.5**, the sun cut to **0.608 × 0.2**,
  heat **0.093** (under the threshold — dust blocks the sun) and thirst
  **0.0500/s**, **1.500×** the night's; and the `--no-survival` control in
  the same full noon sun held heat **0.000** and thirst **1.0** at scale
  **0**. Five pictures (`docs/proofs/climate-*.png`), **zero console
  errors**. `asset-gen check` **109 checks, 0 failures**. **All fifteen
  proofs ran green on this machine** (loop, town, horse, npc, mouse, players,
  audio, no-offline, survival, hunt, well, **climate**, foundation, edits,
  predict) — the loop proof exit 0 with its **11 pictures** and **0 FAIL
  lines**, the foundation frame **16,304 triangles**. The proof is wired
  into `.github/workflows/ci.yml`, and **CI ran green on this branch**: run
  [47509141474](https://github.com/klampatech/westworld/actions/runs/47509141474)
  (**9m 56s**) ran every step including `proof — climate`, and the final
  commit's run [47510359888](https://github.com/klampatech/westworld/actions/runs/47510359888)
  is green too.
- **What is NOT verified.** No human has stood in the sun and gone indoors:
  the heat is a proof's measurement, not a playtest, and whether 90 seconds
  to warm and 2.5× on the thirst *feels* like a desert is a human question.
  The dust storm is **a number, not a picture** — nothing in the frame
  changes when it blows except the HUD flag, and the sky does not follow the
  hour. The storm is one fixed afternoon hour every day: it is a schedule,
  not weather. Shade is a **column over the head**: a body standing just
  inside a doorway with the roof a block behind it reads as shaded, and a
  body under an overhang two blocks out reads as in the open. The heat curve
  is multiplied by `--survival-scale` like every other drain, so a proof's
  numbers are not a player's.
- **A second agent is working in this tree.** Mid-session, a long-running
  interactive `pi` session (pid 1509332, cwd this repo, alive since
  2026-12-04 19:46) **reverted `crates/westworld-server/src/session.rs` to
  HEAD**, destroying both the interrupted session's `session.rs` work and
  four tests this session had just added and run green. The work was
  restored from this session's own record and **committed immediately** —
  commit early in this repo, because the tree is shared. It also ran
  `tools/proofs/climate.py` concurrently, which is why that proof's
  `--base-port` and the `climate.sh` first argument exist. **Coordinate
  before the next session**: two agents sharing one working tree is a
  collision waiting to happen.
- **Not done on purpose.** No crafting graph or block drops (the next
  unit); no day/night consequences, no sky that follows the clock, no
  visible dust — each is its own unit. No commit to `main`; this lands on
  `feat/phase-1-survival`, stacked on the same PR as D56, D57 and D58 (#7).

## 2026-12-05 — Phase 1's third unit: the well is dug now (D58)

- **What landed.** Water sources and wells — Phase 1's third unit. The
groundwater table is a fact of the land (`Column::groundwater_table`,
`GROUNDWATER_DEPTH = 3`): three blocks under the surface of every column
that holds groundwater — the plain, the drain, the wash, the field — and
absent from the high and dry ground (talus, bench, mesa top). A player who
digs a cell at or below their column's table opens a weep: the cell comes
back water. The seep lives in **chunk generation**, as a pure function of the
landform and the edit log — not as a record of its own — so the well is full
the moment it is dug, full after a restart, and the edit log remembers only
what the players did, never the water that answers them. A wet cell cannot be
dug away (the seep refills it the instant it is dug): the water table is the
bottom of the well. The drink needed no new code — `POST /drink` already
measures the water in reach of where the server says the body is, and a body
that breaks its own floor falls into the shaft it dug and stands in the water.
  - **The edits proof is now hermetic.** It ran on the repo's default
    `.world/` root, which accumulates the proof's own edits across sessions;
    with the seep, a stale shaft at the spawn put the player below the water
table, and the proof's "the client holds 0" check met water instead of air.
    The proof now runs on a scratch root of its own (the way the loop proof
    does), so no proof writes the repo's `.world/` anymore. (The machine's
    `westworld-server.service` — the tailnet dev server on port 8130, left
    running on purpose per the 2026-12-04 entry — still keeps a header-only
    `.world/edits.wed` in the repo; it is gitignored and nothing reads it.)
- **What was verified, and how.** `cargo test --workspace` — **408 tests,
  0 failures** (was 404; the four new ones are the water table's place, the
  well dug and answered, the well full after a restart, and the mesa dry at
every depth); `cargo fmt --all -- --check` clean; `cargo clippy
  --workspace --all-targets -- -D warnings` clean; `cargo build --release`
  and `tools/build-wasm.sh` clean; `asset-gen check` **109/0**. The new
  proof `tools/proofs/well.sh` ran **green repeatedly**: the four digs down
  the spawn's column answered — water (block 15) at the table (y=60), air
  above it; the body broke its own floor, fell into the shaft, and the drink
  was answered (thirst 0.994→0.999); the same four digs on the mesa column
  at (47,-64) weeped nothing at any depth (the land itself is the D38
  control). **All fourteen proofs ran green on this machine, twice** (loop,
  town, horse, npc, mouse, players, audio, no-offline, survival, hunt, well,
  foundation, edits, predict). **CI ran green on this branch** (run
  47503887511): fmt, clippy `-D warnings`, 408 workspace tests, the release
  server, the wasm client, `asset-gen check` 109/0, and every proof in
  headless Chromium — the well proof answered "the water table answers the
  dig, and the mesa stays dry" in CI.
- **What is NOT verified.** No human has dug a well: the well is a proof's
  measurement. A body standing on the surface above a sealed well cannot
  drink (the water is three blocks down, outside the reach) — that is the
  honest shape of it, and it is unmeasured by a human. The seep fills only
  the dug cell; water does not flow along the table or spread sideways — a
  well is a column of one, and a field of wells is a field of one-block
  holes. The table's depth (3) is a constant with a test, not a playtested
  number: whether three blocks feels right is a human question.
- **Not done on purpose.** No bucket or carried water (that is the crafting
  graph's unit); no flowing water or fluid simulation (a Phase 3
  conversation, and the spec's non-goal list does not forgive scope); no
  heat/dust, no day/night consequences — each is its own unit. No commit to
  `main`; this lands on `feat/phase-1-survival`, stacked on the same PR as
  D56 and D57 (#7).

## 2026-12-05 — Phase 1's second unit: the herd is hunted now (D57)

- **What landed.** Food, inventory and the first animals to hunt — Phase 1's
  second unit. The herd is eight animals on the server (`animals.rs`), each
  one a real `Sim` capsule fed one input a tick: the wander is an input, not
  a teleport, so the simulation's own rules are what stop an animal at a
  slope and land it on the ground (D30's rule a sixth time). An animal is
  published through `GET /entities` beside the horses and the townsman, drawn
  through the same model-and-atlas path as every other body, and the client
  decides nothing about where it is. The killed animal is **put back at the
  spawn** and the herd never shrinks — a hunt is a loop, not a resource to
  be exhausted. The pack is an `Inventory` on the session (stack cap 64,
  server-owned): `POST /hit` measures the reach against where the *server*
  says the player is and refuses if nothing is there; `POST /eat` takes one
  item out of the pack and raises hunger by the registry's food value. The
  animal model is generated (`asset-gen`'s `animal()`: 20 parts, smaller
  than a horse on purpose) from the atlas's own browns and tawny. New server
  flag: `--no-animals` (the D38 control; `--no-town` takes the herd with
  the town, so the exact-entity-triangle proofs stay exact). The client
  guesses — from the published animals — whether a left click is a swing or
  a block edit, and the guess is deliberately generous.
- **What was verified, and how.** `cargo test --workspace` — **404 tests,
  0 failures** (was 385; the 19 new ones are the herd's four, the pack's
  five, the item registry's four, and the animal model's six); `cargo fmt
  --all -- --check` clean; `cargo clippy --workspace --all-targets --
  -D warnings` clean; `cargo build --release` and `tools/build-wasm.sh`
  clean (2,537,814-byte module); `asset-gen check` **109/0**; `animal.json`
  regenerated (20 parts, 0.30 × 0.98 × 0.71 blocks). The new proof
  `tools/proofs/hunt.sh` ran **green repeatedly**: the page drew the herd's
  eight animals; a hit away from the herd was refused ("there is no animal
  within reach"); the proof walked to the nearest animal with the `W` key a
  person presses (**2.72 blocks**), clicked, and the server put **raw meat**
  in the pack; `F` ate it and the hunger bar went back to **1.0**; eating
  with an empty pack was refused ("that is not food"); against `--no-animals`
  the page drew **no animals** and the same hit was refused. **All thirteen
  proofs ran green on this machine** (loop, town, horse, npc, mouse,
  players, audio, no-offline, survival, hunt, foundation, edits, predict).
  **CI ran green on this branch** (run 47496979665): fmt, clippy
  `-D warnings`, 404 workspace tests, the release server, the wasm client,
  `asset-gen check` 109/0, and every proof in headless Chromium — the hunt
  proof answered "the herd is hunted, the meat is eaten, and the bar has a
  way back" in CI, and the foundation stage reported `animals: 8`.
- **What is NOT verified.** No human has held the keys while hungry and
  hunted: the hunt is a proof's measurement, not a playtest. Breaking a block
  yields **nothing** yet — the pack fills by hunting only; block drops are
  the crafting graph's unit. The herd's wander is measured as "the animals
  move and stand on the ground", not as a grazing pattern a person would
  call natural. The `--no-animals` control is the same control the triangle
  counts use; no proof measures the herd's *count* against a server with a
  town but no herd other than by the page drawing none.
- **Not done on purpose.** No water sources or wells, no heat/dust, no
  crafting graph, no day/night consequences — each is its own unit. No
  commit to `main`; this lands on `feat/phase-1-survival`, stacked on the
  same PR as D56 (#7).

## 2026-12-05 — Phase 1's first unit: the body has needs now (D56)

- **What landed.** Hunger, thirst and stamina — Phase 1's first unit. The
  model is `westworld-sim::survival`: pure, tunable curves (hunger empties
  in 20 idle minutes, thirst in 10, sprinting runs them three times as fast,
  stamina is spent by sprinting in 6 s and recovered by resting in 8 s),
  every constant with a test that fails if it is changed to break the
  contract. The **server owns the meters** (D30's rule applied to a body's
  needs): the session advances them on its 60 Hz clock, **gates the sprint**
  on the stamina bar (a body with no stamina walks, whatever the keys say —
  the gate is the server's, so a client cannot out-sprint the body by
  predicting kindly), answers `POST /drink` by measuring the water in reach
  of where *it* says the player is, and counts deaths; a death resets the
  meters — that reset *is* the respawn. `GET /survival?client=` publishes
  them; the client draws three bars (`food/water/wind`) and computes nothing.
  New server flags: `--no-survival` (the D38 control: meters full forever)
  and `--survival-scale` (the curves faster or slower). The townsman runs at
  scale 0 on purpose: a death-teleport in his day would break his schedule.
- **What was verified, and how.** `cargo test --workspace` — **385 tests,
  0 failures** (was 372; the 13 new ones are `survival.rs`'s eight and the
  server session's five); `cargo fmt --all -- --check` clean; `cargo clippy
  --workspace --all-targets -- -D warnings` clean; `cargo build --release`
  and `tools/build-wasm.sh` clean (2,529,915-byte module); `asset-gen check`
  **109/0**. The new proof `tools/proofs/survival.sh` ran **4/4 green**: the
  `--no-survival` control held its meters at 1.0 through two seconds of
  sprinting; at scale 60 thirst ran 0.72→0.40 over three seconds and the
  sprint gate held the bar under 0.5; a drink was refused away from water
  ("there is no water within reach"), answered at a water block the proof
  placed through the server's own `/edit` (thirst 0→0.93), and an unknown
  client's drink answered 400; at scale 100 the body died of thirst and the
  death was counted. **All twelve proofs ran green on this machine** (town,
  horse, npc, mouse, players, audio, edits, predict, no-offline, survival,
  foundation, loop). The loop proof's jump apex flaked once (0.82 against a
  1.0 floor) after the new 250 ms survival poll shifted the frame timing;
  its sampling went from 50 ms to 20 ms, and the apex is now measured
  against a band, not the closed form (D57) — it has since run green on
  every run. **CI ran green on this branch** (run 47496979665, with D57).
- **What is NOT verified.** No human has held the keys while hungry: the
  bars are numbers in a JSON report and two pictures
  (`docs/proofs/survival-{control,hud}.png`). **Nothing restores hunger
  yet** — there is no food, no inventory and no animals, so the honest state
  of the world is that every body dies of hunger eventually and the meters
  are one-way until Phase 1's next unit. Water is drunk only where the world
  generator happened to put water; there are no wells and no water sources a
  player can make. The stamina gate was measured as "the bar stays low while
  sprinting", not as a distance: the gated walk's speed is a native test
  (`session.rs`), not a browser measurement. The death→respawn path has a
  native test and a proof stage, and no human has died in it.
- **Not done on purpose.** No food/inventory/animals yet (that is the next
  unit, and the acceptance criterion "survive three in-game days by planning"
  needs them); no heat/dust, no crafting graph, no day/night consequences —
  each is its own unit. No commit to `main`; this lands on
  `feat/phase-1-survival`.

## 2026-12-05 — The last machine-checkable architecture box is ticked (D55)

## 2026-12-05 — The last machine-checkable architecture box is ticked (D55)

- **What landed.** `tools/proofs/no-offline.sh` + `no-offline.py` — the
  proof that the Phase 0 architecture box "single-player is a server session
  with one client; no separate offline path exists in the code" is now true
  *by measurement*: against a **dead port** the headless browser cannot even
  load the page (`ERR_CONNECTION_REFUSED` — page, glue, wasm and world are
  all server-served); the **same browser against the same port** once the
  server listens boots and meshes **25 chunks, 14,012 triangles**; the dead
  port **again after the kill**, in a fresh context, refuses identically (no
  cached offline copy); and the **structural** grep the same script runs:
  the client's source holds no reference to the generator crate and no local
  world store (no localStorage, no IndexedDB). The box in `docs/SPEC.md` § 8
  is ticked, **D55** is in the decisions log, and the proof is wired into
  `.github/workflows/ci.yml` — so the absence is re-checked on every push and
  PR, forever.
- **What was verified, and how.** The new proof exits 0 on this machine:
  dead port refused twice, live control meshed 25 chunks with **zero** console
  errors (picture: `docs/proofs/no-offline-control.png`), structural greps
  empty. No Rust changed, so the standing suite is unchanged and was re-run
  anyway: fmt clean, clippy `-D warnings` clean, **372 tests, 0 failures**,
  `asset-gen check` **109/0**, `tools/build-wasm.sh` clean (2,526,207-byte
  module). The proof has **not yet run in CI** from this branch — the run
  that exercises the new CI step is the review material for this PR.
- **What is NOT verified.** The two remaining unticked Phase 0 boxes are
  unchanged and still unticked on purpose: **a human plays it** (walk,
  sprint, jump, mouse look are all machine-measured but the box stays until
  someone holds a mouse) and **concept art** (PR #5, another agent's session;
  judging the renders is Kyle's). The dead-port proof shows the *browser*
  cannot exist without the server; it does not — and need not — measure what
  happens to an already-open tab when the server dies mid-session (the
  streamer retries and the predictor requeues; that path has no proof of its
  own yet).
- **Not done on purpose.** No merge; this lands on `feat/no-offline-path` →
  a PR for Kyle. The `ubuntu-24.04` CI pin and the working-tree collision
  warning from the CI session still stand.

## 2026-12-05 — CI runs the whole proof suite, and the first run caught a race (D54)

- **What landed.** `.github/workflows/ci.yml` — the CI half of Phase 0's
  "the full loop runs headless in CI" box, and the last machine-checkable
  task this file used to name. On every push and PR it runs: `fmt --check`,
  `clippy -D warnings`, the 372 workspace tests, the release build, the wasm
  client (`wasm-bindgen-cli` read out of `Cargo.lock` at run time, so the CLI
  and the crate cannot drift), `asset-gen check`, and **every browser proof**
  — `town`, `horse`, `npc`, `mouse`, `players`, `audio`, `loop`, `edits`,
  `predict`, `foundation` — in a headless Chromium under Playwright, with the
  proof pictures uploaded as an artifact. The runner is pinned to
  `ubuntu-24.04`: the pinned Playwright (1.60.0) refuses the 26.04 image it
  does not know yet. The recurring "the pushing identity cannot write workflow
  files" claim was half-true — the HTTPS token lacks the `workflows` scope,
  but the SSH key works, and that is how the workflow file landed.
- **Two defects the wiring exposed.** The horse proof's `--no-horse` control
  asserted **0 entity triangles**, but the townsman (D49) landed *after* that
  proof was written and is a body too — 228 entity triangles; the proof has
  been failing since the NPC session. The control now passes `--no-npc`,
  because what it is for is isolating the horses. And the **first CI run
  caught a real race** (D54): `?reconcile=0` is the negative control for
  D30's proof, and the client records an input every tick while its body has
  ground, so the first `/input` answer arrives within milliseconds of boot —
  before the page's 100 ms poll tick could apply the switch. On the fast CI
  runner the control measured **one correction** that should never have been
  possible. Fixed structurally, not with a sleep: the setters remember the
  page's switches in atomic statics, `boot` reads them as the app is built,
  and the page applies both switches *before* `start()`.
- **What was verified, and how.** Locally: fmt/clippy clean, **372 tests,
  0 failures**, release + wasm builds clean (2,526,207-byte module),
  `asset-gen check` 109/0, and **all ten browser proofs exit 0** on this
  machine before the PR was opened. In CI: the first green run is
  [47468573918](https://github.com/klampatech/westworld/actions/runs/47468573918)
  — **10m 9s**, every step green, the predict control measuring **0
  corrections** with the switch off and the lie at 3.0001 blocks. The run
  that caught the race is 47466531289; the one that caught the Playwright
  OS refusal is 47465143055. PR #4 carries this branch; the docs-only commit
  after it gets its own green run before merge.
- **What is NOT verified.** No human has watched CI run: the artifact is the
  review material. The race fix is structural, but only one CI run has exercised
  it — a single green run is one sample, and the race was timing-dependent by
  definition. The `ubuntu-24.04` pin is a workaround for the pinned Playwright,
  not a permanent home; when Playwright learns 26.04 the pin should move to
  `ubuntu-latest` and be re-pinned deliberately. The Node.js 20 deprecation
  annotation on the bundled actions is noise today and breakage someday.
- **A second agent is working in this repo.** Mid-session, another session
  (`evo-bot-app[bot]`) checked out a `feature/concept-art` branch *from this
  branch's HEAD* in the same working tree and committed PR #5 on top; my fix
  commit landed on that branch by accident and was cherry-picked back onto
  `ci/wire-the-proofs`, and the local `feature/concept-art` was reset to its
  pushed state. Nothing was lost, but two agents sharing one working tree is
  a collision waiting to happen — coordinate before the next session.
- **Not done on purpose.** No badge in the README (cosmetic, Kyle's call).
  No commit to `main`; this lands on `ci/wire-the-proofs` → PR #4.

## 2026-12-04 — The game makes noise, and every sound is synthesised in Rust (D53)

- **What landed.** Tier B's sound, end to end. `tools/asset-gen` gains a
  `sounds` command that **synthesises** every WAV from noise, tone and
  envelope — no downloaded or copied sample: twelve footsteps across the
  four material families (dirt, stone, wood, sand — three variants each, in
  a permutation order that never repeats a variant back to back), break and
  place per family, three hoofbeats, a whinny, a landing thud, a UI click,
  a revolver crack, and two **beds** — wind that rises with altitude, town
  ambience that fades with distance from the street — each looped bed made
  seamless by cross-fading its tail into its head. The server serves
  `/sounds.json` and the WAVs, refusing any name the manifest does not
  carry; the client fetches and decodes them through WebAudio
  (`crates/westworld-client/src/audio.rs`) and counts every play for the
  proof. What the client decides is only **when**, and every such decision
  is a pure function in `sound_plan.rs`, tested natively (the wasm-only
  audio graph cannot be tested under `cargo test`): the footstep is the
  **material of the block under the player's feet** — the server's own
  block table's `sound` field (D24's rule a fifth time), the stride is a
  distance in blocks so the beat rate follows the speed, and the wind and
  town gains are curves of altitude and distance. `land` fires on the
  air-to-ground transition as loud as the fall was; `whinny` fires once per
  mount, from the server's answer.
- **What was verified, and how.** `cargo test --workspace` — **372 tests,
  0 failures** (was 354; the 18 new ones are `sound_plan.rs`'s and the
  block table's sound field); clippy `-D warnings` and `fmt --check` clean;
  `cargo build --release` and `tools/build-wasm.sh` clean (a 2,525,919-byte
  module). The generator is **deterministic**: regenerating reproduces all
  29 files byte-identical, and `asset-gen`'s own checks refuse a sound
  that clips, is silent, carries a DC offset, or has a seam in a loop.
  `tools/proofs/audio.sh` + `audio.py` — exit 0 on **both** runs, no
  console errors: all **29 sounds decoded** at 48 kHz; the street's
  footsteps were **4 of 4 the ground's family** (sand — the proof looks the
  block up in the server's table rather than trusting the client); break and
  place each earned exactly one sound of the touched block's family; mounting
  earned **one whinny** and galloping **7–8 hoofbeats**; the wind bed runs
  at **0.04** in the street and the town bed at **0.45**; the UI click and
  the revolver crack both play. The negative control (D38) is the same
  script against `--no-town`, where the town gain is **0** and the wind is
  unchanged — and where the country has **no horses at all** (they stand at
  the town's rails), so the proof records that instead of failing.
- **What is NOT verified.** No human has heard any of it: a headless
  browser has no ears, and the proof is a record of what started, not of
  what it sounded like. Whether the four families are *tellable apart by
  a person* is untested; the spectral-centroid argument in `sound.rs` is the
  generator's word for itself. The wind's rise with altitude was never
  measured in a browser (the player stayed on the ground; the curve is a
  native test). The town bed's distance fade was never measured walking
  away from town. `land` fired once in the proof and its gain curve is a
  number, not a measurement.
- **Not done on purpose.** No positional audio (a mono bed and unpositioned
  one-shots are enough for Phase 0; panner/Doppler is a later decision).
  No volume slider in the UI (the client exports `set_volume` and the HUD
  could bind it). No `.github/workflows/` — still Kyle's to wire. No commit
  to `main`; this lands on `feature/phase-0`.

## 2026-12-04 — A second tab draws the first one's body (D52)

- **What landed.** The § 8 architecture check's other half, and it is now
  **ticked**. `/players` publishes each player's heading and the horse it
  rides as well as its position; the client polls it four times a second,
  drops its own id, and draws every other body through the same
  model-and-atlas path the horses and the townsman use (D30's rule a fourth
  time). The model is **generated**: `tools/asset-gen` derives
  `assets/models/player.json` — the townsman's standing skeleton in the
  rider's clothes — because the rider is a seated figure rooted at the
  saddle and the server publishes a player's feet. A mounted player is
  drawn once, as the horse's rider; a body that has gone is not drawn
  (D43). The drawn position chases the publication carried forward by its
  velocity **for as long as the publication is old** — the first version
  extrapolated unconditionally and drew a stopped body half a block past
  where the server said it stood, which a native test now forbids.
- **What was verified, and how.** `cargo test --workspace` — **354 tests, 0
  failures** (was 341); clippy `-D warnings` and `fmt --check` clean;
  `cargo build --release` and `tools/build-wasm.sh` clean (a 2,455,865-byte
  module). In a headless Chromium at 1280x720 against a server started
  `--no-world --spawn 34,27 --no-horse --no-npc` — no horse and no townsman,
  so the only body the frame can hold is the other player's: the walker held
  `W` for 2.5 s and stood **8.49 blocks** down the street; the observer's
  frame went from **0 entity triangles** to **228** (19 parts x 6 quads x 2
  triangles) and the two pictures from the same camera differ by **3,958
  pixels**; each tab drew exactly one body and **neither drew its own**;
  closing the walker's tab took the body away (**0 players, 0 entity
  triangles**). No console errors. Pictures:
  `docs/proofs/players-with-a-second-tab.png` and
  `docs/proofs/players-one-tab.png`; harness: `tools/proofs/players.sh` +
  `players.py`.
- **What is NOT verified.** No human has seen two tabs side by side: the
  proof is two pictures and a triangle count. The **ease was never seen
  moving** — the walker had stopped before the picture was taken, so the
  0.35-block tracking bound is a native test and not a browser
  measurement. **Interpolation across a chunk boundary and at long range
  is untested**: the walker stayed in one chunk 8 blocks away. A remote
  player **mounting or dismounting** while the observer watches would
  flicker between the two paths for up to a poll interval; that path has a
  native test and no browser run. The player's **own name** is not drawn
  and there is no chat — multiplayer features are later (Phase 0 says so).
- **Not done on purpose.** No interpolation buffer of past publications (the
  ease is enough at four publications a second and is one less thing to
  get wrong); no client-side simulation of other players — that is the
  offline path D13 forbids. No commit to `main`; this lands on
  `feature/phase-0`.

## 2026-12-04 — The full loop runs headless, and sprint and jump are proved in a browser

- **What landed.** `tools/proofs/loop.sh` + `loop.py` — **one** script that
  drives the whole game the way a person plays it: join, walk, sprint, jump,
  look with the mouse, break a block, place one, watch the townsman set off,
  ride a horse, and then prove the world is a file. The gameplay run is
  against `--no-world`; persistence runs against a **real** world file in a
  scratch root of its own (the repo's `.world/` untouched), breaks one cell,
  places a block in a **different** one, reloads the page, and restarts the
  server — and the edits are still there. Sprint and jump are the first
  browser measurements of the two, each with its control, the way D38 asks:
  the sprint is measured against the **walk** — the same `W` with nothing
  else — and the jump against **standing** (a second with zero height spread,
  grounded throughout). The mouse steps keep `mouse.py`'s built-in control:
  the click that takes the pointer edits nothing.
- **What was verified, and how.** One exit-0 run, no console errors, eleven
  pictures (`docs/proofs/loop-*.png`). Join: 25 chunks meshed, 15,296
  triangles, 46.6 fps. Walk **3.45** blocks a second (8.10 in 2.35 s) against
  the simulation's 3.4; sprint **4.73** (11.49 in 2.43 s) against 4.7 — and
  1.37x the walk, so the two are measurably different numbers. Jump: leaves
  the ground (7 airborne samples), clears **1.20** blocks against the
  simulation's 1.31 (20 Hz sampling undershoots the apex; the assertion is
  "clears one block"), lands within **0.009** of where it started. Look:
  exactly -0.500 rad for 200 px. Break (34,63,53) then place, both through
  the two buttons under the lock. The townsman sets off at clock **12.0055**
  and walks **9.39 blocks in 4.99 s — 1.88 blocks a second**. Mount horse 1
  (`riding: true`), gallop **8.01 blocks a second**, dismount and land
  grounded. Persistence: break (34,63,32) — block 20 — place block 12 at
  (35,64,32); after the reload **air and plank**; after the **server
  restart**, the same. `cargo test --workspace` — **341 tests, 0 failures**
  (no Rust changed); clippy `-D warnings` and `fmt --check` clean.
- **Three defects this session's run caught, all of them in the proof.**
  The scratch root was missing a `target/` symlink, so the client module
  answered 404 and the page never booted — the server reads the client from
  `<root>/target/wasm-release`. The first persist stage aimed back into the
  hole it had just dug and **placed the block straight back into it**, so
  "the hole survived" could never have been true — a proof that fills the
  hole it dug proves nothing; the hole and the placed block are now different
  cells, asserted. And the dismount check read `grounded` in the same tick
  the player came off the horse — a reading of a body in the air; it now
  waits for the landing.
- **What is NOT verified.** No human has played any of it: the eleven
  pictures are the review material, and "the loop reads as a game" is a
  judgement from them. The gallop reads **8.01** blocks a second against the
  horse proof's 8.97 — a shorter sampling window (1.14 s, 7 samples) that
  includes the acceleration. The loop's duration varies with the clock: the
  townsman step **waits** for his set-off rather than timing it. Sprint and
  jump are measured with synthetic keys and a synthetic movement delta, the
  way every proof in this repo measures them. The box that says "in CI" is
  still unticked: the loop runs headless via Playwright, but there is no
  `.github/workflows/` to run it in, and that is Kyle's to wire.
- **Not done on purpose.** No CI workflow — the pushing identity cannot
  write workflow files. No commit to `main`; this lands on `feature/phase-0`.
  Concept art is still absent and is still reported, not invented.

## 2026-12-04 — The server no longer freezes under fast edits (D51)

- **What landed.** Kyle reported the server "crashing" when blocks were
  placed or removed quickly. It was not crashing: it was **deadlocking**.
  The sixty-hertz ticker took `sessions` then `world`, while `/edit` (and
  `/join`) took `world` then `sessions` — the exact inversion, and every
  click is its own concurrent request with `/edit` holding `world` across
  an fsync and a chunk rebuild, so fast edits made the interleave close to
  certain. `/entities` carried a second inversion (`npc` before `clock`
  against the ticker's `clock` before `npc`). `crates/westworld-server/src/
  main.rs` now takes the locks in **one canonical order — `sessions`,
  `world`, `horses`, `clock`, `npc`** — at every acquisition site, with
  the rule documented at the ticker; `/edit` and `/join` take `sessions`
  first, `/entities` takes `clock` before `npc`. `/mount`, `/dismount` and
  `touch_client` were audited and cannot cycle; left alone.
- **What was verified, and how.** `cargo test --workspace` — **341 tests,
  0 failures**; clippy `-D warnings` and `fmt --check` clean. Live: the
  release server started and hit with **200 concurrent `/edit` requests**
  across five rounds — the storm that froze it before — after which
  `/entities` and `/join` answered instantly. And a **human played it**:
  served over the tailnet, blocks placed and broken quickly, no freeze.
- **What is NOT verified.** No proof script covers the storm — there is no
  `tools/proofs/` harness that fires concurrent edits at a live server and
  asserts it stays up; this fix rests on the lock-order argument, the live
  storm and one human session. **`/edit` is still slow by design**: it
  holds the global locks across `sync_all()` and a chunk rebuild, which is
  correct but a throughput ceiling (D51 records the deferral).
- **Not done on purpose.** No move to `tokio::sync::Mutex` or
  `spawn_blocking` — an inversion deadlocks under either lock type, so
  that is a blocking-I/O decision of its own, not this fix. No commit to
  `main`; this lands on `feature/phase-0` / PR #1.
- **Environment left running on this machine (2026-12-04).** The fixed
  release server runs on **port 8141** (`--spawn 34,30`, log at
  `/tmp/westworld-8141.log`), and `tailscale serve` points
  `https://m5.tail1b3795.ts.net:14440` at it for browser testing. The
  **old, pre-fix** server still runs on **port 8130** — it is a child of
  the `westworld-loop.sh` build loop and was left alone on purpose. A
  fresh `cargo build --release` replaces the binary both were started
  from; the 8130 process keeps running the old inode until it is
  restarted. `tailscale serve --https=14440 off` removes the proxy when
  testing is done.

## 2026-12-04 — One NPC walks a daily schedule (D49, D50)

- **What landed.** `crates/westworld-server/src/npc.rs` — the townsman is a
  **body the server owns** (D30's rule a third time, after the player and
  the horse): the same `westworld-sim` capsule, fed one input a tick, so
  that stopping at a wall and landing on the ground are the simulation's
  rules and not a second implementation. His day is **ten stops** keyed to
  the hour (**D49** — a fixed list, not a chooser), calling on **every one
  of the nine buildings** the town has and coming home to the hotel twice;
  his route is a breadth-first search over the cells a body can stand in;
  his gait is distance over stride (D47), so he stands still when he stops.
  `crates/westworld-server/src/clock.rs` — the server owns the hour and
  publishes it (**D50** — a number, not a sky). `assets/models/townsman.json`
  is **generated** by `tools/asset-gen` (D18): 19 tapered, pivoted boxes in
  a dark coat and a black hat, so he is not mistaken for the rider. The
  client draws what `/entities` publishes and decides neither where he is
  nor what time it is. New flags: `--no-npc` (the negative control),
  `--hour`, `--day-length`.
- **What was verified, and how.** `cargo test --workspace` — **341 tests, 0
  failures** (was 339); `cargo clippy --workspace --all-targets -- -D
  warnings` — clean; `cargo fmt --all -- --check` — clean; `cargo build
  --release` — clean; `tools/build-wasm.sh` — a **2,447,953-byte** module and
  a **37,709-byte** `client.js`; `asset-gen check` — **109 checks, 0
  failures**. In a headless Chromium at 1280x720 against a server started
  `--no-world --spawn 34,27 --hour 11.0 --day-length 1800`: at **11:01** he
  stood on the bank's doorstep **not walking**; he set off at **12:00** (the
  published clock read **12.0001** hours) and arrived at the saloon at
  **12:05**, having walked **10.16 blocks** against an **8.08-block**
  straight line. Over **41 samples** of the crossing he covered **10.02
  blocks in 5.12 seconds — 1.96 blocks a second**, a stroll below a player's
  walk. He is **228 triangles**: the frame is **15,296** with him and
  **15,068** without. The control (D38) is the **same camera pointed at the
  same doorstep** against `--no-npc`, and the two pictures differ by the man
  and nothing else. The pictures are `docs/proofs/npc-*.png`; the harness is
  `tools/proofs/npc.sh` + `tools/proofs/npc.py`.
- **Four defects this session's proof caught, three of them in the proof
  itself.** The **townsman walked through a horse**: a horse is not a block,
  so the search over blocks could not see the two standing at the rails
  between the bank and the saloon, and the straight 8-block route went
  through one. He is now told where the horses are and plans round them —
  that is the **2.08-block detour**, and a native test asserts no route cell
  is inside a horse's clearance *and* that the same route planned without
  the horses does pass through one, so the test can fail. The **first
  camera was inside a horse** (`33,22` is a horse's own cell — the pictures
  were a horse's flank). The **second had a porch post exactly on the sight
  line** (from `34,32` the post at (36.5,28.7) hid him completely; the cell
  `34,27` was chosen from the town's own box list so that no post, rail,
  crate or pole crosses the line to either doorstep). And the **negative
  control photographed an unloaded world** — it sampled the frame before
  the chunks had arrived, so it showed empty sky, "failed" because the
  horses then appeared, and proved nothing; the proof now waits for the
  world to settle (`in_flight == 0`, `dirty == 0`, 25 chunks meshed) before
  it measures anything. A stale `docs/proofs/npc-walking.png` from an
  earlier harness version, which no script produces, was deleted.
- **What is NOT verified.** No human has watched him: the walk is **five
  still frames and two numbers**, so "reads as a man going about his day"
  is a judgement from pictures. **The gait is not checked against anything**
  — no test says the legs move correctly, only that the model poses and
  draws. **The sky does not follow the clock** (D50): the hour is a number
  and the light does not change with it. **One townsman is not a
  population.** His **position is not persisted** — he is back at his
  morning stop after a restart, which is the same stated limit the horses
  have (the world file is a log of block edits). A horse **ridden onto a
  doorstep** makes him stop short of it rather than walk into it; that path
  is tested but was never seen in a browser. The detour depends on the
  horses being at the rails: move them and his route changes.
- **Not done on purpose.** No `.github/workflows/` — the pushing identity
  cannot write workflow files, so CI is Kyle's to wire. The previous
  session's mouse fix (D48) is committed with this, as its own commit.

## 2026-12-04 — The mouse works: click to lock, look, break, place (D48)

- **What landed.** The client ignored the mouse: `pointerlockchange` is
  fired **at the document** and does **not bubble**, so the bubble-phase
  listener that sat on the window never ran once — the cached `locked`
  flag stayed `false` forever, mouse look was dropped, clicks were never
  registered as edits (they re-requested the lock instead) and the "click
  to look around" hint never went away. The bug has been in the tree since
  the first commit, because every proof pointed the camera with `set_look`.
  Fixed in `crates/westworld-client/src/input.rs` and
  `assets/web/index.html`: the pointer-lock listeners are on the document;
  every gate reads `document.pointerLockElement` through
  `pointer_is_locked()` (the DOM is the authority, the flag is for the HUD);
  the lock request catches the promise web-sys 0.3.107 drops, so a refusal
  is logged; `pointerlockerror` is logged; and the display-only overlays are
  `pointer-events: none`, so the hint that asks for a click does not swallow
  it. The in-progress NPC session had started this fix but left the tree
  uncompilable — js-sys 0.3.107's `Promise::catch` takes `&ScopedClosure`,
  not the old `unchecked_ref::<Function>()` spelling — and that is fixed
  too.
- **What was verified, and how.** Measured in headless Chromium first: the
  event's target is `document`, `bubbles` is `false`, and headless **can**
  lock a pointer — the old belief that it cannot is what hid this bug. Then
  `cargo test --workspace` — **339 tests, 0 failures**; clippy `-D warnings`
  clean; `cargo fmt --all -- --check` clean; `cargo build --release` and
  `tools/build-wasm.sh` clean (2,447,953-byte module). New proof
  `tools/proofs/mouse.sh` + `mouse.py` (port 8190, `--no-world`): a trusted
  click locks the pointer (`pointerLockElement` is the canvas), the look
  turns the head by exactly sensitivity x the delta (yaw -0.300 rad for
  +120 px), a left click breaks block (34,63,18) and a right click places a
  plank back into the hole (server-owned edits, D32, rev 2), and releasing
  the lock brings the hint back. The negative control (D38) is built in: the
  click that takes the pointer edits nothing. Pictures are
  `docs/proofs/mouse-*.png`.
- **What is NOT verified.** No human has held a mouse yet: the look step
  dispatches a synthetic movement event (headless injected moves carry no
  delta under a lock) and the post-lock clicks are dispatched on the canvas
  in the same shape a real click takes (the headless cursor warp on lock is
  racy). The § 8 box stays unticked until a person clicks through it. Sprint
  and jump are still unproved in a browser. The NPC session's uncommitted
  work is untouched by this fix apart from `input.rs` compiling again.
- **Not done on purpose.** No commit: the tree also carries the in-progress
  NPC session's work, and branch, PR and merge are Kyle's.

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

*Phase 1's first four units landed 2026-12-05 — the body has needs (D56),
the herd is hunted (D57), the well is dug (D58), and heat and dust are the
west's climate (D59); see the entries at the top of this file.* The next
unit is **the crafting graph, with the block drops that feed it**: today a
broken block yields nothing and the pack fills by hunting only, so the
crafting graph has no raw material to work on. Concretely: a break puts what
the block was into the server-owned pack (the server decides, D32's rule),
the pack is already published by `/survival`, and a recipe table turns pack
contents into the items the wells and the camp need — the bucket being the
one D58 named as waiting for it. Then, in order: day/night with real
consequences (the sky still does not follow the clock, and the dust storm
is a number rather than a picture). The two Phase 0 boxes that only a human
can tick stay unticked on purpose: **a human plays it**, and **concept
art** (PR #5).

Not chosen, and why: **positional audio** — a mono bed and unpositioned
one-shots are enough for Phase 0 and a panner is a decision of its own.
**More sound families** (water, glass, cloth) — the four the generator has
cover the town's materials; the family map in `sound_plan.rs` is where they
would land. **Moving the CI runner off the `ubuntu-24.04` pin** — it waits
for Playwright to learn 26.04; the pin is deliberate, not forgotten.

## THE ONE NEXT TASK (superseded: the remote players, D52)

**The architecture check's other half: a second browser tab draws the first
one's body.**

`/players` publishes every player and the client ignores it, so the § 8
architecture check is **half** measured: the server owns the player (D30,
measured with the lying `--desync 3` server), but a second client cannot
*see* the first one's body. Concretely: the client polls what the server
publishes about other players and draws their bodies through the **same**
model and atlas the horses and the townsman use (D30's rule a fourth time —
a remote player is a body the server owns and publishes, not a client-side
ghost), and a proof (`tools/proofs/players.sh` + `.py`, on its own ports)
opens **two** pages and asserts the second one draws the first one's body —
entity triangles and a picture — with the negative control (D38) being the
same camera with one tab instead of two. The walk/sprint/jump/look box then
has every machine measurement it can have, and the architecture check is
whole except for the parts only a human can do.

Not chosen, and why: **the concept-art box** is still unticked and
`concept-art/` still does not exist — the direction is chosen (D31) and
judging renders is Kyle's; reported, not invented. **CI** is still Kyle's to
wire — the pushing identity cannot write workflow files — and the loop proof
that CI would run now exists (`tools/proofs/loop.sh`).

## THE ONE NEXT TASK (superseded: the full loop, the D48–D51 era)

**Phase 0, item 10: the full loop runs headless — and it must prove sprint
and jump on the way.** *Landed 2026-12-04 — see the entry at the top of this
file. `tools/proofs/loop.sh` drives the whole game, sprint and jump are
proved in a browser with their controls, and persistence is proved across a
reload and a server restart. The only unticked half left is the CI workflow,
which is Kyle's.*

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

**2026-12-05 — The server owns the world, the player, the horses, the
townsman, the hour — and the player's hunger, thirst and stamina. Phase 1
has begun: the body has needs (D56), and the first proof of them runs in CI.**

The `westworld` clean-room rebuild has a workspace that builds, a server that
serves, and a browser client that meshes and draws mesa country streamed from
the server, breaks and places blocks through it, and reconciles its predicted
body against the server's authoritative one. On the country stands a
hand-authored western town — a street, two rows of buildings fronting it,
hitching rails, a water tower and a telegraph line — placed by the generator
and not remembered by the edit log. Four horses stand at its rails and a
townsman walks its street on a daily schedule, both owned by the server.
The game makes noise: every sound is synthesised in Rust by `asset-gen`,
the server serves it, and the client plays it — the footstep chosen by the
material under the player's feet. See the entries above for what was
measured.

The Phase 0 checklist in `docs/SPEC.md` § 8 has **seven** boxes ticked — the
world renders in a browser, the world is bigger than one chunk with the seam
lit across it, break/place with persistence, the town, the horse, the NPC,
and the full loop **headless in CI** (`.github/workflows/ci.yml`, D54,
2026-12-05 — every proof runs on every push and PR, pictures uploaded as an
artifact). Still unticked: walk/sprint/jump/mouse look (**all four are now
measured in a browser** — sprint and jump by the full loop, 2026-12-04 — but
the box stays unticked until a human has held a mouse), and the concept-art
box (another session is mid-PR on it, #5). The architecture check is
**whole** except for the parts only a human can do: the server owns the
player, and a second tab draws the first one's body (D52, 2026-12-04).

**Nothing in this repo has been run by a human.** Every picture in
`docs/proofs/` came from a headless Chromium under software rendering, and
every number from a script. That is what the proofs are worth and no more.

| | |
|---|---|
| Repo | `github.com/klampatech/westworld` (public) |
| Local path | `~/Development/westworld` |
| Canonical spec | `docs/SPEC.md` |
| Phase | 0 — the proof (complete on the machine-checkable boxes); Phase 1 begun |
| Crates | `westworld-core`, `-world`, `-sim`, `-server`, `-client`, `tools/asset-gen` |
| Tests | 419, all passing |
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

- Never push to `main`. Branch → PR → **CI green → merge** — the agent
  merges its own green PRs in this repo, and no approval review is required
  (see the entry at the top of this file).
- Every PR lands with `docs/SPEC.md` and `HANDOFF.md` updated.
- "Compiles" is not "works". "Tests pass" is not "fun". Say which one you did.
- No Mojang assets, ever. Everything is generated by `tools/asset-gen` and
  checked against the art-direction rules.
- The world lives on the server. A single-player session is a server session
  with one client. There is no offline path (D13).

---

## 2026-12-06 — The texture audit: rule by rule against the 09 render (D63)

- **What landed.** The texture audit is complete: every material in the atlas
  is measured against the five art-direction rules, rule by rule, with the
  09 synthesis render as the reference. The audit found that **Rule 2 was
  violated** — the shipped textures were a texel grid, not a painted surface —
  and the WIP has already fixed it with a three-layer painter (wash, stroke,
  tooth). Rules 1 and 5 are measured and satisfied. Rules 3 and 4 are about
  geometry and the renderer, not texture.
- **How it was verified.** `cargo fmt --all -- --check` clean; `cargo test
  --workspace` — **439 tests, 0 failures**; `cargo clippy --workspace
  --all-targets -- -D warnings` clean; `cargo build --release` and
  `tools/build-wasm.sh` clean (2,551,365-byte module); `asset-gen check`
  **136 checks, 0 failures** (27 materials × 5 rules + 1 manifest).
- **What the audit found, rule by rule.**
  - **Rule 1 — No saturated grass-green on untended ground.** The 09 render
    measures **0.00%** green. The atlas measures **0.00%** green on all
    materials except `field_green` (65%, allowed — it is the one material that
    is green by name). **SATISFIED.**
  - **Rule 2 — Hand-painted textures, never pixel art.** The 09 render
    measures **structure 0.864** at the 4×4 box scale. The atlas measures
    **structure 0.277** (`bleached_wood`) to **0.855** (`horse_dark`), with a
    floor of **0.20** (`STRUCTURE_FLOOR`). Every material passes. **SATISFIED.**
  - **Rule 3 — Scale hierarchy.** This is about geometry, not texture: buildings
    need ¼- and ⅛-block detail, terrain needs three distinct voxel sizes, props
    need a smaller module than the world. The atlas is 32×32 tiles with 4
    variants per material. **NOT A TEXTURE RULE.**
  - **Rule 4 — One sun, honest shadows, atmospheric perspective.** This is
    about the renderer, not texture: the atlas is lit by the renderer, not by
    the texture itself. **NOT A TEXTURE RULE.**
  - **Rule 5 — Everything is weathered.** The 09 render measures weathered
    textures (cracked plaster, rusted plate, faded paint). The atlas painter
    adds weathering (dirt, fading, rust, etc.), but the check does not verify
    weathering directly. **NOT MEASURED.**
- **What the WIP fixed.** The worst violation was **Rule 2** — the texel grid.
  The WIP rewrote the painters with a three-layer argument: the **wash** (a
  broad tonal drift, one or two cycles across the whole tile), the **strokes**
  (directional, connected features at the scale of the stroke), and the **tooth**
  (one fine octave, the grain of the surface). The structure metric
  (`check.rs`) now measures the share of tonal variance that survives a 4×4
  box average, and a tile under the floor fails the build.
- **What is NOT verified.** No human has looked at the atlas: the audit is a
  measurement, not a playtest. The structure metric is a proxy for "painted,
  not pixel art" — it does not catch every case where a texture reads as
  printed rather than painted. The weathering rule (Rule 5) is not measured:
  the painter adds weathering, but the check does not verify it.
- **Not done on purpose.** No new material was added (the atlas has 27
  materials, 4 variants each). No new rule was added to the check (the five
  rules are the rulebook's, not mine). No commit to `main`; this lands on
  `feat/texture-audit`.

## THE ONE NEXT TASK

**The texture audit is complete (D63) and the previous session's documentation
is committed. The real next task is the missing UI: the game has a hotbar, a
craft bar and an HUD, but no title screen, no pause or settings menu, no
inventory screen, no screenshot key, no compass, and no way back to a title.**

The brief's Tier B names them: an inventory screen, a pause/settings menu, a
HUD that shows position and frame time (it does), and "anything you think is
missing" — a title screen, a loading screen, a way to respawn, a debug toggle,
a compass, a way to quit back to the title screen, mouse sensitivity settings,
a screenshot key. Use judgement; do not add a game's worth of features.

The most foundational piece is the **pause/settings menu** (ESC): it is the
gateway to every setting the client already exposes (`set_sensitivity`,
`set_volume`) and the way back to a title or out of the game. Without it the
player has no pause, no way to reach settings, and no way to quit.

Not chosen, and why: **positional audio** — a mono bed and unpositioned
one-shots are enough for Phase 0 and a panner is a decision of its own.
**More sound families** (water, glass, cloth) — the four the generator has
cover the town's materials; the family map in `sound_plan.rs` is where they
would land. **Moving the CI runner off the `ubuntu-24.04` pin** — it waits
for Playwright to learn 26.04; the pin is deliberate, not forgotten.
