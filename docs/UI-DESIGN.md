# UI Design — the contract between a mock and the game

**Decision D78 (2026-12-07).** Kyle offered to have Claude Sonnet produce
Figma-style UI mocks for the screens this game needs. This document is the
contract that makes a mock worth making, and it is short.

---

## 1. The rule

> **A mock is a reference. The deliverable is the implementation, and the
> implementation is specified in numbers.**

Exactly like the concept renders in `concept-art/`: they are evidence, not
deliverables, and no pixel of them ships. A mock tells us the layout, the
hierarchy, the wording and the feel. The shipped screen is built from a
**UI spec** — a list of boxes with coordinates, colours, type sizes and
spacing.

Why the distinction is not pedantry:

- A PNG **cannot be tested**. The game's whole proof harness measures
  behaviour; a mock has no behaviour.
- A PNG **cannot be diffed**. When the bench changes, a mock changes
  silently and no CI notices.
- A PNG **cannot be resized**. The panel must work at 1280×720 and at 2560×1440
  and on a phone-shaped window, and the game's chrome has to scale with the
  canvas.
- The game's art direction is **measurable** (`asset-gen check`, the palette,
  the saturation cap, the structure floor). A mock's colours are a suggestion;
  the shipped chrome is measured.

So: **the mock's layout is the deliverable; its pixels are not.**

---

## 2. What to ask for in a mock

For each screen, the request should produce:

1. **The layout at the real size.** The panel is a fixed pixel size in CSS
   pixels (proposals below); the mock should be drawn at that size, or an
   exact multiple, so the proportions are real.
2. **Every colour as a hex.** Including the chrome, the borders and the
   disabled state. The art direction's palette governs these — see
   `docs/ART-DIRECTION.md` — and a hex that fails the saturation cap fails the
   build.
3. **Every type size and family.** The game renders its HUD and its panels
   with the same type as everything else; a serif from a mock that does not
   exist in the game is a mock that cannot be built.
4. **Every spacing value** — padding, gaps between slots, the gutter.
5. **Every state:** default, hover, pressed, disabled, selected, and
   **empty** (what the screen looks like with nothing in it).
6. **The overflow case.** What happens with thirty items in a nine-slot grid?
   A grid that cannot scroll is a grid that breaks.

And one thing that is easy to forget: **the mouse.** The game takes pointer
lock. Every panel that takes the mouse must release it, and the mock should
show what the screen looks like with the crosshair gone and the world visible
behind it.

---

## 3. What comes back, and what the agent needs

A mock is evidence. What the agent needs is a **UI spec**. If the mock is
not enough to write the spec down, the screen is not designed yet.

The spec is a list of elements:

```
element      rect (x, y, w, h in CSS px)   fill/stroke hex   type   z
```

…plus the states, plus the behaviour (what a click does, what a drag does,
what the server is asked for).

If a mock arrives and the spec cannot be written from it, the gap is named
and the screen waits. That is the correct outcome, and it is much cheaper
than building the wrong screen and discovering the gap in a proof.

---

## 4. The screens we need, and what each one must answer

| # | Screen | The question it answers | Phase |
|---|--------|-------------------------|-------|
| 1 | The pack | what am I carrying | 1b |
| 2 | The bench | how do I make this | 1b |
| 3 | The board | what is happening | 1c |
| 4 | A posting | what is this asking of me | 1c |
| 5 | The store | what can I buy, and for how much | 2 |
| 6 | The professions | what can I become | 2 |
| 7 | The journal | what have I done | 2 |

### 4.1 The pack

The pack exists — the server owns it, the hotbar *is* the pack (D60). What
does not exist is a **screen**. It needs a grid of slots, a count on each
stack, the item's name and a picture, and a way to move a stack to a slot
that wants it.

### 4.2 The bench — the one that matters

This is the screen Kyle described, and it has three parts:

1. **The grid** — 3×3 cells, each holding a stack, each cell visibly empty
   when it is. The result slot beside it, and the hammer.
2. **The camera** — the pan. The camera moves to frame the bench; the world
   stays behind it, and the player can see it. The camera **never takes the
   player out of their body** (D70) — it is the player's own eyes moving to
   the bench, not a cutscene.
3. **The swing** — the hammer, the impact, the animation, the result
   appearing. **Presentation only.** The server decided the craft before the
   hammer moved; a client that disconnects mid-swing keeps nothing it did not
   earn and loses nothing it did.

The grid's cells must be legible at a glance and must show *why* a craft
failed. The refusal message is the server's, and it names the shape it
wanted — a recipe that is nearly right is the most satisfying thing in a
crafting game, and it only works if the game says so.

### 4.3 The board and a posting

The board is the game's most important screen and the least glamorous. It
shows **postings the server owns**: a title, a line or two of body, a reward,
and a place. The mock's job is to make a list of postings look like
*something a person nailed to a board in 1878* rather than like a quest
log — and that means paper, ink, a heading, and a nailed-up irregularity.

A posting, read in full, answers: **what is being asked, who wants it, where,
by when, and what is the pay.**

---

## 5. The chrome, and the rules it obeys

- **No saturated green on untended ground** — the rulebook's rule 1, and it
  applies to UI chrome too. A green button in a western reads as a video
  game.
- **Muted, not candy** — rule 3. The cap is `SATURATION_CAP = 0.80` against
  the approved canyon red `#b5502b`, which measures 0.76 on its own.
- **Hand-painted, never pixel art** — rule 2. The same structure floor
  (`STRUCTURE_FLOOR = 0.20`) that governs the atlas governs the chrome's
  borders and panels.
- **One honest sun** — rule 4. UI chrome is lit by the same world: the
  panel catches the hour's light, and the palette's violet shadow belongs on
  a panel edge in the afternoon.

The UI's colours come from `tools/asset-gen`'s palette, the same palette the
atlas is painted from. A hex invented in a mock is a hex that has to be
adopted *into the palette* and then checked — which is the right process, and
it is also why the mock asks for hexes rather than "something dark brown".

---

## 6. Proposed sizes (a proposal, not a decision)

These are starting values for the agent to build against and for the mock to
be drawn at. They are proposals because the design is not settled; the
*contract* above is settled.

| Element | Proposal |
|---|---|
| The panel | 480 × 320 CSS px, scaled by `min(1, viewport_height / 720)` |
| A slot | 40 × 40 px, 2 px gutter |
| The bench grid | 3 × 3 slots of 40 px = 128 px, plus a 24 px gap to the result slot |
| A posting card | 440 × 56 px, 8 px vertical gap |
| Body type | 14 px, line height 20 px |
| Heading type | 18 px |
| The board's paper | a slightly rotated card, ≤ 1.5°, shadow to the violet |

---

## 7. The one thing to remember

The bench is the game's signature verb and the board is its spine. Both are
in the expansion because Kyle asked for them, and both are cheap *because*
the UI foundation is built first and reused by every screen after it.

One UI layer, seven screens, and the mock is how we get the look right
before the code exists — not after.
