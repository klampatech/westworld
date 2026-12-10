//! The crafting graph: what a body's pack can *make*, and the shape it must
//! be made in (Phase 1b, unit 2).
//!
//! This was the multiset graph Phase 1 named ("crafting graph and
//! inventory"): a small, server-owned table of recipes, each one a multiset
//! of inputs in, a multiset of outputs out. Phase 1b unit 2 changed it,
//! because the bench is the game's signature verb (SPEC § 8): the player
//! lays items in cells and swings, and the server answers. A recipe now
//! carries a **shape** — a set of positions on the bench's 3×3 grid — not a
//! multiset of counts. The counts are derived from the shape for the pack
//! check and the display; the shape is the definition, and the two can no
//! more drift than a function can drift from its body.
//!
//! The server still owns the answer (D30): the pack is a server fact, the
//! graph is the server's table, and a craft is refused — not half-run — when
//! the shape is wrong or the pack is short. The refusal names the shape the
//! recipe wanted, because a nearly-right recipe is the most satisfying thing
//! in a crafting game and it only works if the game says so (UI-DESIGN §
//! 4.2). The client asks `POST /craft` with the grid it laid out and is
//! told; it decides nothing.
//!
//! The grid is 3×3, row-major, top-left origin: row 0 is the top, col 0 is
//! the left (UI-DESIGN § 6). Matching is **exact**: every cell of the
//! recipe's shape must hold the item the shape names, and no cell outside
//! the shape may hold anything. A grid that matches nothing is not a partial
//! craft — it is a refusal, and `refusal` says why in the server's own
//! words.
//!
//! Every recipe is Layer 1 — generic survival content with no western in it.
//! What a recipe *means* (sawing a log, smelting sand) is the block table's
//! business, not this file's: nothing here knows what a juniper is.
//!
//! Three rules the tests hold:
//!
//! - every item a shape names is an item the registry knows — a shape that
//!   asked for an id the pack can never hold is a recipe nobody can run;
//! - every shape cell is on the grid — a position outside 3×3 is a position
//!   no hand can reach;
//! - no two recipes share a shape — two recipes the same grid satisfies
//!   would be two answers to one question, and the table would drift.

use serde::ser::SerializeStruct;
use serde::{Deserialize, Serialize, Serializer};

use crate::items::ItemId;

/// The bench grid's side: three cells across, three down (UI-DESIGN § 6).
pub const GRID_SIDE: usize = 3;

/// One cell of a recipe's shape: a position on the 3×3 grid and the item the
/// position must hold. Row 0 is the top; col 0 is the left.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShapeCell {
    pub row: u8,
    pub col: u8,
    pub item: ItemId,
}

/// The bench grid: nine cells, row-major, each holding an item or nothing.
///
/// The grid is a **proposal**, not a fact: the page lays it out, the server
/// answers it, and the pack is spent only when the answer is yes (D30). It
/// lives here, native, because the matching rules and the refusal are the
/// maths that matters, and the maths that matters is tested by
/// `cargo test --workspace` (the wasm-only trap, named in the handoff).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Grid {
    cells: [Option<ItemId>; GRID_SIDE * GRID_SIDE],
}

impl Grid {
    /// An empty grid: nine empties, waiting for a shape.
    pub fn new() -> Self {
        Self::default()
    }

    /// A grid from nine cells, row-major. `None` when the list is not nine
    /// long: a grid of the wrong size is not a grid, it is a mistake, and the
    /// server refuses mistakes rather than guessing at them.
    pub fn from_cells(cells: Vec<Option<ItemId>>) -> Option<Self> {
        if cells.len() != GRID_SIDE * GRID_SIDE {
            return None;
        }
        let mut grid = Self::new();
        for (i, cell) in cells.into_iter().enumerate() {
            grid.cells[i] = cell;
        }
        Some(grid)
    }

    /// What one cell holds, if anything.
    pub fn cell(&self, row: u8, col: u8) -> Option<ItemId> {
        debug_assert!((row as usize) < GRID_SIDE && (col as usize) < GRID_SIDE);
        self.cells[row as usize * GRID_SIDE + col as usize]
    }

    /// Put an item in one cell, or empty it.
    pub fn set(&mut self, row: u8, col: u8, item: Option<ItemId>) {
        debug_assert!((row as usize) < GRID_SIDE && (col as usize) < GRID_SIDE);
        self.cells[row as usize * GRID_SIDE + col as usize] = item;
    }

    /// Is the grid empty? An empty grid crafts nothing; it is a refusal with
    /// a name (`refusal` says so).
    pub fn is_empty(&self) -> bool {
        self.cells.iter().all(|c| c.is_none())
    }

    /// The filled cells, row-major: `(row, col, item)`.
    pub fn filled(&self) -> Vec<(u8, u8, ItemId)> {
        let mut out = Vec::new();
        for (i, cell) in self.cells.iter().enumerate() {
            if let Some(item) = cell {
                out.push(((i / GRID_SIDE) as u8, (i % GRID_SIDE) as u8, *item));
            }
        }
        out
    }

    /// The cells as the server receives them: nine entries, row-major.
    pub fn to_cells(&self) -> [Option<ItemId>; GRID_SIDE * GRID_SIDE] {
        self.cells
    }
}

/// One recipe of the graph: a shape on the bench grid, and what it makes.
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct RecipeDef {
    /// The stable id the server and the proofs ask by (`POST /craft`).
    pub id: String,
    /// The name a person reads.
    pub name: String,
    /// The shape: the cells the recipe occupies and what each must hold.
    /// This is the definition — the counts are derived, never stored.
    pub shape: Vec<ShapeCell>,
    /// What it puts back, as (item id, count) pairs.
    pub outputs: Vec<(ItemId, u32)>,
}

impl RecipeDef {
    /// The counts the shape asks for, derived: the multiset the pack check
    /// and the craft bar read. Never stored beside the shape, so the two
    /// cannot drift — the shape is the one definition (Phase 1b, unit 2).
    pub fn inputs(&self) -> Vec<(ItemId, u32)> {
        let mut counts: Vec<(ItemId, u32)> = Vec::new();
        for cell in &self.shape {
            match counts.iter_mut().find(|(id, _)| *id == cell.item) {
                Some((_, n)) => *n += 1,
                None => counts.push((cell.item, 1)),
            }
        }
        counts.sort_by_key(|(id, _)| *id);
        counts
    }

    /// Could a pack holding `held(id)` of every item run this recipe? The
    /// only question the graph asks beside the shape: does the pack hold the
    /// inputs? The server owns the answer (D30) — this is the same question
    /// asked in one place so the server and the tests cannot disagree.
    pub fn satisfiable(&self, held: impl Fn(ItemId) -> u32) -> bool {
        self.inputs().iter().all(|(id, n)| held(*id) >= *n)
    }

    /// Does this grid satisfy this recipe **exactly**? Every cell of the
    /// shape holds the item the shape names, and no cell outside the shape
    /// holds anything. A near-match is not a match: the bench is the game's
    /// signature verb, and a verb that half-worked would teach the player
    /// nothing. The near-match is what `refusal` is for.
    pub fn matches(&self, grid: &Grid) -> bool {
        let cells = grid.to_cells();
        // Every shape cell holds its item...
        for cell in &self.shape {
            let idx = cell.row as usize * GRID_SIDE + cell.col as usize;
            if cells[idx] != Some(cell.item) {
                return false;
            }
        }
        // ...and nothing outside the shape holds anything.
        for (i, held) in cells.iter().enumerate() {
            if held.is_none() {
                continue;
            }
            let wanted = self
                .shape
                .iter()
                .any(|c| c.row as usize * GRID_SIDE + c.col as usize == i);
            if !wanted {
                return false;
            }
        }
        true
    }
}

/// The wire form (D24): the id, the name, the **derived** counts, the shape,
/// and the outputs. The counts ride beside the shape so the craft bar can
/// light what the pack can feed and the proofs can report them; the shape is
/// what the server matches, and the counts are never read as the definition.
impl Serialize for RecipeDef {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut st = serializer.serialize_struct("RecipeDef", 5)?;
        st.serialize_field("id", &self.id)?;
        st.serialize_field("name", &self.name)?;
        st.serialize_field("inputs", &self.inputs())?;
        st.serialize_field("shape", &self.shape)?;
        st.serialize_field("outputs", &self.outputs)?;
        st.end()
    }
}

/// The recipe table, built once.
pub fn recipes() -> &'static [RecipeDef] {
    use std::sync::OnceLock;
    static TABLE: OnceLock<Vec<RecipeDef>> = OnceLock::new();
    TABLE.get_or_init(recipe_table)
}

fn recipe_table() -> Vec<RecipeDef> {
    use crate::blocks::block_id;
    vec![
        // A log sawn into planks: the oldest trade there is. The log goes in
        // the top-left cell; the bench answers with two planks.
        RecipeDef {
            id: "saw_planks".to_string(),
            name: "saw planks".to_string(),
            shape: vec![ShapeCell {
                row: 0,
                col: 0,
                item: block_id("juniper_log"),
            }],
            outputs: vec![(block_id("plank"), 2)],
        },
        // Two sands side by side across the top row, smelted into glass: the
        // desert's own recipe.
        RecipeDef {
            id: "smelt_glass".to_string(),
            name: "smelt glass".to_string(),
            shape: vec![
                ShapeCell {
                    row: 0,
                    col: 0,
                    item: block_id("desert_sand"),
                },
                ShapeCell {
                    row: 0,
                    col: 1,
                    item: block_id("desert_sand"),
                },
            ],
            outputs: vec![(block_id("glass"), 1)],
        },
        // Sand over hardpan down the left column, pressed into adobe: the
        // building trade.
        RecipeDef {
            id: "press_adobe".to_string(),
            name: "press adobe".to_string(),
            shape: vec![
                ShapeCell {
                    row: 0,
                    col: 0,
                    item: block_id("desert_sand"),
                },
                ShapeCell {
                    row: 1,
                    col: 0,
                    item: block_id("hardpan"),
                },
            ],
            outputs: vec![(block_id("adobe"), 1)],
        },
        // Glass over tin down the left column, framed into a lamp: light, for
        // a body that has earned it. The lamp is a block like any other;
        // whether it lights anything is a conversation the spec has not had
        // yet (D50).
        RecipeDef {
            id: "frame_lamp".to_string(),
            name: "frame a lamp".to_string(),
            shape: vec![
                ShapeCell {
                    row: 0,
                    col: 0,
                    item: block_id("glass"),
                },
                ShapeCell {
                    row: 1,
                    col: 0,
                    item: block_id("tin"),
                },
            ],
            outputs: vec![(block_id("lamp"), 1)],
        },
        // A plank split down the middle: the stick is the component every
        // tool begins as (Phase 1b, unit 3). Two planks down the left
        // column, and the bench answers with two sticks — one apiece, no
        // free lunch, and a shape two cells wide so the grid earns its keep.
        RecipeDef {
            id: "split_stick".to_string(),
            name: "make a stick".to_string(),
            shape: vec![
                ShapeCell {
                    row: 0,
                    col: 0,
                    item: block_id("plank"),
                },
                ShapeCell {
                    row: 1,
                    col: 0,
                    item: block_id("plank"),
                },
            ],
            outputs: vec![(crate::items::STICK, 2)],
        },
        // The hammer: the joke `docs/WESTERN-LAYER.md` § 2.2 names, and the
        // phase acceptance's own sentence — two planks across the top for the
        // head, a stick down from the left for the handle, and the thing
        // appears. The material is a proposal in this table (D125); the
        // server still decides the swing (D30).
        RecipeDef {
            id: "make_hammer".to_string(),
            name: "make a hammer".to_string(),
            shape: vec![
                ShapeCell {
                    row: 0,
                    col: 0,
                    item: block_id("plank"),
                },
                ShapeCell {
                    row: 0,
                    col: 1,
                    item: block_id("plank"),
                },
                ShapeCell {
                    row: 1,
                    col: 0,
                    item: crate::items::STICK,
                },
            ],
            outputs: vec![(crate::items::HAMMER, 1)],
        },
    ]
}

/// The recipe an id names, if the graph has one.
pub fn recipe_by_id(id: &str) -> Option<&'static RecipeDef> {
    recipes().iter().find(|r| r.id == id)
}

/// The recipe this grid satisfies, if the graph has one. Two recipes sharing
/// a shape would answer the same grid twice, and the table's tests forbid
/// it, so the answer is unique.
pub fn match_grid(grid: &Grid) -> Option<&'static RecipeDef> {
    recipes().iter().find(|r| r.matches(grid))
}

/// What a person calls a cell: the grid's own vocabulary, so the refusal can
/// name a place instead of a pair of numbers.
pub fn cell_name(row: u8, col: u8) -> &'static str {
    match (row, col) {
        (0, 0) => "top-left",
        (0, 1) => "top-middle",
        (0, 2) => "top-right",
        (1, 0) => "middle-left",
        (1, 1) => "center",
        (1, 2) => "middle-right",
        (2, 0) => "bottom-left",
        (2, 1) => "bottom-middle",
        (2, 2) => "bottom-right",
        _ => "unknown",
    }
}

/// The item's registry name, or "?" for an id the registry does not know —
/// the same fallback the pack's published entries use (D24).
fn item_name(id: ItemId) -> String {
    crate::items::item_def(id)
        .map(|d| d.name.clone())
        .unwrap_or_else(|| "?".to_string())
}

/// The shape cells the grid does not satisfy: `(row, col, wanted item)`, in
/// the shape's own order.
fn wrong_cells(recipe: &RecipeDef, grid: &Grid) -> Vec<(u8, u8, ItemId)> {
    recipe
        .shape
        .iter()
        .filter(|c| grid.cell(c.row, c.col) != Some(c.item))
        .map(|c| (c.row, c.col, c.item))
        .collect()
}

/// The cells the grid fills that the recipe's shape does not want:
/// `(row, col, item)`, row-major.
fn extra_cells(recipe: &RecipeDef, grid: &Grid) -> Vec<(u8, u8, ItemId)> {
    grid.filled()
        .into_iter()
        .filter(|(row, col, _)| !recipe.shape.iter().any(|c| c.row == *row && c.col == *col))
        .collect()
}

/// Why this grid did not craft, in the server's own words.
///
/// The refusal names the shape the nearest recipe wanted — where its items
/// go, what the grid holds instead, what the grid holds that the recipe does
/// not want — because a nearly-right recipe is the most satisfying thing in
/// a crafting game and it only works if the game says so (UI-DESIGN § 4.2).
/// The nearest recipe is the one with the fewest cells wrong or unwanted,
/// and between equals the one with more of its cells already right — the
/// hand was nearer *that* shape. Ties go to the table's order, so the answer
/// is stable.
///
/// The caller only asks this when [`match_grid`] answered `None`; a grid
/// that matches a recipe is a craft, not a refusal.
pub fn refusal(grid: &Grid) -> String {
    if grid.is_empty() {
        return "the grid holds nothing — lay the shape out before you swing".to_string();
    }
    // The ordering key: (cells wrong or unwanted, cells already right,
    // reversed) — fewer wrong first, and between equals more right first.
    let mut best: Option<(&RecipeDef, (usize, std::cmp::Reverse<usize>))> = None;
    for recipe in recipes() {
        let wrong = wrong_cells(recipe, grid).len();
        let extra = extra_cells(recipe, grid).len();
        let placed = recipe.shape.len() - wrong;
        let key = (wrong + extra, std::cmp::Reverse(placed));
        if best.map(|(_, b)| key < b).unwrap_or(true) {
            best = Some((recipe, key));
        }
    }
    let (recipe, _) = match best {
        Some(pair) => pair,
        // The table is not empty (the tests hold it), so this is unreachable;
        // a refusal that panics would be worse than one that says so.
        None => return "the graph has no recipe to answer this grid".to_string(),
    };
    let filled = grid.filled();
    let mut reasons: Vec<String> = Vec::new();
    // The cells the shape wants and the grid does not give.
    for (row, col, wanted) in wrong_cells(recipe, grid) {
        // Where does the wanted item sit, if it sits anywhere? Say where it
        // is and where it belongs — the nearly-right case, named.
        let elsewhere: Vec<String> = filled
            .iter()
            .filter(|(r, c, item)| *item == wanted && (*r != row || *c != col))
            .map(|(r, c, _)| cell_name(*r, *c).to_string())
            .collect();
        if !elsewhere.is_empty() {
            reasons.push(format!(
                "the {} is at the {} — {} wants it at the {}",
                item_name(wanted),
                elsewhere.join(" and the "),
                recipe.name,
                cell_name(row, col)
            ));
            continue;
        }
        match grid.cell(row, col) {
            None => reasons.push(format!(
                "the {} cell must hold {}",
                cell_name(row, col),
                item_name(wanted)
            )),
            Some(other) => reasons.push(format!(
                "the {} cell holds {} — {} wants {}",
                cell_name(row, col),
                item_name(other),
                recipe.name,
                item_name(wanted)
            )),
        }
    }
    // The cells the grid fills that the shape does not want — except the
    // items already named as misplaced, which the reasons above cover.
    let misplaced: Vec<ItemId> = wrong_cells(recipe, grid)
        .iter()
        .filter(|(row, col, wanted)| {
            filled
                .iter()
                .any(|(r, c, item)| item == wanted && (r != row || c != col))
        })
        .map(|(_, _, wanted)| *wanted)
        .collect();
    for (row, col, item) in extra_cells(recipe, grid) {
        if misplaced.contains(&item) {
            continue;
        }
        reasons.push(format!(
            "the {} cell holds {}, which {} does not want",
            cell_name(row, col),
            item_name(item),
            recipe.name
        ));
    }
    format!("that is not {}: {}", recipe.name, reasons.join("; "))
}

/// The recipe table as the server sends it to the client (D24).
pub fn recipe_table_json() -> String {
    serde_json::to_string(recipes()).expect("the recipe table serializes")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::blocks::block_id;
    use crate::items::{item_def, items};
    use std::collections::HashMap;

    /// A grid from (row, col, item) triples, for the tests below.
    fn grid_of(cells: &[(u8, u8, ItemId)]) -> Grid {
        let mut grid = Grid::new();
        for (row, col, item) in cells {
            grid.set(*row, *col, Some(*item));
        }
        grid
    }

    #[test]
    fn the_graph_is_not_empty() {
        assert!(!recipes().is_empty());
    }

    #[test]
    fn recipe_ids_are_unique() {
        let mut seen: Vec<String> = Vec::new();
        for r in recipes() {
            assert!(
                !seen.contains(&r.id),
                "the recipe id {} is named twice",
                r.id
            );
            seen.push(r.id.clone());
        }
    }

    #[test]
    fn every_item_a_shape_names_is_a_registered_item() {
        for r in recipes() {
            for cell in &r.shape {
                assert!(
                    item_def(cell.item).is_some(),
                    "recipe {} asks for item {}, which the registry does not know",
                    r.id,
                    cell.item
                );
            }
            for (id, n) in &r.outputs {
                assert!(
                    item_def(*id).is_some(),
                    "recipe {} makes item {id}, which the registry does not know",
                    r.id
                );
                assert!(*n > 0, "recipe {} makes none of item {id}", r.id);
            }
        }
    }

    #[test]
    fn every_shape_cell_is_on_the_grid() {
        // A position outside 3×3 is a position no hand can reach.
        for r in recipes() {
            for cell in &r.shape {
                assert!(
                    (cell.row as usize) < GRID_SIDE && (cell.col as usize) < GRID_SIDE,
                    "recipe {} names cell ({}, {}), off the grid",
                    r.id,
                    cell.row,
                    cell.col
                );
            }
        }
    }

    #[test]
    fn no_two_recipes_share_a_shape() {
        // Two recipes the same grid satisfies would be two answers to one
        // question; the first in the table would silently win.
        let mut seen: Vec<Vec<(u8, u8, ItemId)>> = Vec::new();
        for r in recipes() {
            let mut shape: Vec<(u8, u8, ItemId)> =
                r.shape.iter().map(|c| (c.row, c.col, c.item)).collect();
            shape.sort();
            assert!(
                !seen.contains(&shape),
                "recipe {} shares its shape with another recipe",
                r.id
            );
            seen.push(shape);
        }
    }

    #[test]
    fn every_recipe_produces_something() {
        for r in recipes() {
            assert!(!r.outputs.is_empty(), "recipe {} makes nothing", r.id);
        }
    }

    #[test]
    fn the_derived_counts_are_the_shapes_own() {
        // The multiset is derived from the shape, never stored beside it:
        // two sands side by side derive two sands, one log derives one log.
        let smelt = recipe_by_id("smelt_glass").expect("the table has a smelt");
        assert_eq!(smelt.inputs(), vec![(block_id("desert_sand"), 2)]);
        let saw = recipe_by_id("saw_planks").expect("the table has a saw");
        assert_eq!(saw.inputs(), vec![(block_id("juniper_log"), 1)]);
        for r in recipes() {
            let derived: HashMap<ItemId, u32> = r.inputs().into_iter().collect();
            let counted: HashMap<ItemId, u32> = {
                let mut m = HashMap::new();
                for cell in &r.shape {
                    *m.entry(cell.item).or_insert(0) += 1;
                }
                m
            };
            assert_eq!(derived, counted, "recipe {} drifts from its shape", r.id);
        }
    }

    #[test]
    fn an_empty_pack_runs_no_recipe() {
        for r in recipes() {
            assert!(
                !r.satisfiable(|_| 0),
                "recipe {} runs on an empty pack",
                r.id
            );
        }
    }

    #[test]
    fn satisfiability_is_the_exact_count() {
        // The graph is asked one question — does the pack hold the inputs —
        // and the answer is the count, not a mood: one short is no, however
        // many kinds of input the recipe has.
        for r in recipes() {
            let empty: HashMap<ItemId, u32> = HashMap::new();
            assert!(!r.satisfiable(|id| empty.get(&id).copied().unwrap_or(0)));
            let mut full: HashMap<ItemId, u32> = HashMap::new();
            for (id, n) in r.inputs() {
                full.insert(id, n);
            }
            assert!(
                r.satisfiable(|id| full.get(&id).copied().unwrap_or(0)),
                "recipe {} was refused with its inputs held",
                r.id
            );
            for (id, n) in r.inputs() {
                let one_short: HashMap<ItemId, u32> = full
                    .iter()
                    .map(|(k, v)| (*k, if *k == id { n - 1 } else { *v }))
                    .collect();
                assert!(
                    !r.satisfiable(|id| one_short.get(&id).copied().unwrap_or(0)),
                    "recipe {} ran one short of its inputs",
                    r.id
                );
            }
        }
    }

    #[test]
    fn every_recipes_own_shape_matches_itself() {
        // The round trip: lay the shape out exactly and the grid is the
        // recipe's. If this fails, the table and the matcher disagree.
        for r in recipes() {
            let cells: Vec<(u8, u8, ItemId)> =
                r.shape.iter().map(|c| (c.row, c.col, c.item)).collect();
            let grid = grid_of(&cells);
            assert!(
                r.matches(&grid),
                "recipe {} does not match its own shape",
                r.id
            );
            assert_eq!(
                match_grid(&grid).map(|m| m.id.as_str()),
                Some(r.id.as_str()),
                "recipe {}'s own grid answers as another recipe",
                r.id
            );
        }
    }

    #[test]
    fn an_extra_item_breaks_the_match() {
        // The grid holds one thing more than the shape wants: not a match.
        // The extra is an output item the shape never names, placed in the
        // first cell the shape leaves empty.
        for r in recipes() {
            let mut cells: Vec<(u8, u8, ItemId)> =
                r.shape.iter().map(|c| (c.row, c.col, c.item)).collect();
            let extra = r.outputs[0].0;
            let free = (0..GRID_SIDE as u8)
                .flat_map(|row| (0..GRID_SIDE as u8).map(move |col| (row, col)))
                .find(|(row, col)| !cells.iter().any(|(r2, c2, _)| r2 == row && c2 == col))
                .expect("a 3-cell shape leaves a cell free");
            cells.push((free.0, free.1, extra));
            let grid = grid_of(&cells);
            assert!(
                match_grid(&grid).is_none(),
                "recipe {} matched a grid with an extra {}",
                r.id,
                extra
            );
        }
    }

    #[test]
    fn a_misplaced_item_breaks_the_match() {
        // Move the shape's first cell's item to another cell: the shape is
        // no longer where it was laid, and the grid matches nothing.
        for r in recipes() {
            let first = r.shape[0];
            let mut cells: Vec<(u8, u8, ItemId)> =
                r.shape.iter().map(|c| (c.row, c.col, c.item)).collect();
            cells[0] = (2, 2, first.item);
            let grid = grid_of(&cells);
            assert!(
                match_grid(&grid).is_none(),
                "recipe {} matched its shape moved to the bottom-right",
                r.id
            );
        }
    }

    #[test]
    fn an_empty_grid_matches_nothing() {
        assert!(match_grid(&Grid::new()).is_none());
    }

    #[test]
    fn a_grid_of_the_wrong_size_is_not_a_grid() {
        assert!(Grid::from_cells(vec![None]).is_none());
        assert!(Grid::from_cells(vec![None; 8]).is_none());
        assert!(Grid::from_cells(vec![None; 10]).is_none());
        assert!(Grid::from_cells(vec![None; 9]).is_some());
    }

    #[test]
    fn the_refusal_of_an_empty_grid_says_so() {
        let why = refusal(&Grid::new());
        assert!(why.contains("holds nothing"), "the refusal is: {why}");
    }

    #[test]
    fn the_refusal_names_where_the_item_belongs() {
        // The log in the bottom-right, the saw wanting it top-left: the
        // refusal says where it is and where it belongs.
        let log = block_id("juniper_log");
        let grid = grid_of(&[(2, 2, log)]);
        let why = refusal(&grid);
        assert!(why.contains("saw planks"), "the refusal is: {why}");
        assert!(why.contains("bottom-right"), "the refusal is: {why}");
        assert!(why.contains("top-left"), "the refusal is: {why}");
        assert!(why.contains("juniper_log"), "the refusal is: {why}");
    }

    #[test]
    fn the_refusal_says_what_a_cell_must_hold() {
        // One sand of the two the smelt wants: the refusal names the cell
        // that is still empty.
        let sand = block_id("desert_sand");
        let grid = grid_of(&[(0, 0, sand)]);
        let why = refusal(&grid);
        assert!(why.contains("smelt glass"), "the refusal is: {why}");
        assert!(why.contains("top-middle"), "the refusal is: {why}");
        assert!(why.contains("desert_sand"), "the refusal is: {why}");
    }

    #[test]
    fn the_refusal_names_what_the_grid_holds_unwanted() {
        // The saw's log laid correctly, plus a plank the recipe does not
        // want: the refusal names the unwanted cell.
        let log = block_id("juniper_log");
        let plank = block_id("plank");
        let grid = grid_of(&[(0, 0, log), (2, 2, plank)]);
        let why = refusal(&grid);
        assert!(why.contains("saw planks"), "the refusal is: {why}");
        assert!(why.contains("bottom-right"), "the refusal is: {why}");
        assert!(why.contains("plank"), "the refusal is: {why}");
        assert!(why.contains("does not want"), "the refusal is: {why}");
    }

    #[test]
    fn the_table_serializes_with_shape_and_derived_counts() {
        let json = recipe_table_json();
        let table: Vec<serde_json::Value> = serde_json::from_str(&json).expect("parses");
        assert_eq!(table.len(), recipes().len());
        for (row, recipe) in table.iter().zip(recipes()) {
            assert_eq!(row["id"], recipe.id.as_str());
            assert!(
                row["shape"].is_array(),
                "recipe {} has no shape on the wire",
                recipe.id
            );
            assert_eq!(row["shape"].as_array().unwrap().len(), recipe.shape.len());
            // The counts ride beside the shape, derived (D24's rule, one
            // more time): two sands for the smelt, one log for the saw.
            let inputs: Vec<(u64, u64)> = row["inputs"]
                .as_array()
                .unwrap()
                .iter()
                .map(|e| (e[0].as_u64().unwrap(), e[1].as_u64().unwrap()))
                .collect();
            let derived: Vec<(u64, u64)> = recipe
                .inputs()
                .iter()
                .map(|(id, n)| (*id as u64, *n as u64))
                .collect();
            assert_eq!(inputs, derived, "recipe {}'s wire counts drift", recipe.id);
        }
        // And the round trip: the wire form parses back into the table.
        let back: Vec<RecipeDef> = serde_json::from_str(&json).expect("round-trips");
        assert_eq!(back, recipes().to_vec());
    }

    #[test]
    fn every_recipe_names_an_item_the_registry_knows_by_name() {
        // The guard against a renamed block: the table asks the block table
        // by name, so a rename panics at the first call rather than drifting.
        assert!(items().iter().any(|i| i.name == "plank"));
        assert!(items().iter().any(|i| i.name == "glass"));
    }

    #[test]
    fn the_cell_names_are_the_grids_own_vocabulary() {
        assert_eq!(cell_name(0, 0), "top-left");
        assert_eq!(cell_name(1, 1), "center");
        assert_eq!(cell_name(2, 2), "bottom-right");
    }

    #[test]
    fn the_phase_acceptance_sentence_is_craftable() {
        // "A player lays two planks and a stick in the right cells, swings,
        // and gets the thing" (docs/SPEC.md § 8, Phase 1b): the pack holds
        // exactly that, the grid is the hammer's shape, and the graph answers
        // with the hammer. The sentence is playable, not aspirational.
        let plank = block_id("plank");
        let stick = crate::items::STICK;
        let hammer = recipe_by_id("make_hammer").expect("the table has a hammer");
        let mut held: HashMap<ItemId, u32> = HashMap::new();
        held.insert(plank, 2);
        held.insert(stick, 1);
        assert!(
            hammer.satisfiable(|id| held.get(&id).copied().unwrap_or(0)),
            "the acceptance sentence's pack does not feed the hammer"
        );
        let grid = grid_of(&[(0, 0, plank), (0, 1, plank), (1, 0, stick)]);
        assert_eq!(
            match_grid(&grid).map(|m| m.id.as_str()),
            Some("make_hammer"),
            "two planks and a stick in the right cells are not the hammer"
        );
        // One plank short is not the sentence, and the graph says so.
        held.insert(plank, 1);
        assert!(
            !hammer.satisfiable(|id| held.get(&id).copied().unwrap_or(0)),
            "the hammer ran one plank short"
        );
    }

    #[test]
    fn the_stick_recipe_is_two_planks_for_two_sticks() {
        let split = recipe_by_id("split_stick").expect("the table has a split");
        assert_eq!(split.inputs(), vec![(block_id("plank"), 2)]);
        assert_eq!(split.outputs, vec![(crate::items::STICK, 2)]);
        let grid = grid_of(&[(0, 0, block_id("plank")), (1, 0, block_id("plank"))]);
        assert_eq!(
            match_grid(&grid).map(|m| m.id.as_str()),
            Some("split_stick")
        );
    }

    #[test]
    fn the_refusal_of_a_hammer_grid_names_the_missing_handle() {
        // Two planks across the top and the stick at the top-right instead
        // of the middle-left: the refusal says where the stick is and where
        // the hammer wants it — the nearly-right case, named (UI-DESIGN
        // § 4.2).
        let plank = block_id("plank");
        let stick = crate::items::STICK;
        let grid = grid_of(&[(0, 0, plank), (0, 1, plank), (0, 2, stick)]);
        let why = refusal(&grid);
        assert!(why.contains("make a hammer"), "the refusal is: {why}");
        assert!(why.contains("top-right"), "the refusal is: {why}");
        assert!(why.contains("middle-left"), "the refusal is: {why}");
        assert!(why.contains("stick"), "the refusal is: {why}");
    }
}
