//! The store: server-owned prices and stock (Phase 2, F1).
//!
//! Money is the noun every other western system is denominated in —
//! bounties, claims, horses, cattle, the saloon — and the store is where
//! the noun changes hands. Three rules live here, and they are the board's
//! own rules (D129) applied to a price list:
//!
//! - **The server owns the prices and the stock.** A client reads the price
//!   list and asks to buy or sell; it never decides what a thing costs or
//!   whether the store holds it (D30/D32). The handlers in `main.rs`
//!   measure the reach against where the *server* says the player is, and
//!   the money moves in the server's pack, never the client's.
//! - **Money is a count of a coin in the pack, and the server owns the
//!   mint.** The purse is the pack's `coin` count (`westworld_core::COIN`);
//!   a purse grows by the server's hand — a starting purse, a sale, a job's
//!   pay — and no block drop ever yields a coin, or the economy inflates.
//! - **The file belongs to one world.** The stock is written down like the
//!   board's postings: seed-checked, version-checked, atomic, and saved
//!   before the trade is reported (D35's rule).
//!
//! **Prices move.** Every world day, each row's prices drift by a seeded
//! factor — the same generator the country runs on (D19), forked per day
//! and per item, so the market is deterministic, restart-safe and the same
//! in every world: the drift is a pure function of the day and the item.
//! The file remembers the *stock*; the prices are computed when asked. The
//! roster, the prices, the starting purse and the drift band are all
//! **proposals** — numbers Kyle can move without moving the machinery,
//! shipped with the question in the handoff rather than withheld for it.

use std::collections::HashMap;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use westworld_core::{block_id, item_def, items, ItemId, SplitMix64};

/// How close a player must be to the store's counter to read the price list
/// or trade with it, in blocks. **A proposal**: the board's reach and the
/// bench's framing numbers are the same shape of number — Kyle can move it
/// without moving the machinery.
pub const SHOP_REACH: f32 = 5.0;

/// What a joining player starts with, in coins. **A proposal**: enough for
/// a meal and change, not enough for a hammer — the purse is meant to be
/// earned, and F2's jobs are where the earning starts. Kyle's number.
pub const STARTING_PURSE: u32 = 10;

/// The drift band: each day's market factor for an item lands in
/// `[PRICE_DRIFT_LO, PRICE_DRIFT_HI]`. **A proposal**: ±30% is a market
/// that moves without being a different market every morning.
pub const PRICE_DRIFT_LO: f64 = 0.7;
pub const PRICE_DRIFT_HI: f64 = 1.3;

/// The seed the price drift forks from. The market is a table, not terrain:
/// every world reads the same morning prices on the same day, so the drift
/// is a property of the day and the item alone.
const PRICE_SEED: u64 = 0x5EED;

/// One row of the price list: what the store charges for a thing, what it
/// pays for it, and how many it holds on the shelf. Zero means *this side
/// does not trade the item*: `sell == 0` is "not for sale", `buy == 0` is
/// "we do not buy it back". `stock` is the **base** shelf count — the
/// store's own morning delivery resets a sellable row to it each day.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct PriceRow {
    pub item: ItemId,
    /// What the store charges (coins per unit), 0 = not for sale.
    pub sell: u32,
    /// What the store pays (coins per unit), 0 = not bought back.
    pub buy: u32,
    /// The base shelf count the morning delivery resets to, 0 = not stocked.
    pub stock: u32,
}

impl PriceRow {
    fn new(item: ItemId, sell: u32, buy: u32, stock: u32) -> Self {
        Self {
            item,
            sell,
            buy,
            stock,
        }
    }
}

/// The store: the price list, the stock as it stands, and the day the
/// shelves were last delivered.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Shop {
    rows: Vec<PriceRow>,
    stock: HashMap<ItemId, u32>,
    restocked_day: u32,
}

impl Shop {
    /// The seeded store: the general store's own goods. **Every number here
    /// is a proposal** — the roster, the prices, the shelf counts — shipped
    /// so the machinery can be proved and Kyle can move them with numbers
    /// in front of him. The shapes that are *not* proposals, and the tests
    /// hold:
    ///
    /// - a row's `buy` never exceeds its `sell` — no arbitrage loop (buy
    ///   low, sell high back to the same counter); the drift preserves it;
    /// - every id is in the registry, and the coin is not on the list —
    ///   the store does not trade in money itself;
    /// - a row trades on at least one side.
    pub fn seeded() -> Self {
        let rows = vec![
            // Provisions and goods the store sells: meat for the hungry,
            // sticks and planks for the builder, a hammer for the handy,
            // glass for the window, a lamp for the dark.
            PriceRow::new(westworld_core::RAW_MEAT, 4, 2, 24),
            PriceRow::new(items::STICK, 2, 1, 24),
            PriceRow::new(block_id("plank"), 3, 1, 48),
            PriceRow::new(block_id("glass"), 2, 1, 24),
            PriceRow::new(items::HAMMER, 12, 0, 4),
            PriceRow::new(block_id("lamp"), 6, 0, 12),
            // What the store buys back: the haul a body brings in — meat
            // from the hunt, wood from the juniper, ore from the ground.
            // The ore rows are where F21's mining will earn its first
            // coins; the machinery does not change when they do.
            PriceRow::new(block_id("juniper_log"), 0, 2, 0),
            PriceRow::new(block_id("tin"), 0, 3, 0),
        ];
        let stock: HashMap<ItemId, u32> = rows
            .iter()
            .filter(|r| r.stock > 0)
            .map(|r| (r.item, r.stock))
            .collect();
        Self {
            rows,
            stock,
            // Day 0: the first read of day 1 delivers the shelves.
            restocked_day: 0,
        }
    }

    /// The price list, as the server publishes it for `day`: every row with
    /// its name from the registry, today's drifted prices, and the stock as
    /// it stands. An item the registry does not know cannot be published —
    /// a name the client cannot look up is a number the client cannot use
    /// (D24).
    pub fn published(&self, day: u32) -> Vec<serde_json::Value> {
        self.rows
            .iter()
            .filter_map(|row| {
                let def = item_def(row.item)?;
                Some(serde_json::json!({
                    "item": row.item,
                    "name": def.name,
                    "sell": self.sell_price(day, row.item).unwrap_or(0),
                    "buy": self.buy_price(day, row.item).unwrap_or(0),
                    "stock": self.stock_of(row.item),
                }))
            })
            .collect()
    }

    /// Today's market factor for an item: seeded, deterministic, in the
    /// drift band. The same day and the same item give the same factor on
    /// every machine, so a price can be checked, proved and restarted.
    fn factor(&self, day: u32, item: ItemId) -> f64 {
        let mut rng = SplitMix64::new(PRICE_SEED).fork(&format!("shop-price-{day}-{item}"));
        PRICE_DRIFT_LO + (PRICE_DRIFT_HI - PRICE_DRIFT_LO) * rng.next_f64()
    }

    /// What the store charges for an item today, if it sells it at all.
    pub fn sell_price(&self, day: u32, item: ItemId) -> Option<u32> {
        let row = self.rows.iter().find(|r| r.item == item)?;
        (row.sell > 0).then(|| drift_price(row.sell, self.factor(day, item)))
    }

    /// What the store pays for an item today, if it buys it at all.
    pub fn buy_price(&self, day: u32, item: ItemId) -> Option<u32> {
        let row = self.rows.iter().find(|r| r.item == item)?;
        (row.buy > 0).then(|| drift_price(row.buy, self.factor(day, item)))
    }

    /// How many of an item the store holds right now.
    pub fn stock_of(&self, item: ItemId) -> u32 {
        self.stock.get(&item).copied().unwrap_or(0)
    }

    /// Take `n` of an item off the shelf for a purchase. `false` when the
    /// store does not hold enough — the refusal is the store's own stock
    /// speaking, not the handler's guess.
    pub fn take_stock(&mut self, item: ItemId, n: u32) -> bool {
        let held = self.stock_of(item);
        if held < n {
            return false;
        }
        if held == n {
            self.stock.remove(&item);
        } else {
            self.stock.insert(item, held - n);
        }
        true
    }

    /// Put `n` of an item on the shelf for a sale. The store's warehouse
    /// holds what it buys: a bought-back row's warehouse waits across the
    /// morning delivery, and a sellable row's shelf is reset to the
    /// store's standard stock each morning. The sale is paid for at the
    /// counter — the shelf is the store's book, not the player's.
    pub fn add_stock(&mut self, item: ItemId, n: u32) {
        let held = self.stock_of(item);
        self.stock.insert(item, held + n);
    }

    /// The morning delivery: on a new day, every sellable row's shelf is
    /// reset to its base count. Returns whether the day turned over — the
    /// caller writes the file down when it does (D35's rule). A day that
    /// does not move forward (a restart's clock starting over) changes
    /// nothing: the shelves keep what the file remembered.
    pub fn restock(&mut self, day: u32) -> bool {
        if day <= self.restocked_day {
            return false;
        }
        for row in &self.rows {
            if row.stock > 0 {
                self.stock.insert(row.item, row.stock);
            }
        }
        self.restocked_day = day;
        true
    }

    /// The day the shelves were last delivered.
    pub fn restocked_day(&self) -> u32 {
        self.restocked_day
    }

    /// The rows, for the tests and the file.
    pub fn rows(&self) -> &[PriceRow] {
        &self.rows
    }
}

/// One drifted price: the base moved by the day's factor, and never below
/// one coin — a thing that costs nothing is not on the list.
fn drift_price(base: u32, factor: f64) -> u32 {
    ((base as f64 * factor).round() as u32).max(1)
}

/// The store's file: the stock and the delivery day, seed-checked and
/// version-checked, written atomically. The same shape as the board's file
/// and the wire's, for the same reason: a file that belongs to another
/// world, or that this server cannot read, is refused rather than mixed in.
#[derive(Debug)]
pub struct ShopFile {
    path: PathBuf,
    seed: u64,
}

/// The file's shape.
#[derive(Serialize, Deserialize)]
struct ShopSaved {
    seed: u64,
    version: u32,
    stock: Vec<StockEntry>,
    restocked_day: u32,
}

/// One stocked item, as the file holds it.
#[derive(Serialize, Deserialize)]
struct StockEntry {
    item: ItemId,
    count: u32,
}

const SHOP_VERSION: u32 = 1;

impl ShopFile {
    /// Open (or not) the store file for a world of this seed. `Ok(None)`
    /// when the file does not exist yet — the caller seeds the store and
    /// saves. A seed mismatch, a wrong version or a file that is not a
    /// store is an error: refused, never mixed in.
    pub fn open(path: &Path, seed: u64) -> std::io::Result<(Self, Option<Shop>)> {
        if !path.exists() {
            return Ok((
                Self {
                    path: path.to_path_buf(),
                    seed,
                },
                None,
            ));
        }
        let mut bytes = Vec::new();
        std::fs::File::open(path)?.read_to_end(&mut bytes)?;
        let saved: ShopSaved = serde_json::from_slice(&bytes).map_err(|e| {
            std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                format!("{} is not a store file: {e}", path.display()),
            )
        })?;
        if saved.version != SHOP_VERSION {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                format!(
                    "{} is version {}, this server writes {SHOP_VERSION}",
                    path.display(),
                    saved.version
                ),
            ));
        }
        if saved.seed != seed {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                format!(
                    "{} belongs to the world seeded {}, and this server serves {seed}",
                    path.display(),
                    saved.seed
                ),
            ));
        }
        let mut shop = Shop::seeded();
        // The file's stock wins where it speaks; a row the file does not
        // know keeps the seeded shelf (a future row added under a new
        // version starts on its base, not at zero).
        for entry in saved.stock {
            shop.stock.insert(entry.item, entry.count);
        }
        shop.restocked_day = saved.restocked_day;
        Ok((
            Self {
                path: path.to_path_buf(),
                seed,
            },
            Some(shop),
        ))
    }

    /// Save the store. The write is atomic — a temporary file, synced, then
    /// renamed over the old one — so a server that dies mid-write leaves
    /// the last good store, never a half-written one. The caller reports a
    /// trade only if this returns `Ok` (D35's rule).
    pub fn save(&self, shop: &Shop) -> std::io::Result<()> {
        let saved = ShopSaved {
            seed: self.seed,
            version: SHOP_VERSION,
            stock: shop
                .stock
                .iter()
                .map(|(item, count)| StockEntry {
                    item: *item,
                    count: *count,
                })
                .collect(),
            restocked_day: shop.restocked_day(),
        };
        let tmp = self.path.with_extension("json.tmp");
        let mut file = std::fs::File::create(&tmp)?;
        file.write_all(&serde_json::to_vec_pretty(&saved).expect("the store is JSON"))?;
        file.sync_all()?;
        drop(file);
        std::fs::rename(&tmp, &self.path)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(name: &str) -> PathBuf {
        let mut p = std::env::temp_dir();
        p.push(format!(
            "westworld-shop-test-{name}-{}.json",
            std::process::id()
        ));
        let _ = std::fs::remove_file(&p);
        p
    }

    #[test]
    fn the_seeded_list_trades_on_one_side_and_never_loops() {
        let shop = Shop::seeded();
        assert!(!shop.rows().is_empty(), "the store has a price list");
        for row in shop.rows() {
            assert!(
                item_def(row.item).is_some(),
                "row {} is not in the registry",
                row.item
            );
            assert_ne!(
                row.item,
                westworld_core::COIN,
                "the store trades in money itself"
            );
            assert!(row.sell > 0 || row.buy > 0, "a row trades on neither side");
            assert!(
                row.buy == 0 || row.sell == 0 || row.buy <= row.sell,
                "buy {} exceeds sell {} — an arbitrage loop",
                row.buy,
                row.sell
            );
        }
    }

    #[test]
    fn the_drift_is_deterministic_and_in_the_band() {
        let shop = Shop::seeded();
        for day in [1, 2, 3, 40] {
            for row in shop.rows() {
                if let Some(p) = shop.sell_price(day, row.item) {
                    let base = row.sell as f64;
                    assert!(
                        (p as f64) >= (base * PRICE_DRIFT_LO).floor().max(1.0)
                            && (p as f64) <= (base * PRICE_DRIFT_HI).ceil(),
                        "day {day} item {} sold at {p}, outside the band",
                        row.item
                    );
                }
                if let Some(p) = shop.buy_price(day, row.item) {
                    let base = row.buy as f64;
                    assert!(
                        (p as f64) >= (base * PRICE_DRIFT_LO).floor().max(1.0)
                            && (p as f64) <= (base * PRICE_DRIFT_HI).ceil(),
                        "day {day} item {} bought at {p}, outside the band",
                        row.item
                    );
                }
            }
        }
        // The same day and item give the same price on every call.
        let a = shop.sell_price(7, westworld_core::RAW_MEAT);
        let b = shop.sell_price(7, westworld_core::RAW_MEAT);
        assert_eq!(a, b);
    }

    #[test]
    fn prices_move_from_one_day_to_the_next() {
        // The roadmap's own word: prices **move**. Across a day turn, at
        // least one price on the list is not the price it was — a list that
        // never moves is a table, and the table is the part that waits for
        // F2's jobs to give it demand.
        let shop = Shop::seeded();
        let day1: Vec<_> = shop
            .rows()
            .iter()
            .filter_map(|r| shop.sell_price(1, r.item).map(|p| (r.item, p)))
            .collect();
        let day2: Vec<_> = shop
            .rows()
            .iter()
            .filter_map(|r| shop.sell_price(2, r.item).map(|p| (r.item, p)))
            .collect();
        assert!(!day1.is_empty());
        assert_ne!(day1, day2, "no price moved from day 1 to day 2");
        // And the no-arbitrage shape survives the drift every day.
        for day in [1, 2, 3, 99] {
            for row in shop.rows() {
                if row.sell > 0 && row.buy > 0 {
                    assert!(
                        shop.buy_price(day, row.item).unwrap()
                            <= shop.sell_price(day, row.item).unwrap(),
                        "day {day}: the drift opened an arbitrage loop on {}",
                        row.item
                    );
                }
            }
        }
    }

    #[test]
    fn the_shelves_hold_and_the_morning_delivers() {
        let mut shop = Shop::seeded();
        let meat = westworld_core::RAW_MEAT;
        assert_eq!(shop.stock_of(meat), 24);
        assert!(shop.take_stock(meat, 10));
        assert_eq!(shop.stock_of(meat), 14);
        assert!(
            !shop.take_stock(meat, 15),
            "the store sold what it did not hold"
        );
        assert_eq!(shop.stock_of(meat), 14);
        // A sale waits on the shelf; the morning delivery resets the row.
        shop.add_stock(meat, 5);
        assert_eq!(shop.stock_of(meat), 19);
        assert!(shop.restock(2), "day 2 turns the shelves over");
        assert_eq!(
            shop.stock_of(meat),
            24,
            "the delivery did not reset the row"
        );
        assert!(!shop.restock(2), "the same day does not deliver twice");
        // A day that does not move forward (a restart's clock) changes nothing.
        shop.take_stock(meat, 3);
        assert!(!shop.restock(1));
        assert_eq!(shop.stock_of(meat), 21);
        // And a bought-back row keeps its warehouse across deliveries.
        let tin = block_id("tin");
        shop.add_stock(tin, 7);
        shop.restock(3);
        assert_eq!(shop.stock_of(tin), 7, "the delivery emptied the warehouse");
    }

    #[test]
    fn the_file_remembers_the_stock_and_refuses_a_foreign_world() {
        let path = temp("roundtrip");
        let (file, none) = ShopFile::open(&path, 42).expect("opens");
        assert!(none.is_none(), "a new world has no store file");
        let mut shop = Shop::seeded();
        shop.take_stock(westworld_core::RAW_MEAT, 9);
        shop.add_stock(block_id("tin"), 4);
        file.save(&shop).expect("saves");
        let (_, loaded) = ShopFile::open(&path, 42).expect("reopens");
        let loaded = loaded.expect("the file holds a store");
        assert_eq!(loaded.stock_of(westworld_core::RAW_MEAT), 15);
        assert_eq!(loaded.stock_of(block_id("tin")), 4);
        // The delivery day rides in the file too: a restart reads the
        // shelves back as they stood, and knows what day they were
        // delivered on.
        shop.restock(3);
        file.save(&shop).expect("saves again");
        let (_, loaded) = ShopFile::open(&path, 42).expect("reopens");
        let loaded = loaded.expect("the file holds a store");
        assert_eq!(loaded.stock_of(westworld_core::RAW_MEAT), 24);
        assert_eq!(loaded.restocked_day(), 3);
        // A foreign world's file is refused, never mixed in.
        assert!(ShopFile::open(&path, 43).is_err());
        // And a future version is refused.
        let bytes: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        let mut v = bytes;
        v["version"] = serde_json::json!(9);
        std::fs::write(&path, serde_json::to_vec(&v).unwrap()).unwrap();
        assert!(ShopFile::open(&path, 42).is_err());
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn the_published_list_names_every_row() {
        let shop = Shop::seeded();
        let rows = shop.published(1);
        assert_eq!(rows.len(), shop.rows().len());
        for row in &rows {
            let name = row["name"].as_str().expect("a name");
            assert!(items().iter().any(|i| i.name == name));
            assert!(row["sell"].as_u64().is_some());
            assert!(row["stock"].as_u64().is_some());
        }
    }
}
