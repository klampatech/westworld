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
    /// when the pack cannot hold all of them — an item that will not fit is
    /// refused, not silently dropped, and the refusal leaves no empty slot
    /// behind (Phase 2, F1: the shop buys and sells in stacks, and a stack
    /// that does not fit is refused whole).
    pub fn add(&mut self, id: ItemId, n: u32) -> Option<u32> {
        let count = self.counts.get(&id).copied().unwrap_or(0);
        if count + n > STACK_CAP {
            return None;
        }
        self.counts.insert(id, count + n);
        Some(count + n)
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

    /// Take `n` of an item out of the pack, all or nothing (Phase 2, F1):
    /// the shop sells and buys in stacks, and a sale the pack cannot make
    /// whole is refused, never part-made. Returns the count remaining.
    pub fn take_n(&mut self, id: ItemId, n: u32) -> Option<u32> {
        let count = *self.counts.get(&id)?;
        if count < n {
            return None;
        }
        let remaining = count - n;
        if remaining == 0 {
            self.counts.remove(&id);
        } else {
            self.counts.insert(id, remaining);
        }
        Some(remaining)
    }

    /// The pack as raw counts — the shape the player file remembers (Phase
    /// 2, F1: the purse and the goods survive a server restart).
    pub fn counts(&self) -> HashMap<ItemId, u32> {
        self.counts.clone()
    }

    /// A pack from raw counts — the player file's way back in.
    pub fn with_counts(counts: HashMap<ItemId, u32>) -> Self {
        Self { counts }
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
    fn a_stack_that_does_not_fit_is_refused_whole() {
        // Phase 2, F1: the shop trades in stacks. A stack that does not fit
        // is refused whole — the pack keeps what it held, and no empty slot
        // is left behind for a refused stack.
        let mut inv = Inventory::new();
        assert!(inv.add(RAW_MEAT, 60).is_some());
        assert_eq!(inv.add(RAW_MEAT, 5), None, "60 + 5 breaches the cap");
        assert_eq!(inv.count(RAW_MEAT), 60, "the refusal changed the pack");
        assert!(inv.add(RAW_MEAT, 4).is_some());
        assert_eq!(inv.count(RAW_MEAT), STACK_CAP);
        // And a brand-new id that cannot fit leaves no slot at all.
        let mut fresh = Inventory::new();
        assert_eq!(fresh.add(block_id("plank"), STACK_CAP + 1), None);
        assert!(fresh.published().is_empty(), "a refused stack left a slot");
    }

    #[test]
    fn take_n_is_all_or_nothing() {
        let mut inv = Inventory::new();
        inv.add(block_id("plank"), 5);
        assert_eq!(inv.take_n(block_id("plank"), 2), Some(3));
        assert_eq!(inv.count(block_id("plank")), 3);
        assert_eq!(
            inv.take_n(block_id("plank"), 4),
            None,
            "took what was not held"
        );
        assert_eq!(
            inv.count(block_id("plank")),
            3,
            "a refused take_n changed the pack"
        );
        assert_eq!(inv.take_n(block_id("plank"), 3), Some(0));
        assert_eq!(inv.take_n(block_id("plank"), 1), None);
        assert!(inv.published().is_empty());
    }

    #[test]
    fn the_pack_round_trips_through_raw_counts() {
        // Phase 2, F1: the player file remembers the pack as raw counts, and
        // the pack comes back out of them whole — the purse and the goods
        // survive the server's restart.
        let mut inv = Inventory::new();
        inv.add(RAW_MEAT, 7);
        inv.add(block_id("plank"), 12);
        inv.add(westworld_core::COIN, 10);
        let back = Inventory::with_counts(inv.counts());
        assert_eq!(back, inv);
        assert_eq!(back.count(westworld_core::COIN), 10);
        assert_eq!(back.count(RAW_MEAT), 7);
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
