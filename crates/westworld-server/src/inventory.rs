//! The player's pack: what a body carries (Phase 1's inventory, v0).
//!
//! The pack is a server-owned fact, like the body itself (D30): the client
//! asks and is told, and decides nothing. What the pack holds is a count per
//! **item id** from the registry (`westworld_core::items`), and the only
//! thing that goes in it today is what a hunted animal leaves — raw meat.
//! Block items exist in the registry and are deliberately *not* gathered
//! yet: breaking a block that fills the pack and placing one that empties it
//! is an economy change of its own, and it gets its own unit, its own
//! decision and its own proof.
//!
//! The stack cap is a number with a test behind it: a pack that grows
//! without bound is a leak, and a proof that counts meat counts against the
//! cap.

use std::collections::HashMap;

use westworld_core::{items, ItemId, RAW_MEAT};

/// How many of one item one body may carry.
pub const STACK_CAP: u32 = 64;

/// One body's pack: how many of each item it carries.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Inventory {
    counts: HashMap<ItemId, u32>,
}

impl Inventory {
    pub fn new() -> Self {
        Self::default()
    }

    /// Put one of an item in the pack. Returns the count now held, or `None`
    /// when the pack is already at the cap for that item — an item that will
    /// not fit is refused, not silently dropped.
    pub fn add(&mut self, id: ItemId, n: u32) -> Option<u32> {
        let count = self.counts.entry(id).or_insert(0);
        if *count >= STACK_CAP {
            return None;
        }
        *count += n;
        Some(*count)
    }

    /// Take one of an item out of the pack. Returns the count remaining, or
    /// `None` when the pack does not hold one.
    pub fn take(&mut self, id: ItemId) -> Option<u32> {
        let count = self.counts.get_mut(&id)?;
        if *count == 0 {
            return None;
        }
        *count -= 1;
        let remaining = *count;
        if remaining == 0 {
            self.counts.remove(&id);
        }
        Some(remaining)
    }

    /// How many of an item the pack holds.
    pub fn count(&self, id: ItemId) -> u32 {
        self.counts.get(&id).copied().unwrap_or(0)
    }

    /// The pack as the server publishes it: the item id, its name from the
    /// registry, the count, and whether the item places a block. An item the
    /// registry does not know cannot be published, because a name the client
    /// cannot look up is a number the client cannot use (D24). The block flag
    /// is what tells the client which of its entries the hotbar offers: a
    /// placeable block is carried differently from food (D60).
    pub fn published(&self) -> Vec<serde_json::Value> {
        let mut out: Vec<_> = self
            .counts
            .iter()
            .filter_map(|(id, count)| {
                let def = items().iter().find(|i| i.id == *id)?;
                Some(serde_json::json!({
                    "id": id,
                    "name": def.name,
                    "count": count,
                    "block": def.block.is_some(),
                }))
            })
            .collect();
        out.sort_by_key(|v| v["id"].as_u64().unwrap_or(0));
        out
    }
}

/// The meat a hunted animal leaves: one piece, one take from the pack.
pub fn hunted_meat() -> ItemId {
    RAW_MEAT
}

#[cfg(test)]
mod tests {
    use super::*;
    use westworld_core::block_id;

    #[test]
    fn a_new_pack_is_empty() {
        let inv = Inventory::new();
        assert!(inv.published().is_empty());
        assert_eq!(inv.count(RAW_MEAT), 0);
    }

    #[test]
    fn meat_goes_in_and_comes_out() {
        let mut inv = Inventory::new();
        assert_eq!(inv.add(RAW_MEAT, 1), Some(1));
        assert_eq!(inv.add(RAW_MEAT, 2), Some(3));
        assert_eq!(inv.count(RAW_MEAT), 3);
        assert_eq!(inv.take(RAW_MEAT), Some(2));
        assert_eq!(inv.take(RAW_MEAT), Some(1));
        assert_eq!(inv.take(RAW_MEAT), Some(0));
        // The last one out empties the slot: an empty pack is empty.
        assert!(inv.published().is_empty());
        // And taking what is not there is refused, not invented.
        assert_eq!(inv.take(RAW_MEAT), None);
    }

    #[test]
    fn the_pack_has_a_cap_and_the_cap_is_refused_not_dropped() {
        let mut inv = Inventory::new();
        for _ in 0..STACK_CAP {
            assert!(inv.add(RAW_MEAT, 1).is_some());
        }
        assert_eq!(inv.count(RAW_MEAT), STACK_CAP);
        assert_eq!(inv.add(RAW_MEAT, 1), None, "the cap was breached");
    }

    #[test]
    fn a_block_item_can_be_carried_too() {
        // The registry says a block item shares its block's id; the pack
        // does not care what an item is, only how many.
        let plank = block_id("plank");
        let mut inv = Inventory::new();
        assert_eq!(inv.add(plank, 3), Some(3));
        assert_eq!(inv.count(plank), 3);
        let published = inv.published();
        assert_eq!(published.len(), 1);
        assert_eq!(published[0]["name"], "plank");
        assert_eq!(published[0]["count"], 3);
        // The published entry says whether the item places a block, so the
        // client's hotbar is the pack's business and not a guess (D60).
        assert_eq!(published[0]["block"], true);
    }

    #[test]
    fn a_food_entry_says_it_places_nothing() {
        let mut inv = Inventory::new();
        inv.add(RAW_MEAT, 1);
        let published = inv.published();
        assert_eq!(published.len(), 1);
        assert_eq!(published[0]["name"], "raw_meat");
        assert_eq!(published[0]["block"], false);
    }

    #[test]
    fn the_published_pack_names_every_item_from_the_registry() {
        let mut inv = Inventory::new();
        inv.add(RAW_MEAT, 2);
        inv.add(block_id("plank"), 1);
        let published = inv.published();
        assert_eq!(published.len(), 2);
        for entry in &published {
            let id = entry["id"].as_u64().unwrap() as ItemId;
            assert!(
                items().iter().any(|i| i.id == id),
                "the pack published an item the registry does not know: {entry}"
            );
        }
    }
}
