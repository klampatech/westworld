# AGENTS.md — Contract for AI agents working in this repo

You are an agent (Codex, Claude Code, or a Hermes subagent) working in
`westworld`. This file is auto-loaded as system-prompt-level context. Read it
before you touch anything, and follow it exactly.

---

## What this repo is

A **clean-room rebuild** of the western survival crafting game. The plan was
ported from the sibling repo `klampatech/western` on 2026-12-03. **No code was
carried across** — only the spec, the art direction and the asset pipeline.

**Do not copy code out of `~/Development/western`.** Do not read it as a source
of implementation. It is a *reference for the target state* only, and even that
is described in `docs/SPEC.md` § 7 — you do not need the other repo to do this
work. If you find yourself wanting to look at it, you are trying to skip the
work, not plan it.

**Nothing here is built yet.** The Phase 0 checklist in `docs/SPEC.md` § 8 is
unticked, and that is the truth. The sibling repo's numbers in § 7 are the bar
to hit, not results you inherited.

## The four-step loop

1. **READ** `docs/SPEC.md` — the canonical specification, source of truth for
   everything: vision, scope, stack, architecture, phases, decisions, open
   questions.
2. **READ** `HANDOFF.md` — the current state and **the ONE next task**. Do
   that task. Not the second one. Not the third.
3. **DO** the work.
4. **UPDATE** `docs/SPEC.md` **and** `HANDOFF.md` **before you commit.**

## Hard rules

- **Never push to `main`.** Branch → PR → **CI green → merge**. Use a
  **merge commit** (`--merge`), never a squash — a squash rewrites the
  commits and the next stacked PR's diff swallows the previous PR's work.
- **You merge your own PRs in this repo.** Kyle's standing permission
  (2026-12-09): **if the PR's CI is green, merge it. No approval review is
  required here, and no human tap is needed.** Never park a green PR as
  "awaiting Kyle's merge" — merge it, then say what you merged. (Every
  other repo still needs Kyle's hand on the merge.)
- **A conflicted PR is yours to fix — resolve it and land it.**
  Kyle's authorization (2026-12-11): if your PR conflicts with `main`, you
  are empowered to resolve the conflict and land the PR yourself. **Never
  park a conflicted PR for a human** — that is exactly how the merge queue
  backs up. `main` moves under you while you work (another agent may be
  working in this repo at the same time, in a separate worktree), and every
  branch touches `HANDOFF.md` and `docs/SPEC.md`, so a conflict here is
  **normal**, not a wall.
  - Bring `main` in by **merging**, not rebasing: `git merge origin/main`.
    A rebase rewrites the commit history; a merge keeps it, and the repo's
    own history is full of "merge: origin/main into feat/…" commits.
  - **Resolve to BOTH sides.** These conflicts are almost always additive:
    your branch added a thing, `main` added a *different* thing to the same
    file. Keep both — never take a side wholesale, and never drop the other
    branch's constant, method, decision or handoff entry. A blunt "take
    theirs" on `HANDOFF.md` or `docs/SPEC.md` silently deletes the other
    branch's work and the merge still reads clean.
  - `docs/SPEC.md` — keep BOTH decision blocks, newest first. A D-number
    belongs to the MERGED log: if a number is duplicated, the merged log's
    number wins and yours takes the next free one.
  - `HANDOFF.md` — keep BOTH entries, newest first, and leave no stray
    `<<<<<<<`/`=======`/`>>>>>>>` markers and no duplicated paragraph.
  - A conflict in a file **another agent owns**: their side wins the
    content — keep their file as `main` has it and re-apply only your own
    change on top. Never `git checkout` a file out from under another
    session.
  - **Prove it still builds before you push** — `cargo fmt --all`,
    `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D
    warnings`. A conflict resolution that breaks the build is worse than
    the conflict it replaced.
  - Then `git push --force-with-lease` and read the **new** CI run's
    conclusion — the push cancels the old run, and a cancelled run is not a
    failure. Merge it with a merge commit once the new run is green.
- **You still never approve.** Approving is a separate act and it is not
  yours: never write an approval review in Kyle's name, and never submit
  one under your own identity to satisfy a ruleset. The permission above is
  to **merge**, not to approve.
- **Every PR must land with `docs/SPEC.md` updated.** A PR that ships code
  without updating the spec is incomplete — it left the load-bearing artifact
  stale, and the next session re-does finished work.
- **Never write an offline or single-player-only code path.** The world lives
  on the server; the client is a view plus input plus prediction. A
  single-player session *is* a server session with one connected client
  (decision D13). If you find yourself adding a path that works without the
  server, that is the rewrite this architecture exists to prevent.
- **No secrets, ever.** No tokens, no keys, no `.env` contents, no
  credentials in committed files or in the transcript. `.env*` and `*.pem` are
  gitignored.
- **No Mojang/Minecraft code, textures, sounds, models, or fonts.** Ever.
  Minecraft's *design* is the reference for Layer 1; nothing else is. This is
  a legal constraint, not a style preference — see `docs/SPEC.md` § 2.
- **No skipped smoke tiers.** If you can run it, run it. If you cannot run it,
  say so in the handoff — do not describe a thing as working when it was never
  executed.
- **No blind copy-paste from another project.** `world-factory`,
  `specialists-browser`, and `specialists-web` are *candidate* sources for
  reuse, not things to lift wholesale. Verify the API surface before you
  build on it.
- **Never build a kill list with `ps aux | grep`.** On 2026-12-07 an agent
  running `ps aux | grep "[$pat]" | awk '{print $2}'` to clean up leaked test
  servers took down the whole host: `grep "[$pat]"` is a **character class**,
  not a literal, so with a multi-character pattern it matched every one of the
  407 processes on the box and SIGTERM'd all of them — including the systemd
  user manager, which tore down every user service and left the machine dark
  for five hours. Use `pgrep -f -- "$pat" | grep -vxF -e "$$" -e "$PPID"` and
  kill only PIDs you have printed and checked, or `pkill -f` with a plain
  literal pattern. A single-character class (`grep "[w]ord"`) is safe; a
  multi-character one is not. Never `pkill -u`, never `kill -1`. A hard guard
  blocks the dangerous shapes in `~/.pi/agent/extensions/kill-guard/` — but a
  rule you read beats a rule you trip over.
- **Never claim a milestone is done without a human having run the thing.**
  "Compiles" is not "works". "Tests pass" is not "fun".
- **Assets are generated, not painted.** Textures, models and audio are
  produced by the pipeline in `tools/asset-gen` and checked against the
  art-direction rules at build time (D18, `docs/ASSET-PIPELINE.md`). Do not
  drop in a hand-made PNG and skip the checks — that is the whole point of the
  pipeline.

## The scope ceiling

Layer 1 is a generic Minecraft-like survival core. Layer 2 is the western.
The rule that decides which is which:

> If a system would feel equally at home in any generic survival game, it is
> Layer 1. If it only makes sense in a western, it is Layer 2.

Layer 1 is built once and stays deliberately unwesternized. Layer 2 is the
game.

**Before adding a feature, ask which layer it belongs to, and whether it is
on the explicit non-goal list in `docs/SPEC.md` § 2.** If it is on the
non-goal list, it is out — the list exists because the project dies of
scope, not of effort.

## Before you open a PR

- [ ] `docs/SPEC.md` updated: new decisions appended to the decisions log
      (D-numbered, one paragraph each, with what was rejected), milestone
      status flipped, acceptance criteria marked, new dependencies pinned
- [ ] `HANDOFF.md` updated: new entry on top, dated, 4–5 bullets, stating
      what was verified and how, and naming the ONE next task
- [ ] The spec's per-PR checklist satisfied
- [ ] CI green on the branch
- [ ] The diff contains only files you meant to touch

## Where things live

| Path | What |
|---|---|
| `docs/SPEC.md` | The canonical spec. Never edit the root `SPEC.md` — it is a pointer. |
| `HANDOFF.md` | Session log + live state + the one next task |
| `crates/` | `westworld-core`, `westworld-world`, `westworld-server`, `westworld-client`, `westworld-sim` |
| `assets/` | Original textures, models, audio. Nothing derived from any other game. |
| `tools/asset-gen` | The texture/model/audio generators, the terrain preview renderer, the art-direction checks |
| `docs/ART-DIRECTION.md` | The five-rule rulebook. The contract, not a mood board. |
| `docs/ASSET-PIPELINE.md` | How the assets are made and how they are checked |

## Environment

- Rust pinned by `rust-toolchain.toml` (1.95.0). The `wasm32-unknown-unknown`
  target is required for the client crate.
- One core, two targets: a native server binary and a `wasm32` client. If you
  add a second language for any part of the simulation, you have broken a
  spec decision — say so and get it changed in the spec first.
