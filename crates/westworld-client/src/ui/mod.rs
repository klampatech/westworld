//! The UI foundation (Phase 1b, unit 1): the panel system every western
//! screen plugs into.
//!
//! This module is **native on purpose**: the spec numbers and the panel state
//! machine are tested by `cargo test --workspace`, not only by the browser.
//! The wasm glue (the `#[wasm_bindgen]` surface the page calls) lives in
//! `app.rs`; this file holds the numbers and the rules, and nothing that
//! touches the DOM.
//!
//! Two contracts shape it:
//!
//! * `docs/UI-DESIGN.md` — a panel is specified in **numbers** (boxes with
//!   coordinates, type sizes, spacing), never as a PNG. § 6's proposed sizes
//!   are the starting values built against here; the design is not settled,
//!   and the numbers this module carries are proposals until Kyle confirms
//!   them (the decision is his, per `docs/WESTERN-LAYER.md` § 7.3).
//! * `docs/WESTERN-LAYER.md` § 2.1 — the acceptance is mechanical: a pack
//!   screen, a slot grid, a text panel, and a modal that **pauses input
//!   without pausing the world**.
//!
//! The modal rule is the load-bearing one. When a panel is open the body takes
//! **no new input** — no look, no walk, no swing — but the world keeps
//! running: the server's clock advances, the chunks stream, the frame loop
//! keeps drawing. `UiState::modal` is the single gate the frame loop reads.

use serde::{Deserialize, Serialize};

/// The panel geometry and type scale, in CSS pixels (UI-DESIGN.md § 6).
///
/// These are the **proposed** sizes the UI was built against — starting
/// values, not a settled design. The page draws every box from these numbers
/// (served by `ui_spec`), so changing a value here changes the screen; there
/// is no second copy of any number in the CSS.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct UiSpec {
    /// The panel's width, unscaled.
    pub panel_w: u32,
    /// The panel's height, unscaled.
    pub panel_h: u32,
    /// The viewport height the scale is measured against: at or above this,
    /// the panel draws at 1:1; below it, it shrinks.
    pub ref_h: f32,
    /// One slot's edge, unscaled.
    pub slot: u32,
    /// The gap between slots, unscaled.
    pub gutter: u32,
    /// The panel's inner padding, unscaled.
    pub pad: u32,
    /// Body type size.
    pub body_px: u32,
    /// Body line height.
    pub body_lh: u32,
    /// Heading type size.
    pub heading_px: u32,
    /// The bench's camera pan, in milliseconds (Phase 1b, unit 3): when the
    /// bench opens, the panel's contents settle onto the grid like the
    /// player's own eyes moving to a bench — never a cutscene, the body
    /// never moves, the world keeps running behind (D70). **A proposal:
    /// the bench camera framing is decision #2 (WESTERN-LAYER § 7.3), and
    /// it is Kyle's.**
    pub bench_pan_ms: u32,
    /// The pan's travel, in unscaled pixels: one slot plus one gutter — the
    /// camera pans over the table by one cell's width. **A proposal:
    /// decision #2's, like the rest of the framing.**
    pub bench_pan_dx: u32,
    /// The hammer smash's timeline, in milliseconds: wind-up, fall, impact,
    /// recover (Phase 1b, unit 3). The server granted the craft before the
    /// hammer moved; this is the performance of an answer that already is.
    /// **A proposal: the swing's timing curve is decision #2's.**
    pub bench_swing_ms: u32,
    /// The impact's moment within the timeline, in percent of
    /// `bench_swing_ms`: when the hammer lands, the grid shakes, the shape
    /// flies apart, and the grid clears. **A proposal: decision #2's.**
    pub bench_impact_pct: u32,
    /// The grid's shake amplitude at impact, in unscaled pixels. **A
    /// proposal: decision #2's.**
    pub bench_shake_px: u32,
    /// One posting card's width, unscaled (Phase 1c's board). UI-DESIGN
    /// § 6 proposes 440 × 56; the card that answers "what is being asked,
    /// who wants it, where, by when, and what is the pay" (UI-DESIGN § 4.3)
    /// needs three lines at the body's line height, so the height here is
    /// the measured need — **a proposal: the posting's shape is decision
    /// #4 (WESTERN-LAYER § 7.3), and it is Kyle's.**
    pub card_w: u32,
    /// One posting card's height, unscaled. See `card_w`.
    pub card_h: u32,
    /// The gap between cards, unscaled (UI-DESIGN § 6: 8 px).
    pub card_gap: u32,
}

impl Default for UiSpec {
    fn default() -> Self {
        Self {
            panel_w: 480,
            panel_h: 320,
            ref_h: 720.0,
            slot: 40,
            gutter: 2,
            pad: 16,
            body_px: 14,
            body_lh: 20,
            heading_px: 18,
            bench_pan_ms: 320,
            bench_pan_dx: 42,
            bench_swing_ms: 640,
            bench_impact_pct: 58,
            bench_shake_px: 3,
            card_w: 440,
            card_h: 76,
            card_gap: 8,
        }
    }
}

impl UiSpec {
    /// The panel scale for a viewport of `viewport_h` pixels: never above 1,
    /// and never below the floor the reference height implies (UI-DESIGN
    /// § 6: `min(1, viewport_height / 720)`).
    pub fn scale(&self, viewport_h: f32) -> f32 {
        if viewport_h <= 0.0 {
            return 1.0;
        }
        (viewport_h / self.ref_h).clamp(0.1, 1.0)
    }

    /// How many slots fit across the panel's inner width. The grid is this
    /// wide and **scrolls** when it overflows vertically: a grid that cannot
    /// scroll is a grid that breaks (UI-DESIGN § 2, the overflow case).
    pub fn cols(&self) -> u32 {
        let inner = self.panel_w.saturating_sub(2 * self.pad);
        // `n` slots need `n*slot + (n-1)*gutter <= inner`, so the count is
        // `(inner + gutter) / (slot + gutter)`.
        (inner + self.gutter) / (self.slot + self.gutter)
    }

    /// The panel's drawn rect `(x, y, w, h)` in viewport pixels, centred and
    /// scaled. Pure maths so the proof can check the geometry it measured
    /// against the geometry the page was told.
    pub fn panel_rect(&self, viewport_w: f32, viewport_h: f32) -> (f32, f32, f32, f32) {
        let s = self.scale(viewport_h);
        let w = self.panel_w as f32 * s;
        let h = self.panel_h as f32 * s;
        ((viewport_w - w) / 2.0, (viewport_h - h) / 2.0, w, h)
    }
}

/// Which panel the modal holds. `None` means the world has the mouse and the
/// body has its keys; anything else is a modal: input pauses, the world does
/// not.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Panel {
    #[default]
    None,
    /// The pack: what am I carrying.
    Pack,
    /// The bench (Phase 1b, unit 2): the shaped grid the server answers.
    /// The page lays the shape out; the server decides whether it crafts.
    Bench,
    /// The town board (Phase 1c, unit 1): the postings the server owns,
    /// read at the board. The page lists them; the server decides whether
    /// one may be taken (D30/D32).
    Board,
    /// The store (Phase 2, F1): the price list the server owns, read at the
    /// general store's door. The page lists the rows; the server decides
    /// what a thing costs and whether the trade goes through (D30/D32).
    Shop,
    /// Server-owned text: a posting, a price, a deed, a refusal read in full.
    Text,
}

impl Panel {
    pub fn as_str(&self) -> &'static str {
        match self {
            Panel::None => "none",
            Panel::Pack => "pack",
            Panel::Bench => "bench",
            Panel::Board => "board",
            Panel::Shop => "shop",
            Panel::Text => "text",
        }
    }

    /// Parse the page's vocabulary. An unknown name is `None` — the page can
    /// only close what it opened, never open a screen this build does not
    /// have.
    pub fn parse(name: &str) -> Panel {
        match name {
            "pack" => Panel::Pack,
            "bench" => Panel::Bench,
            "board" => Panel::Board,
            "shop" => Panel::Shop,
            "text" => Panel::Text,
            _ => Panel::None,
        }
    }
}

/// The modal's state: which panel is open, and the text it carries when the
/// panel is `Text`. The page mirrors this through `hud()`; the frame loop
/// reads `modal()` to gate input.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct UiState {
    pub panel: Panel,
    pub text_title: String,
    pub text_body: String,
}

impl UiState {
    pub fn new() -> Self {
        Self::default()
    }

    /// Is a modal open? While this is true the body takes no new input and
    /// the world keeps running.
    pub fn modal(&self) -> bool {
        self.panel != Panel::None
    }

    pub fn open(&mut self, panel: Panel) {
        self.panel = panel;
        if panel != Panel::Text {
            self.text_title.clear();
            self.text_body.clear();
        }
    }

    /// Open the text panel with server-owned strings. The client writes no
    /// prose of its own here: whatever the server said, read in full.
    pub fn open_text(&mut self, title: &str, body: &str) {
        self.panel = Panel::Text;
        self.text_title = title.to_string();
        self.text_body = body.to_string();
    }

    pub fn close(&mut self) {
        self.panel = Panel::None;
        self.text_title.clear();
        self.text_body.clear();
    }

    /// Toggle the pack screen — the `I` key's contract.
    pub fn toggle_pack(&mut self) {
        if self.panel == Panel::Pack {
            self.close();
        } else {
            self.open(Panel::Pack);
        }
    }

    /// Toggle the bench screen — the `B` key's contract (Phase 1b, unit 2):
    /// the same modal rule as the pack — the panel takes the mouse, the
    /// world keeps running — and the grid inside it is a proposal the server
    /// answers, never a fact the client keeps (D30).
    pub fn toggle_bench(&mut self) {
        if self.panel == Panel::Bench {
            self.close();
        } else {
            self.open(Panel::Bench);
        }
    }

    /// Toggle the board screen — the `N` key's contract (Phase 1c, unit 1):
    /// the same modal rule as the pack and the bench — the panel takes the
    /// mouse, the world keeps running — and the postings inside it are the
    /// server's records, never the client's guess (D30). The page opens the
    /// board by asking the server (`open_board`), so a player far from the
    /// board is refused before the panel ever opens; this toggle is the
    /// state machine's own contract, tested natively.
    pub fn toggle_board(&mut self) {
        if self.panel == Panel::Board {
            self.close();
        } else {
            self.open(Panel::Board);
        }
    }

    /// The state as the page draws it.
    pub fn json(&self) -> String {
        serde_json::json!({
            "panel": self.panel.as_str(),
            "modal": self.modal(),
            "text_title": self.text_title,
            "text_body": self.text_body,
        })
        .to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_spec_carries_the_proposed_numbers() {
        // UI-DESIGN.md § 6's proposals, verbatim. If this test moves, the
        // design moved — say so in the spec, do not just edit the numbers.
        let s = UiSpec::default();
        assert_eq!(s.panel_w, 480);
        assert_eq!(s.panel_h, 320);
        assert_eq!(s.ref_h, 720.0);
        assert_eq!(s.slot, 40);
        assert_eq!(s.gutter, 2);
        assert_eq!(s.body_px, 14);
        assert_eq!(s.body_lh, 20);
        assert_eq!(s.heading_px, 18);
    }

    #[test]
    fn the_bench_presentation_carries_its_proposed_numbers() {
        // Phase 1b, unit 3: the camera pan, the swing's timeline and the
        // impact's moment are proposals until Kyle settles them (decision
        // #2, WESTERN-LAYER § 7.3 — the bench camera framing and the
        // hammer swing's timing are his). If this test moves, the design
        // moved — say so in the spec, do not just edit the numbers.
        let s = UiSpec::default();
        assert_eq!(s.bench_pan_ms, 320);
        assert_eq!(s.bench_pan_dx, 42);
        assert_eq!(s.bench_swing_ms, 640);
        assert_eq!(s.bench_impact_pct, 58);
        assert_eq!(s.bench_shake_px, 3);
        // The pan travels one cell's width: a slot plus a gutter — the
        // camera pans over the table by one cell, not across the panel.
        assert_eq!(s.bench_pan_dx, s.slot + s.gutter);
        // The impact lands inside the timeline, and the shake is small
        // enough to rattle the grid, not move it.
        assert!(s.bench_impact_pct > 0 && s.bench_impact_pct < 100);
        assert!(s.bench_shake_px <= s.gutter * 2);
    }

    #[test]
    fn the_scale_is_one_at_and_above_the_reference() {
        let s = UiSpec::default();
        assert!((s.scale(720.0) - 1.0).abs() < 1e-6);
        assert!((s.scale(1440.0) - 1.0).abs() < 1e-6);
        assert!((s.scale(360.0) - 0.5).abs() < 1e-6);
        // A degenerate viewport never scales to zero or below the floor.
        assert!(s.scale(0.0) >= 0.1);
        assert!(s.scale(-5.0) >= 0.1);
    }

    #[test]
    fn the_pack_grid_fits_the_panel_and_is_wide_enough() {
        let s = UiSpec::default();
        let cols = s.cols();
        assert!(cols >= 3, "the pack grid must hold a bench's worth across");
        // cols slots plus cols-1 gutters fit the inner width.
        let inner = s.panel_w - 2 * s.pad;
        assert!(cols * s.slot + (cols - 1) * s.gutter <= inner);
        // ...and one more column would not.
        assert!(
            (cols + 1) * s.slot + cols * s.gutter > inner,
            "the column count is not maximal"
        );
    }

    #[test]
    fn the_panel_rect_is_centred_and_scaled() {
        let s = UiSpec::default();
        let (x, y, w, h) = s.panel_rect(1280.0, 720.0);
        assert!((x - 400.0).abs() < 1e-3 && (y - 200.0).abs() < 1e-3);
        assert!((w - 480.0).abs() < 1e-3 && (h - 320.0).abs() < 1e-3);
        // Half height: the panel shrinks to half size, still centred.
        let (x, y, w, h) = s.panel_rect(1280.0, 360.0);
        assert!((w - 240.0).abs() < 1e-3 && (h - 160.0).abs() < 1e-3);
        assert!((x - 520.0).abs() < 1e-3 && (y - 100.0).abs() < 1e-3);
    }

    #[test]
    fn a_modal_is_open_exactly_when_a_panel_is() {
        let mut ui = UiState::new();
        assert!(!ui.modal());
        ui.open(Panel::Pack);
        assert!(ui.modal());
        ui.open_text("the server refused", "the pack does not hold it");
        assert!(ui.modal());
        assert_eq!(ui.panel, Panel::Text);
        ui.close();
        assert!(!ui.modal());
        assert_eq!(ui.panel, Panel::None);
    }

    #[test]
    fn toggle_pack_opens_and_closes_only_the_pack() {
        let mut ui = UiState::new();
        ui.toggle_pack();
        assert_eq!(ui.panel, Panel::Pack);
        ui.toggle_pack();
        assert_eq!(ui.panel, Panel::None);
        // Toggling the pack from another panel takes it over, and closing it
        // from another panel leaves that panel alone.
        ui.open(Panel::Text);
        ui.toggle_pack();
        assert_eq!(ui.panel, Panel::Pack);
    }

    #[test]
    fn the_text_panel_carries_what_it_was_given() {
        let mut ui = UiState::new();
        ui.open_text("a posting", "the herd is wanted at the saloon");
        assert_eq!(ui.text_title, "a posting");
        assert_eq!(ui.text_body, "the herd is wanted at the saloon");
        ui.close();
        assert!(ui.text_title.is_empty());
        assert!(ui.text_body.is_empty());
    }

    #[test]
    fn an_unknown_panel_name_closes_rather_than_opens() {
        assert_eq!(Panel::parse("pack"), Panel::Pack);
        assert_eq!(Panel::parse("bench"), Panel::Bench);
        assert_eq!(Panel::parse("board"), Panel::Board);
        assert_eq!(Panel::parse("shop"), Panel::Shop);
        assert_eq!(Panel::parse("text"), Panel::Text);
        assert_eq!(Panel::parse("nonsense"), Panel::None);
        assert_eq!(Panel::parse(""), Panel::None);
    }

    #[test]
    fn toggle_bench_opens_and_closes_only_the_bench() {
        let mut ui = UiState::new();
        ui.toggle_bench();
        assert_eq!(ui.panel, Panel::Bench);
        assert!(ui.modal());
        ui.toggle_bench();
        assert_eq!(ui.panel, Panel::None);
        // Toggling the bench from the pack takes it over, and closing it
        // from the pack leaves the pack alone.
        ui.open(Panel::Pack);
        ui.toggle_bench();
        assert_eq!(ui.panel, Panel::Bench);
        ui.toggle_pack();
        assert_eq!(ui.panel, Panel::Pack);
        ui.close();
        ui.toggle_bench();
        ui.toggle_pack();
        assert_eq!(ui.panel, Panel::Pack, "closing the bench left the pack");
    }

    #[test]
    fn the_board_card_carries_its_proposed_numbers() {
        // UI-DESIGN § 6 proposes a 440 × 56 card with an 8 px gap; the card
        // that answers "what is being asked, who wants it, where, by when,
        // and what is the pay" needs three lines at the body's line height,
        // so the height is the measured need. **A proposal: the posting's
        // shape is decision #4 (WESTERN-LAYER § 7.3) — if this test moves,
        // the design moved; say so in the spec, do not just edit the
        // numbers.**
        let s = UiSpec::default();
        assert_eq!(s.card_w, 440);
        assert_eq!(s.card_h, 76);
        assert_eq!(s.card_gap, 8);
        // The card fits the panel's inner width, and three lines of the
        // body's line height fit the card: title, body and meta each get a
        // line, and the padding does not eat them.
        let inner = s.panel_w - 2 * s.pad;
        assert!(s.card_w <= inner, "the card is wider than the panel");
        assert!(
            3 * s.body_lh <= s.card_h,
            "the card cannot carry three lines"
        );
        // The list scrolls when it overflows — a list that cannot scroll is
        // a list that breaks (UI-DESIGN § 2): the panel holds at least two
        // cards' worth, so a board with more scrolls.
        assert!(2 * (s.card_h + s.card_gap) <= s.panel_h);
    }

    #[test]
    fn toggle_board_opens_and_closes_only_the_board() {
        let mut ui = UiState::new();
        ui.toggle_board();
        assert_eq!(ui.panel, Panel::Board);
        assert!(ui.modal());
        ui.toggle_board();
        assert_eq!(ui.panel, Panel::None);
        // Toggling the board from the bench takes it over, and closing it
        // from the bench leaves the bench alone.
        ui.open(Panel::Bench);
        ui.toggle_board();
        assert_eq!(ui.panel, Panel::Board);
        ui.toggle_bench();
        assert_eq!(ui.panel, Panel::Bench);
        ui.close();
    }

    #[test]
    fn the_state_serialises_for_the_page() {
        let mut ui = UiState::new();
        ui.open(Panel::Pack);
        let v: serde_json::Value = serde_json::from_str(&ui.json()).expect("parses");
        assert_eq!(v["panel"], "pack");
        assert_eq!(v["modal"], true);
        let back: UiState = serde_json::from_str(&ui.json()).expect("round-trips");
        assert_eq!(back.panel, Panel::Pack);
    }
}
