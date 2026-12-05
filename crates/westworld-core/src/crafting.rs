//! The crafting graph: what a body's pack can *make*.
//!
//! This is the graph Phase 1 names ("crafting graph and inventory"): a small,
//! server-owned table of recipes, each one a multiset of inputs in, a multiset
//! of outputs out. It is deliberately **not** a shaped-grid system: the pack
//! is a set of counts, not a 3x3 grid, and a recipe that pretended to fill a
//! grid nobody renders would be a lie the server tells (D60). The server owns
//! the graph and the pack (D30): the client asks `POST /craft` and is told.
//!
//! Every recipe is Layer 1 — generic survival content with no western in it.
//! What a recipe *means* (sawing a log, smelting sand) is the block table's
//! business, not this file's: nothing here knows what a juniper is.
//!
//! Two rules the tests hold:
//!
//! - every input and output is an item the registry knows — a recipe that
//!   asked for an id the pack can never hold is a recipe nobody can run;
//! - no recipe's inputs repeat an item id — a multiset with two rows for the
//!   same item is two names for one count, and the table would drift.

use serde::{Deserialize, Serialize};

use crate::items::ItemId;

/// One recipe of the graph.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RecipeDef {
    /// The stable id the server and the proofs ask by (`POST /craft`).
    pub id: String,
    /// The name a person reads.
    pub name: String,
    /// What it takes out of the pack, as (item id, count) pairs.
    pub inputs: Vec<(ItemId, u32)>,
    /// What it puts back, as (item id, count) pairs.
    pub outputs: Vec<(ItemId, u32)>,
}

impl RecipeDef {
    /// Could a pack holding `held(id)` of every item run this recipe? The
    /// only question the graph asks: does the pack hold the inputs? The
    /// server owns the answer (D30) — this is the same question asked in
    /// one place so the server and the tests cannot disagree about it.
    pub fn satisfiable(&self, held: impl Fn(ItemId) -> u32) -> bool {
        self.inputs.iter().all(|(id, n)| held(*id) >= *n)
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
        // A log sawn into planks: the oldest trade there is.
        RecipeDef {
            id: "saw_planks".to_string(),
            name: "saw planks".to_string(),
            inputs: vec![(block_id("juniper_log"), 1)],
            outputs: vec![(block_id("plank"), 2)],
        },
        // Sand smelted into glass: the desert's own recipe.
        RecipeDef {
            id: "smelt_glass".to_string(),
            name: "smelt glass".to_string(),
            inputs: vec![(block_id("desert_sand"), 2)],
            outputs: vec![(block_id("glass"), 1)],
        },
        // Sand and hardpan pressed into adobe: the building trade.
        RecipeDef {
            id: "press_adobe".to_string(),
            name: "press adobe".to_string(),
            inputs: vec![
                (block_id("desert_sand"), 1),
                (block_id("hardpan"), 1),
            ],
            outputs: vec![(block_id("adobe"), 1)],
        },
        // Glass and tin framed into a lamp: light, for a body that has
        // earned it. The lamp is a block like any other; whether it lights
        // anything is a conversation the spec has not had yet (D50).
        RecipeDef {
            id: "frame_lamp".to_string(),
            name: "frame a lamp".to_string(),
            inputs: vec![(block_id("glass"), 1), (block_id("tin"), 1)],
            outputs: vec![(block_id("lamp"), 1)],
        },
    ]
}

/// The recipe an id names, if the graph has one.
pub fn recipe_by_id(id: &str) -> Option<&'static RecipeDef> {
    recipes().iter().find(|r| r.id == id)
}

/// The recipe table as the server sends it to the client (D24).
pub fn recipe_table_json() -> String {
    serde_json::to_string(recipes()).expect("the recipe table serializes")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::items::{item_def, items};
    use std::collections::HashMap;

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
    fn every_input_and_output_is_a_registered_item() {
        for r in recipes() {
            for (id, n) in r.inputs.iter().chain(r.outputs.iter()) {
                assert!(
                    item_def(*id).is_some(),
                    "recipe {} asks for item {id}, which the registry does not know",
                    r.id
                );
                assert!(*n > 0, "recipe {} asks for none of item {id}", r.id);
            }
        }
    }

    #[test]
    fn no_recipe_asks_the_same_item_twice() {
        for r in recipes() {
            let mut seen: Vec<ItemId> = Vec::new();
            for (id, _) in &r.inputs {
                assert!(
                    !seen.contains(id),
                    "recipe {} lists item {id} twice",
                    r.id
                );
                seen.push(*id);
            }
        }
    }

    #[test]
    fn every_recipe_produces_something() {
        for r in recipes() {
            assert!(!r.outputs.is_empty(), "recipe {} makes nothing", r.id);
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
            for (id, n) in &r.inputs {
                full.insert(*id, *n);
            }
            assert!(
                r.satisfiable(|id| full.get(&id).copied().unwrap_or(0)),
                "recipe {} was refused with its inputs held",
                r.id
            );
            for (id, n) in &r.inputs {
                let one_short: HashMap<ItemId, u32> = full
                    .iter()
                    .map(|(k, v)| (*k, if *k == *id { n - 1 } else { *v }))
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
    fn the_table_serializes_and_round_trips() {
        let json = recipe_table_json();
        let back: Vec<RecipeDef> = serde_json::from_str(&json).expect("parses");
        assert_eq!(back.len(), recipes().len());
        assert_eq!(back[0].id, "saw_planks");
    }

    #[test]
    fn every_recipe_names_an_item_the_registry_knows_by_name() {
        // The guard against a renamed block: the table asks the block table
        // by name, so a rename panics at the first call rather than drifting.
        assert!(items().iter().any(|i| i.name == "plank"));
        assert!(items().iter().any(|i| i.name == "glass"));
    }
}