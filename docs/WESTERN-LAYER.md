# The Western Layer — every system, where it came from, and what it needs

**Decision D70–D78 (2026-12-07).** This is the expansion Kyle approved on
2026-12-07: the scripted events, generated camps, guns and duels, trading and
economy, professions, and the bench-style crafting he described, together
with the systems that were missing and the parts worth taking from *Red Dead
Redemption* 1 and 2.

`docs/SPEC.md` § 12 holds the decisions. This document holds the **map** —
what each system is, where it came from, which layer it belongs to, which
phase lands it, what it depends on, and what it needs from the three
bottlenecks: **code** (what an agent can compress), **art** (what the
asset pipeline must produce), and **design** (what a human must decide
before any of it is built).

---

## 1. The master index

| # | System | Source | Layer | Phase | Needs | Depends on |
|---|--------|--------|-------|-------|-------|-----------|
| 1 | Inventory & panels (the UI foundation) | — | 1 | 1b | code, design | — |
| 2 | Shaped crafting grid (3×3) | Minecraft (design) | 1 | 1b | code, design | 1 |
| 3 | The hammer & the bench animation | Minecraft (film) | 1 | 1b | code, art, design | 1, 2 |
| 4 | The board — server-owned postings | RDR1 boards | 2 | 1c | code, art, design | 1 |
| 5 | The wire — the telegraph carries state | RDR2 telegraph | 2 | 1c | code, design | 4 |
| 6 | Guns — revolvers, lever actions | RDR1, RDR2 | 2 | 2 | code, art, design | 4 |
| 7 | The duel (high noon) | RDR2 showdown | 2 | 2 | code, art, design | 6, law |
| 8 | Dead Eye (slow time) | RDR2 | 2 | 2 | code | 6 |
| 9 | Professions | RDR2 professions | 2 | 2 | code, design, art | 4 |
| 10 | Trade posts, prices, barter | RDR1 stores | 2 | 2 | code, design | 1 |
| 11 | Money, debt, the bank | RDR2 | 2 | 2 | code, design | 10 |
| 12 | General store with rotating stock | RDR2 stores | 2 | 2 | code, design | 10, 11 |
| 13 | Law, witnesses, bounties | RDR1, RDR2 | 2 | 2 | code, design | 4 |
| 14 | Reputation (per town, and a role axis) | RDR2 honor/eye | 2 | 2 | code, design | 13 |
| 15 | Ranching — cattle, brands, herd value | RDR1 ranch | 2 | 2 | code, design | 10 |
| 16 | Cattle drives & roundups | RDR1 | 2 | 2 | code, design | 15 |
| 17 | Claims, deeds, town tax | RDR1 homestead | 2 | 2 | code, design | 10 |
| 18 | Horses as a pillar — breed, name, sell | RDR2 horses | 2 | 2 | code, design | 10, 11 |
| 19 | The saloon — poker, drinks, a room | RDR1 saloon | 2 | 2 | code, art, design | 10, 4 |
| 20 | Strangers on the road | RDR2 encounters | 2 | 2 | code, design | 4, 15 |
| 21 | Companions | RDR2 | 2 | 2 | code, design | 20 |
| 22 | Rumours with a half-life | RDR2, WoL | 2 | 2 | code, design | 5, 20 |
| 23 | The camera & photography | RDR2 photography | 2 | 2 | code, art | — |
| 24 | The journal | RDR2 | 2 | 2 | code, design | 4 |
| 25 | Diegetic loading cards | RDR1 chapters | 2 | 2 | code, art | — |
| 26 | Cold, and one body temperature | — | 1 | 2 | code | heat (landed) |
| 27 | Fire — spreads, burns, is fought | RDR1 | 1 | 2 | code, art | 26 |
| 28 | Weather with teeth — rain, storm, travel | RDR2 | 1 | 2 | code, art | 26 |
| 29 | Predators — cougar, wolf, coyote | RDR2 | 1 | 2 | code, art | animals (landed) |
| 30 | Camps — Native nations' camps | — | 2 | 3 | code, art, design | 4, 15, 10 |
| 31 | More biomes, more town templates | — | 2 | 3 | code, art | — |
| 32 | Mining, ore claims, the shaft | RDR1 | 2 | 3 | code, design | 10 |
| 33 | WebTransport behind TLS | — | 1 | 4 | code, infra | — |
| 34 | Sessions, resync, persistence | — | 1 | 4 | code | 33 |
| 35 | The character treatment | — | 1 | 4 | art, design | — |

**Fifteen** of these are code-and-spec work an agent can compress. **Twelve**
need art that only the pipeline or a human can produce. **Nine** need a
human design decision *before* the code starts — and those nine are the
schedule risk, because an agent cannot guess them and cannot be asked.

---

## 2. The three systems that come first

### 2.1 The UI foundation (#1)

Everything Kyle named on 2026-12-07 has an interface: the bench, the board,
the professions, the store, the saloon, the journal, the deed. Today the
client draws a **hotbar** — a DOM strip of block names — and nothing else.

So the first new unit is not a feature. It is **a UI layer**: a panel
system with a pack screen, an item grid, a text panel, and a modal that can
take the mouse. Its acceptance is small and entirely mechanical:

- a pack screen that shows the server's pack, and moves items
- a slot grid that both the pack and the bench use
- a panel that can show server-owned text (a posting, a price, a deed)
- a modal that pauses input without pausing the world

Everything after it plugs in. Nothing before it can be built honestly — a
crafting grid nobody can drag from is the "grid nobody renders" the handoff
already warns about.

**Design needed before code:** panel geometry, type sizes, the palette for
UI chrome, and the grid's cell size. See `docs/UI-DESIGN.md`.

### 2.2 The bench (#2, #3)

Kyle's description: *the camera kinda pans over a "crafting table grid" and
you place the items in there with your hands and SMASH IT with a big ol
hammer to have a cool animated effect.*

That is exactly right, and it is worth being precise about why it works:
the film version of Minecraft's bench is the same 3×3 grid the game has
always had, and the difference is entirely **presentation** — the camera,
the hands, the hammer, the impact. So the work splits cleanly:

- **The grid is Layer 1** and is a change to what already exists. The recipe
  table was a multiset of inputs (`saw_planks`, `smelt_glass`,
  `press_adobe`, `frame_lamp`); a shaped grid means recipes carry a *shape*
  — a set of positions, not a count. That was a change to `westworld-core`'s
  recipe table and the server's craft handler, done server-side because the
  server owns the pack and therefore owns the answer — **landed as unit 2
  (D123)**: `RecipeDef` carries a `shape`, the counts are derived from it,
  and `POST /craft` answers a nine-cell grid.
- **The camera, the hands and the hammer are presentation.** The camera
  pans to the bench; the cursor carries a stack; the hammer swings; the
  result appears. It is the one piece of the whole expansion that is
  *purely* client-side, and it is the piece players will remember.
- **The grid's recipe shape must stay honest.** A shaped grid the server
  cannot validate is worse than the multiset: it invites the player to
  arrange something that does not work and never explains why. The server
  answers with the recipe's shape when a craft is refused — **D123's
  refusal does exactly this**, naming the cell a misplaced item belongs
  in ("the juniper_log is at the bottom-right — saw planks wants it at
  the top-left").

**A note on the animation.** The hammer smash is a client-side effect and
must not decide anything. The server decides the craft; the client plays
the animation of a craft the server already granted. Otherwise a client that
disconnects mid-swing either loses a legitimate item or keeps one it did
not earn.

**Design needed before code:** the bench's camera framing, the swing's
timing curve, and what the hammer is made of (it should be craftable —
that is the joke).

### 2.3 The board and the wire (#4, #5)

This is the most important structural decision in the expansion, and it is
the one that makes the rest affordable.

**The board.** Every town gets a bulletin board. Postings are **server-owned
records** — a job, a bounty, a lost herd, a price, a notice, a rumour — with
an owner, a location, a deadline if it has one, and a reward. The player
walks up, reads the board, accepts a posting, and the world's state changes
because the *server* changed it.

**Why this is the spine.** A train robbery, a bounty hunt, an escort job, a
missing cow, a price alert, a rumour about a stranger — each of these is
otherwise its own bespoke mechanism, each with its own UI, its own trigger
and its own state. On the board they are all **the same thing**: a posting.
So a new western feature costs one new *posting kind* and zero new
deliveries. That is the difference between a content plan that scales and one
that does not.

**The wire.** The telegraph already runs out of town in the built world — it
is one of the things that makes the street read. Give it a job: it carries
postings and state between towns. A job posted in one town reaches another.
Prices move. The law's attention moves. A rumour travels at the speed of the
wire, which is slower than a horse and faster than a person on foot.

That gives the world **a memory and a rumour network** for very little code,
and it is entirely diegetic — no quest log, no marker on the compass.

**Design needed before code:** what a posting looks like (its title, its
body, its reward, its deadline), how the board reads at a distance, and how
the wire's traffic is visible to the player (telegraph poles clacking? a
message arriving at the office?).

**Landed (2026-12-10, D129): the board's machinery.** The bulletin board
stands on the town's west boardwalk — a physical object the generator builds
and the server publishes — and its postings are server-owned records: the
six kinds above, with an owner, a place, a deadline and a reward, seeded
once and then kept in `.world/board.json` (D35's rule, for the board's own
state). The read happens **at the board** behind a server-measured reach,
and a posting is taken by the server's answer, written down before it is
reported. The panel is the UI foundation's (`docs/UI-DESIGN.md`), and the
client writes no prose: every word on a card is the server's. **What stays
open is the design this section names:** decision #4 — what a posting says
and what it offers — is Kyle's, and the seeded six are placeholder in the
spec's own kinds.

**Landed (2026-12-10, D134): the wire's machinery.** The telegraph carries:
a message is taken by the world with the times that own its journey (the
clock's number that only moves forward), and it lands on the town's board
when the *server's* clock says its time has come — the board read is the
delivery point. Both files are written down before the landing is reported,
and the delivered flag is the wire's memory, so a restart never posts a
landing twice. The seed is a price that has moved and a rumour that is
travelling, both from the railhead — the town's name for anywhere else, and
the field a second town's traffic will carry when decision #8 brings a
second town. The journey (`WIRE_TRAVEL_HOURS = 6.0`, six in-world hours —
slower than a horse, faster than a man on foot) is a proposal Kyle can move.
**What stays open:** decision #4 — what a posting says and what it offers
(the seed is placeholder) — and decision #5 — how the wire's traffic is
*seen* (a landed card is diegetic visibility; whether the poles clack or a
message arrives at the office is #5's).

---

## 3. The western layer proper (Phase 2)

### 3.1 Guns and the duel (#6, #7, #8)

The `gunshot.wav` already exists — synthesised in Rust and proved playable.
There is simply nothing to fire it.

**Guns.** Revolvers and lever-actions, per the spec's own Layer 2 table.
Accuracy, reload time, ammo, wear. A revolver is fast to draw and inaccurate
at range; a lever-action is the opposite, and the gap between them is a
character choice rather than a stat sheet.

**The duel.** The reframe that makes it possible in voxels: **a duel is not
a scene, it is a rules overlay over the same simulation.** Two bodies, a
line, a draw window, a trigger discipline, a camera that frames both. There
is no acting — which is the only thing voxels cannot do — and there is no
scripted sequence, which is what D70 forbids.

Three rules that must hold, and they are design, not code:

1. **The player may refuse.** The camera never takes the player out of their
   body without their consent.
2. **The player may be interrupted.** A duel is not a state the world stops
   for.
3. **The duel is witnessed.** It writes into the law system, and a duel in
   town is a different crime from a duel on a road.

**Dead Eye** rides on it: a slow-time mode for duels and hunting. It is a
rendering and simulation trick — the world runs at a fraction of the rate —
and it is cheap. It is also the single most recognisable *feel* a western
can borrow.

### 3.2 Professions (#9)

Kyle named professions and the spec had none. This is the right hole to
fill, because professions are what turn survival chores into a character.

The definition that keeps it a system rather than a title:

> A profession is **(1) a skill track** the server owns, and **(2) an
> access** — something only that profession may do.

- The **marshal** may open a cell.
- The **trader** is offered the price a trader gets.
- The **cook**'s pot makes a better meal.
- The **scout** sees further.
- The **miner** may work the shaft.
- The **gunslinger** draws faster.
- The **doctor** heals instead of scarring.
- The **bounty hunter** sees the board's postings before anyone else.
- The **blacksmith** repairs, and forges.
- The **cowboy** moves a herd better.
- The **railroad hand** works the train.
- The **conjurer** sells snake oil.

The profession does the work; the access is what it buys. The roster is
content; the **track-and-access shape** is the system, and the roster grows
without touching it.

Professions also solve a scheduling problem: they give the *player* a
reason to care about the board, the store and the law, which is what makes
those systems worth building.

### 3.3 Trade, money and the economy (#10, #11, #12)

Per the spec's Layer 2 table, and now sequenced against the board:

- **Trade posts** — towns, stores, NPC traders, barter, a working currency.
- **Money and debt** — a real currency, and a bank that will lend against a
  claim. RDR's economy has always been about leverage; a player who cannot
  borrow cannot take a risk.
- **Rotating stock** — the general store's inventory changes with the season
  and the season changes with the trade route. This is the spec's "prices
  that move with supply and season", made visible. The wire carries the price
  change between towns, so a trader can actually profit from it.

### 3.4 Law, witnesses and reputation (#13, #14)

The spec already promises bounties, a wanted level, witnesses, lawmen and
reputation per town. What the board adds is the **delivery**: the bounty is
a posting; the witness is a posting's author; the law's attention is a
value the player can see.

**Reputation** should be two things, not one:

- **Per town** — how this town sees you (the spec's own promise).
- **A role axis** — lawman, outlaw, rancher, drifter: what kind of person
  the frontier thinks you are. This is what makes the *world* react
  differently, not just the numbers change.

### 3.5 Ranching, drives and horses (#15, #16, #18)

- **Ranching** — cattle, breeding, grazing, herd value, brands. The spec's
  own words.
- **Cattle drives & roundups** — strays, a drive to market, a payout. The
  most-loved western activity in the genre and **not in the spec at all**.
  It is a lovely multi-stage task: find the strays, herd them, survive the
  drive, sell at market.
- **Horses as a pillar** — buy, breed, name, condition, sell, and keep them
  between saves. A horse that is *yours* is a different object from a mount
  at a hitching rail.

### 3.6 Claims and deeds (#17)

The vision says the player *claims land*, and there was no system for it.
The gap between a house placed on the prairie and a **homestead** is the
whole settlement half of the western.

- A **stake** in the ground, owned by the server.
- A **deed**, the record — and the deed is *diegetic*, a piece of paper the
  player carries, and the thing a town reads.
- A **town tax**, levied on the claim; and a town may **refuse to sell**
  land it wants.

A claim is what makes the house mean something, and what the law has
something to argue about.

### 3.7 The social layer (#19–#25)

- **The saloon** — poker, drinks, a room to rent, a board in the back, and
  a fight that breaks out. The social centre of every western town, and it
  has **no spec line** today. Its **double doors** swing both ways on a pin
  and squeak (**D112**) — the western's instance of a Layer 1 mechanism, and
  the town's one piece that moves when you walk through it.
- **Strangers on the road** — RDR2's best content is a person with a
  problem. In voxels: a traveller whose problem is solvable with the
  systems that already exist.
- **Companions** — a partner with a schedule and an opinion. Multiplies the
  world's texture for a fraction of the cost of a town.
- **Rumours with a half-life** — NPCs pass on what they heard; the wire
  carries it further; it decays. Cheap, systemic, and it makes the world
  feel like it remembers you.
- **The camera** — a camera item and photo subjects. A few hundred lines
  and enormous character; RDR2's photography missions are among its most
  loved content.
- **The journal** — records the bounties, the deeds, the things you did.
  Cheap, and it makes the game's memory legible.
- **Diegetic loading cards** — a wanted poster, a letter, a newspaper
  headline. Text only, zero cutscene cost, and it puts the world's fiction
  in front of the player at the exact moment they are waiting.

---

## 4. Survival, completed (Phase 2, but Layer 1)

The spec has heat and dust and no cold. A desert at night is cold — that is
the entire point of a desert — and a body that cannot get cold cannot need a
fire.

- **One body-temperature scalar with two sides.** Heat and cold on one
  scale, so the same curve carries both, and shade, wind, wetness and the
  hour move it. Two separate meters drift, and a player learns to watch one
  and ignore the other.
- **Fire** — a world object that spreads, burns what you built, and can be
  fought with water and earth. RDR1 loved fire.
- **Weather with teeth** — rain fills a cistern, a storm stops travel, a
  dust storm is the one that already exists. Weather that only changes the
  picture is a backdrop.
- **Predators** — cougar, wolf, coyote. Animals are currently prey. Predators
  threaten the herd, the camp and the night, and they make the land feel
  alive and dangerous rather than stocked.

---

## 5. The world, widened (Phase 3)

- **Camps.** Native nations' camps — Comanche, Kiowa, Apache, Lakota,
  Pueblo — as **town templates with a layout grammar**, the same shape as
  the Anglo street, not free-form procedural noise. Two rules that are not
  negotiable: **name the nation specifically** (a generic "Indian camp" is
  both lazy and reductive), and **give them trade and kinship content, not
  just a fight** — they are neighbours and trading partners first. RDR2 spent
  enormous effort here and it is the part people remember; the opposite
  choice is the part people remember as a stereotype. A camp is also an
  art-direction win: tipi and adobe read *instantly* different from a
  false-front street.
- **More biomes, more town templates** — the spec's own Phase 3.
- **Mining** — ore claims and the shaft, with the layout grammar radiating
  from the headframe.

---

## 6. Multiplayer, for real (Phase 4)

Kyle confirmed on 2026-12-07 that this game will absolutely be multiplayer.
The stack locked **WebTransport** on 2026-12-01; D29 deferred it because it
needs a secure context and the dev server is plain HTTP over Tailscale, and
because the milestone that mattered then was the *authority model*, which
D29 made transport-agnostic.

That deferral is over. The transport is now a **named prerequisite**:

1. **TLS on the dev server** — a certificate and a hostname, or a loopback
   terminator. Without it, WebTransport cannot be opened in the dev
   environment at all, and this is the first task of the phase.
2. **The transport** — datagrams for entity state, a reliable stream for
   edits and chunk deltas. The wire format and the authority model do not
   change; only the pipe does.
3. **Sessions** — more than two players, a session lifecycle, chat.
4. **Resync and persistence** — chunk resync under loss, save migration, the
   cold-start path.

The order matters: TLS, then the transport, then the rest. The transport is
the thing that is expensive and the thing that unblocks the rest.

---

## 7. The three bottlenecks

The spec says it plainly: *agents compress code, not design or art*. Every
system above is design-and-art heavy, so the plan has to name who does what.

### 7.1 Art — the style-locked path

The MiniMax image model takes a first image and a reference and produces more
in the same style. That is how a **consistent** art direction is produced at
volume, and it is the answer to "the art is the bottleneck". But it is
stochastic, so it cannot be the shipped texture source without breaking the
guarantee that `tools/asset-gen` is byte-reproducible and CI-diffable.

The shape that works:

- **Concept and reference art** — `mmx image generate --subject-ref
  type=character,image=<path>` produces style-locked renders that go in
  `concept-art/`, exactly like Grover's nine renders. They are evidence, not
  deliverables. No pixel ships.
- **The hero overlay** — where a generated image *is* wanted in the game, it
  is committed as a hero overlay composited over the generated base atlas,
  and **the existing rule checks run on the composite**. The base stays
  byte-reproducible and CI-diffable; the overlay is committed and checked but
  not regenerated. Reproducibility and measurability are both preserved.
- **The rulebook does not bend.** Saturated green on untended ground, the
  structure floor, the saturation cap, the palette. A generated image is
  *measured* by the same checks a painted one is.

### 7.2 3D — headless, scripted, reproducible

Kyle asked on 2026-12-07 what it takes to have Qwen4 drive 3D. The answer is
**not MCP**, and the repo's own pipeline document already says why: an MCP
session drives a live Blender UI, is not reproducible, and an unreproducible
asset is an unreviewable one.

The path:

- `blender --background --python tools/props/build.py` — the model writes the
  script, the script is the source of truth, CI runs it and diffs the glTF.
- D21's four requirements stand unchanged: not a voxelised minifig; the
  output consumable by the voxel pipeline (a block grid, or a low-poly mesh
  remeshed to blocks); reproducible from source; glTF in, glTF out, with the
  generated atlas as the shared texture source.
- The **character treatment** stays open until a three-way prototype render
  exists (voxelised minifig, non-voxel rigged figure, stylised low-poly),
  because arguments do not settle art direction and the render does.

**What Higgsfield is, for the record:** an AI *video and image* generation
platform — directorial control over generated video, image-to-video, effects
presets. It is **not** a 3D pipeline and it cannot produce a mesh. It is
useful for concept and motion reference; it is not on the asset path.
Image-to-3D model APIs (TRELLIS, Hunyuan3D, Tripo, Meshy) are the same
story: good meshes, stochastic, not block-aligned — they feed **concept**,
and the shipped mesh comes from the script.

### 7.3 Design — the nine decisions only a human can make

These are the schedule risk, because an agent cannot guess them:

1. The player character's treatment (three-way render).
2. The bench camera framing and the hammer swing's timing.
3. The panel geometry, type scale and UI palette.
4. The posting's shape — what a board notice says and what it offers.
5. How the wire's traffic is visible to the player.
6. The profession roster and what each one's access buys.
7. The duel rules — the draw window, the line, what interrupts it.
8. The treaty and town names, and the relationship between the towns.
9. The Native nations' names, their relationship to the towns, and what
   their camps offer.

Kyle has offered to have Claude Sonnet produce Figma-style UI mocks for
this. **The contract for that is in `docs/UI-DESIGN.md`**, and it is short:
a mock is a *reference*; the implementation is specified in numbers; a mock's
pixels are never lifted into the game.

---

## 8. What is still deliberately out

The ceiling did not open — it **narrowed**. Still out, permanently, unless
Kyle reopens them:

- Redstone / circuitry, brewing / potions, the Nether, the End.
- Oceans, boats, underwater content.
- Trading-hall mechanics, wandering-trader economies.
- Villager pathfinding beyond role schedules.
- End portals, enchanting, procedural structures beyond town templates.
- **Scripted narrative sequences** — cutscenes, dialogue trees, voice
  acting, and any camera that takes the player out of their body to watch a
  scene play (this is what D70 narrowed).
- Console / mobile at launch, a modding API in v1.

And the discipline that keeps the ceiling honest:

> **If a system is not in a phase, it is not in the game.**

The expansion above is large. It is large *because* it is sequenced. Veloren
is the number that matters — eight years, 345 contributors, still pre-release
— and the difference between Veloren and this project is not ambition. It is
that Veloren's list is not in phases, and ours is.
