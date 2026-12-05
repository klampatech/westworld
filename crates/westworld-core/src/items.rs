//! The item registry: what a thing in a player's pack *is*.
//!
//! This is Layer 1's registry seam (`docs/SPEC.md` § 2, "Registry — item and
//! block registry"): a block item shares its id with the block it places, so
//! breaking a block and holding what it was are the same number, and every
//! other item — food today, tools and ammunition later — is registered
//! beside them. Nothing here knows what a revolver or a pronghorn is.
//!
//! Two rules the tests hold:
//!
//! - a block item's id **is** the block's id, so `item_for_block` is a
//!   lookup and not a translation table that can drift;
//! - air and water are **not** items. Breaking air is not a thing, and water
//!   is a location rather than a thing a player carries (the spec's line:
//!   *water is a location, not a stat*).

use serde::{Deserialize, Serialize};

use crate::blocks::{blocks, BlockId};

/// An item id. Block items reuse the block's own id; everything else starts
/// at [`FIRST_FREE_ITEM`], so the two spaces can never collide.
pub type ItemId = u16;

/// The first id that is not a block item.
pub const FIRST_FREE_ITEM: ItemId = 256;

/// One row of the item table.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ItemDef {
    pub id: ItemId,
    pub name: String,
    /// The block this item places, if it is a block item.
    pub block: Option<BlockId>,
    /// How much of the hunger bar one of these restores, 0..=1. Zero for
    /// everything that is not food.
    pub food: f32,
}

impl ItemDef {
    /// Is this something a body can eat?
    pub fn is_food(&self) -> bool {
        self.food > 0.0
    }
}

/// The item table, built once.
pub fn items() -> &'static [ItemDef] {
    use std::sync::OnceLock;
    static TABLE: OnceLock<Vec<ItemDef>> = OnceLock::new();
    TABLE.get_or_init(item_table)
}

fn item_table() -> Vec<ItemDef> {
    let mut out = Vec::new();
    for block in blocks() {
        // Air is not a thing and water is a place: neither is carried.
        if block.name == "air" || block.name == "water" {
            continue;
        }
        out.push(ItemDef {
            id: block.id,
            name: block.name.clone(),
            block: Some(block.id),
            food: 0.0,
        });
    }
    out.push(ItemDef {
        id: RAW_MEAT,
        name: "raw_meat".to_string(),
        block: None,
        food: RAW_MEAT_FOOD,
    });
    out
}

/// Raw meat: what a hunted animal leaves. One piece is a third of the
/// hunger bar, which is the number the proof measures against.
pub const RAW_MEAT: ItemId = FIRST_FREE_ITEM;

/// How much of the hunger bar one piece of raw meat restores.
pub const RAW_MEAT_FOOD: f32 = 0.34;

/// The definition of one item id, if the registry has it.
pub fn item_def(id: ItemId) -> Option<&'static ItemDef> {
    items().iter().find(|i| i.id == id)
}

/// The item a broken block leaves, if it leaves one.
pub fn item_for_block(block: BlockId) -> Option<ItemId> {
    items()
        .iter()
        .find(|i| i.block == Some(block))
        .map(|i| i.id)
}

/// The item table as the server sends it to the client (D24).
pub fn item_table_json() -> String {
    serde_json::to_string(&items()).expect("the item table serializes")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::blocks::block_id;

    #[test]
    fn a_block_item_has_the_blocks_own_id() {
        for item in items() {
            if let Some(block) = item.block {
                assert_eq!(
                    item.id, block,
                    "{} does not share its block's id",
                    item.name
                );
            }
        }
    }

    #[test]
    fn air_and_water_are_not_items() {
        assert_eq!(item_for_block(block_id("air")), None);
        assert_eq!(item_for_block(block_id("water")), None);
    }

    #[test]
    fn every_other_block_leaves_an_item() {
        for block in blocks() {
            if block.name == "air" || block.name == "water" {
                continue;
            }
            let item =
                item_for_block(block.id).unwrap_or_else(|| panic!("{} drops nothing", block.name));
            assert_eq!(item, block.id);
        }
    }

    #[test]
    fn raw_meat_is_food_and_places_nothing() {
        let meat = item_def(RAW_MEAT).expect("raw meat is registered");
        assert!(meat.is_food());
        assert_eq!(meat.food, RAW_MEAT_FOOD);
        assert_eq!(meat.block, None);
    }

    #[test]
    fn no_block_item_is_food() {
        for item in items() {
            if item.block.is_some() {
                assert!(!item.is_food(), "{} is a block and food", item.name);
            }
        }
    }

    #[test]
    fn free_ids_start_past_every_block() {
        let highest_block = blocks().iter().map(|b| b.id).max().unwrap_or(0);
        assert!(FIRST_FREE_ITEM > highest_block);
        for item in items() {
            if item.block.is_none() {
                assert!(item.id >= FIRST_FREE_ITEM);
            }
        }
    }

    #[test]
    fn an_unknown_item_is_nothing() {
        assert!(item_def(60_000).is_none());
    }

    #[test]
    fn the_table_serializes_and_round_trips() {
        let json = item_table_json();
        let back: Vec<ItemDef> = serde_json::from_str(&json).expect("parses");
        assert_eq!(back.len(), items().len());
        assert_eq!(back.last().unwrap().name, "raw_meat");
    }
}
