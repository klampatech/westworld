# THE ART RUNBOOK

*How to make the west look like the concept art, without breaking the rules
that make the country measurable.*

**Read this before the art work, not after.** Kyle's directive is unchanged:
stop adding features and make the game look like the concept art. This file
is the execution plan for that. It is written to be executed, not admired.

Everything below was **verified on this machine** (2026-12-07). If a command
here fails, that is a finding — fix the command and record it in this file.

---

## 0. THE THREE GUARDRAILS — never break these

1. **The base atlas stays byte-reproducible.** `tools/asset-gen` *paints* it
   from `materials.rs`; CI *diffs* it. **A generated image never becomes the
   atlas.** Not as a tile, not as a background, not "just for the new
   blocks". The atlas is the country, and the country is measured.
2. **Generated art is evidence until it passes the checks.** The checks live
   in `tools/asset-gen/src/check.rs`: the saturation cap, the green rule, the
   structure floor, the palette. Run them on the image:
   ```bash
   cargo run --release -p asset-gen -- check <path-to-png>
   ```
   A failing image is a **reference**, not an asset. That is not a failure of
   the pipeline — it is the pipeline working.
3. **A mock is a reference; the shipped screen is built from the spec.**
   The contract is `docs/UI-DESIGN.md`: boxes with coordinates, colours, type
   sizes and spacing. A PNG cannot be tested, diffed or resized.

**And the one that is about behaviour, not code:**

4. **One task per turn.** Kyle's loop runs a local 35B model against this
   repo. The model is good at one coherent unit and bad at ten. Read
   `HANDOFF.md`, take the ONE task it names, do that, write it up, stop.
   A runbook item is a *unit*: a pipeline set up and proven, not a hundred
   images generated.

---

## 1. WHAT IS ALREADY INSTALLED (do not re-install, do not re-derive)

| Tool | Where | Notes |
|---|---|---|
| **Blender 4.3.2** | `/usr/bin/blender` on **m5** (the agent's box) | installed 2026-12-07. Drives headless; `BLOCKS` remesh + glTF export confirmed — **and the glTF export needs `python3-numpy`** (see § 4) |
| **Blender 5.3.0** | `/Applications/Blender.app` on Kyle's **MacBook** | the authoring machine; `blender` is on its PATH via `/opt/homebrew/bin` |
| **mmx** (MiniMax CLI) | `/home/kyle/.local/bin/mmx` | **pointed at the key proxy** — see § 2 |
| **GIMP / ffmpeg / node** | Kyle's MacBook | `export PATH="/opt/homebrew/bin:$PATH"` first — brew is NOT on a non-interactive SSH PATH |
| **Figma** | Kyle's MacBook | for the UI mocks in § 5 |
| **ImageMagick 7, rsvg, Pillow, node, cargo** | m5 | the headless-service side |

**m5 has no GPU.** Blender renders on CPU; the 3D renders take seconds, not
minutes, but the *score* (§ 6) takes half an hour and must never run in the
foreground — it steals the build box's CPU from the agent.

---

## 2. TASK — STYLE-LOCKED REFERENCE ART

**The tool.** `mmx image generate` (model `image-01`). It goes through the
**MiniMax key proxy** so it inherits the two-key pool and the failover:

```bash
mmx config set --key base_url --value http://127.0.0.1:8789
mmx config show          # base_url must read http://127.0.0.1:8789
```

Straight to MiniMax, the single key `mmx` carries dies with
`status 2067` / HTTP 402 the moment the Token Plan window closes. Through
the proxy it does not. **Never point mmx back at `api.minimax.io`.**

**The command.**

```bash
mmx image generate \
  --prompt "<the full art direction — see below>" \
  --subject-ref type=character,image=concept-art/concepts/<the-reference>.png \
  --width 1280 --height 720 \
  --seed 7 \
  --out concept-art/<name>.png
```

- `--seed` makes a render **reproducible**. Always pass one.
- `--width/--height` must be a multiple of 8, 512–2048.
- `--subject-ref` takes `type=character,image=<path-or-url>`.

**THE DRIFT LESSON — read this before you write a prompt.**
`--subject-ref` alone does **not** hold style. A thin prompt with only a
subject reference produced a **blue-sky, photoreal, green-palm** image that
ignored the art direction entirely. The fix is that **every prompt must
restate the art direction in full** — the subject reference only anchors the
*subject*, not the *style*.

A prompt that works looks like this (subject + direction, always):

```
Hand-painted western game concept art. Red sandstone canyon, pale bone cap
rock, horizontal strata bands. One warm low sun from the west, long VIOLET
shadows. Dusty gold horizon, teal zenith. Flat stylised shapes, NOT
photoreal, NO green grass, NO blue sky, no modern objects. <the subject>
```

The negations matter: the model will put a **1950s car** in a 1870s scene if
you do not forbid it, and it will make the sky blue and the grass green if
you do not forbid those.

**Where it lands.** `concept-art/` — beside the nine reads, in
`concept-art/characters/` for the cast. **These are evidence, not assets.**
They go in the repository because a reference the next session cannot see is
a reference that does not exist.

**Measure it.** `cargo run --release -p asset-gen -- check <file>`. The
rulebook is in `docs/ART-DIRECTION.md`. Three that catch the real failures:
the **saturation cap** (a flat sky-blue or oversaturated green fails it),
the **green rule** (no saturated green on untended ground), and the
**structure floor** (a tonal change that survives a 4×4 box average).

**Also available:** `mmx search web "<query>"` — the only valid search form
(`web_search` is capped at 5 per turn; this path is not). Use it to find a
reference, never to write the spec.

---

## 3. TASK — THE HERO OVERLAY

This is the **only** way a generated image reaches the game, and it is
narrow on purpose:

1. A generated image is committed as an **overlay**.
2. `asset-gen` composites it **over the generated base**.
3. **The rule checks run on the composite** — saturation cap, green rule,
   structure floor, palette — exactly as they run on a painted tile.
4. The base stays byte-reproducible and CI-diffable. The overlay is
   committed, composited and measured, but **never regenerated**.

So the guarantee gets *more* precise instead of being broken: the base is
still diffed, the overlay is still reviewable, and the composited result is
still measured. A generated image that fails the checks simply does not ship.

**Do not** replace a painted tile with a generated one. **Do not** put a
generated image straight into the client.

---

## 4. TASK — 3D, HEADLESS BLENDER

**Never Blender MCP.** MCP drives Blender's live UI, and an unreproducible
asset is an unreviewable one. Always:

```bash
blender --background --factory-startup --python <script>.py
```

The **script is the source of truth**. It must build the asset from
parameters, export glTF, and print the numbers the decision rests on. CI
runs the same script and diffs the glTF.

**D21's four requirements** — the character/figure is not allowed until all
four hold:

1. It must **not read as a voxelised minifig**.
2. It must be **consumable by the voxel pipeline** — a block grid, or a
   low-poly mesh **remeshed to blocks**.
3. The pipeline must be **reproducible from source**.
4. **glTF in, glTF out**, with the generated atlas as the shared texture
   source.

**The worked example is already written:**
`tools/props/character-prototype.py`. It builds three candidates from
source, renders them in one scene under one sun, prints the
**head-to-silhouette ratio**, and **remeshes the rigged figure to blocks**
and exports that as glTF — proving requirement 2 instead of asserting it.

**Run it:**

```bash
blender --background --factory-startup \
  --python tools/props/character-prototype.py -- --out /tmp/char-out
```

**The three traps, recorded because they cost three passes:**

- **Blender's cone puts `radius1` at the BOTTOM** and `radius2` at the TOP.
  A limb is thick at the **shoulder/hip** (top) and thin at the
  **elbow/knee** (bottom), so `radius2` is the big one. Get it backwards and
  the figure reads as a sausage.
- **Abutting parts z-fight.** Two cones that meet exactly at a ring leave
  two coincident surfaces that render as a dark seam down the body. **Overlap
  them**, and put a sphere at each joint.
- **`matrix_world` is stale until a depsgraph update.** Read it right after
  setting `.scale` and the *measurement* is wrong — and a decision read off
  a stale number is not a decision. Call
  `bpy.context.view_layer.update()` first.

**And the fourth trap, which costs the whole run:**

- **Blender on Debian runs its scripts under the `python3` on `PATH`, and
  the glTF exporter needs numpy.** Blender 4.3.2 is a Debian package, so
  `io_scene_gltf2` does `import numpy` against **`/usr/bin/python3`** — not a
  venv, not Blender's bundled interpreter. Without it the run dies with
  `ModuleNotFoundError: No module named 'numpy'` **at the export, after the
  render has already been spent**. The fix is the Debian package:
  `sudo apt-get install -y python3-numpy`. A `pip install numpy` into the
  user site does **not** work: Blender's embedded interpreter does not
  enable the user site. Probe it before a long run:
  ```bash
  blender --background --factory-startup --python-expr \
    "import bpy, numpy, os; bpy.ops.mesh.primitive_cube_add(); \
     bpy.ops.export_scene.gltf(filepath='/tmp/p.glb', export_format='GLB'); \
     print('GLTF OK', os.path.getsize('/tmp/p.glb'))"
  ```
- **A rig that exists is not a rig — and neither is a rig that does not
  tear.** Blender maps vertex groups to bones **BY NAME**, so a single
  group called `"rig"` weights nothing at all: the armature exports, the
  glTF carries it, and the mesh never moves. Four traps, all found by the
  pose test in `tools/props/character-prototype.py`:
  1. **One vertex group per bone, named for the bone.** A group named
     anything else is invisible to the modifier.
  2. **Skin by the vertex's WORLD position** (`obj.matrix_world @ v.co`),
     not its raw coordinate. A primitive built at a location carries that
     location on the OBJECT, so `v.co` sits near the origin — and every
     vertex gets judged against the bone at the origin, which weights the
     whole body to `"root"`.
  3. **Blend the two nearest bones** (weights `d2/(d1+d2)` and
     `d1/(d1+d2)`). One bone per vertex pins a joint to one side of it, and
     the elbow tears open when the arm bends.
  4. **Measure the part the pose moves.** The bones are named `.L`/`.R` and
     the parts `_L`/`_R`; measuring one while posing the other reads a
     perfectly good rig as a dead one.

  The proof is that the **mesh moves**, and the measurement is read off the
  **evaluated** (deformed) mesh, not the rest pose:
  ```python
  dg = bpy.context.evaluated_depsgraph_get()
  ev = ob.evaluated_get(dg); me = ev.to_mesh()
  pts = [ev.matrix_world @ v.co for v in me.vertices]
  ```
  A rig that does not move the mesh must **fail** the proof, not pass it.
  And swing the bones about a **world** axis pulled into bone space
  (`bone.matrix_local.to_3x3().inverted() @ axis`), because the bone's
  local axes carry its roll — and pose the limb **across the camera**, not
  into it, or the movement foreshortens to nothing.

**Also:** `matrix_world` aside, the character treatment is decided by a
**render, not an argument** (D81). The candidates, their measured ratios and
the comparison sheet are in `concept-art/characters/`.

**CI needs its own Blender.** The MacBook's copy and m5's copy are for
*authoring*; the CI copy is for *reproducibility*. Use a **pinned tarball**
from blender.org (the Ubuntu apt package is old), invoked as
`blender --background --factory-startup --python`, and diff the exported
glTF.

---

## 5. TASK — UI MOCKS

Kyle has **Claude Sonnet** and **Figma** for Figma-style UI mocks. That is
the right division: the model makes the mock, the **spec** makes the screen.

- The contract is `docs/UI-DESIGN.md` — read it before commissioning a mock.
- The seven screens it names are the screens to mock.
- The **palette** for a mock comes from `materials.rs`, not from the mock's
  own colours: `canyon_red #b5502b`, `cap_rock #e6c08a`, `desert_sand
  #d9b48a`, `road_dust #dcc09a`, `zenith #6fa8a7`, `horizon #fac26b`,
  `shade #4a3357`, `paper #e8dcc8`, `ink #2a1d17`, `rust #b5502b`.
- **Type** is already decided (D82): **Rye** is the sign painter's face (the
  title screen and painted signage), **IM Fell English** is the letterpress
  (postings, deeds, newspapers, wanted posters), and **the HUD stays
  monospace** — a readout is not a document. A mock that picks a different
  typeface is a mock that has not read the spec.
- A mock is a **reference**. Its layout is the deliverable; its pixels are
  not.

---

## 6. TASK — THE SCORE (an overnight job, never in the foreground)

**The MiniMax Music API is gone**: HTTP 410, *"This Music API is no longer
available to new users"* (retired 2026-08-20). No key fixes that. The
open-source route is `facebook/musicgen-small` (Meta's **audiocraft**).

```bash
/home/kyle/.hermes/scripts/westworld-score.sh
```

The script is the whole recipe, **including the eight traps that a naive
install hits**, each commented where it bites:

1. The PyPI package `musicgen` is a **different project** — Facebook's lives
   in **`audiocraft`**.
2. `audiocraft` pins `torch==2.1.0` / `torchaudio<2.1.2`, which **predate
   Python 3.13 wheels**. The pin is a *resolver* complaint; the code paths
   still work on modern torch.
3. **`pip` aborts the WHOLE transaction** when one package in the line fails
   to build — `spacy` pulls the deprecated `sklearn` stub, which no longer
   builds. **Install each package in its own `pip install`.**
4. `spacy` is imported at module level but **never used** on the inference
   path. Stub it — and **delete the real one first**: spacy ships a `cli/`
   *package*, and a package shadows a same-named module in the same
   directory.
5. **`xformers` publishes no CPU wheel**, but audiocraft imports it at
   module level and **never uses it** (the default backend is `'torch'`).
   Shim it; give the shim the three things audiocraft calls:
   `memory_efficient_attention`, `rearrange`, `unbind`.
6. `torchvision` is a declared dep, **not imported** on the inference path,
   and PyPI's does not match a CPU torch. Uninstall it.
7. The public entry is **`MusicGen.get_pretrained(...)`** — the constructor
   takes the internal `(name, compression_model, lm)` — and the duration knob
   is **`set_generation_params(duration=...)`**, not `set_duration`.
8. **Never glob for site-packages.** Ask Python:
   `python3 -c 'import sysconfig; print(sysconfig.get_paths()["purelib"])'`.

**Cost:** ~35 minutes for a 30-second clip on 16 CPU threads, **no GPU**.
Run it when the box is otherwise idle. It must never compete with the build
loop — a 940%-CPU job on the agent's box makes every iteration slower.

---

## 7. THE DECISION-NUMBER RULE

This repo has **two agents writing one decision log** (the build agent and
this session). Numbers collide.

**A decision's number belongs to the MERGED log. The branch that renumbers
is the branch that is still open.**

- Before claiming a number, check `origin/main`'s § 12 log **and** the build
  agent's in-flight branch (`git show origin/feat/<branch>:docs/SPEC.md`).
  Their unmerged work will claim the next number.
- If the build agent merges their D79 while your branch is open, **yours**
  moves — not theirs. Renumbering a merged decision rewrites history.
- Leave a **gap** for the concurrent agent and say so in the handoff.
- `gh pr edit --base` is **broken** by the Projects-classic GraphQL
  deprecation. Retarget over REST:
  `gh api -X PATCH repos/klampatech/westworld/pulls/<N> -f base=main`.

---

## 8. WHAT NOT TO DO

- **Do not ship a generated image as the atlas.** (Guardrail 1.)
- **Do not use Blender MCP.** (§ 4.)
- **Do not add features.** Kyle's directive is the *graphics*. A feature is
  not the work.
- **Do not take a D-number another agent has taken.** (§ 7.)
- **Do not claim a decision is settled by an argument.** Settle it by a
  render or a measurement, or say it is unsettled.
- **Do not re-derive what § 1 lists.** It is installed and verified.
