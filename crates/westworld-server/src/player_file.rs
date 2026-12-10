//! The player file: purses and goods that survive the server (Phase 2, F1).
//!
//! The pack is a server-owned fact (D30), and the roadmap's F1 says the
//! purse must survive a server restart. The pack itself lives in the
//! session, and a session lives as long as its client; what outlives both
//! is this file — `.world/players.json` — the server's own book of who
//! carries what.
//!
//! A player is named by the id their browser keeps (localStorage): the id
//! is a bearer token in the same shape as the client id the server hands
//! out — unguessable, and worth exactly what the game's lack of accounts
//! makes it worth. When accounts arrive (F26's sessions), this file is
//! where the purse hangs, and the bearer changes from a browser's memory
//! to a credential. Until then the rule holds: **the server owns the book**
//! — a client asks to be known by an id, and the file says what that id
//! carries; the client never writes a line of it.
//!
//! The file lives by the same rules as the board's and the wire's (D35):
//! seed-checked, version-checked, atomic, written down before the trade is
//! reported. A torn or foreign file is refused, never guessed at.

use std::collections::HashMap;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use westworld_core::ItemId;

use crate::inventory::Inventory;

/// The longest a player id may be, in characters: long enough for a
/// browser's random token, short enough that a typo is a typo and not a
/// flood. Ids are `[A-Za-z0-9_-]` and nothing else — the id is a JSON key
/// and a log line, and neither should ever have to escape anything.
pub const PLAYER_ID_MAX: usize = 64;

/// Is this a player id the server will keep? The shape is the server's:
/// printable, unambiguous, and of a length a human can read back.
pub fn valid_player_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= PLAYER_ID_MAX
        && id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
}

/// The book of players: id in, pack out.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PlayerBook {
    players: HashMap<String, Inventory>,
}

impl PlayerBook {
    pub fn new() -> Self {
        Self::default()
    }

    /// The pack a player id carries, if the book knows them.
    pub fn get(&self, id: &str) -> Option<&Inventory> {
        self.players.get(id)
    }

    /// Remember a player's pack. The book is the server's record: a pack
    /// goes in when the server changes it, and comes out when the server
    /// needs it again (a rejoin, a restart).
    pub fn put(&mut self, id: String, pack: Inventory) {
        self.players.insert(id, pack);
    }

    /// How many players the book holds.
    pub fn len(&self) -> usize {
        self.players.len()
    }
}

/// The file records the world's seed and a version, and holds the books as
/// JSON — a purse is a few numbers, and a file an operator can read is
/// worth more than a file packed tight. A torn or foreign file is
/// **refused, never guessed at**: the same rule the edit log lives by.
#[derive(Debug)]
pub struct PlayerFile {
    path: PathBuf,
    /// The seed the file was opened with: the save writes back the seed the
    /// open accepted, so a file can never come to hold another world's
    /// players.
    seed: u64,
}

/// The file's shape.
#[derive(Serialize, Deserialize)]
struct PlayerSaved {
    seed: u64,
    version: u32,
    players: Vec<PlayerSavedEntry>,
}

/// One player, as the file holds them.
#[derive(Serialize, Deserialize)]
struct PlayerSavedEntry {
    id: String,
    pack: Vec<PackEntry>,
}

/// One item count, as the file holds them.
#[derive(Serialize, Deserialize)]
struct PackEntry {
    item: ItemId,
    count: u32,
}

const PLAYER_VERSION: u32 = 1;

impl PlayerFile {
    /// Open (or not) the player file for a world of this seed. `Ok(None)`
    /// when the file does not exist yet — the book starts empty. A seed
    /// mismatch, a wrong version or a file that is not a player book is an
    /// error: refused, never mixed in.
    pub fn open(path: &Path, seed: u64) -> std::io::Result<(Self, Option<PlayerBook>)> {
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
        let saved: PlayerSaved = serde_json::from_slice(&bytes).map_err(|e| {
            std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                format!("{} is not a player file: {e}", path.display()),
            )
        })?;
        if saved.version != PLAYER_VERSION {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                format!(
                    "{} is version {}, this server writes {PLAYER_VERSION}",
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
        let mut book = PlayerBook::new();
        for player in saved.players {
            if !valid_player_id(&player.id) {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::InvalidData,
                    format!(
                        "{} holds a player id the server would not keep: {:?}",
                        path.display(),
                        player.id
                    ),
                ));
            }
            let counts: HashMap<ItemId, u32> =
                player.pack.into_iter().map(|e| (e.item, e.count)).collect();
            book.put(player.id, Inventory::with_counts(counts));
        }
        Ok((
            Self {
                path: path.to_path_buf(),
                seed,
            },
            Some(book),
        ))
    }

    /// Save the book. The write is atomic — a temporary file, synced, then
    /// renamed over the old one — so a server that dies mid-write leaves
    /// the last good book, never a half-written one. The caller reports a
    /// trade only if this returns `Ok` (D35's rule).
    pub fn save(&self, book: &PlayerBook) -> std::io::Result<()> {
        let mut players: Vec<PlayerSavedEntry> = book
            .players
            .iter()
            .map(|(id, pack)| PlayerSavedEntry {
                id: id.clone(),
                pack: pack
                    .counts()
                    .into_iter()
                    .map(|(item, count)| PackEntry { item, count })
                    .collect(),
            })
            .collect();
        // A sorted book: the same state writes the same bytes, so a restart
        // that changes nothing leaves the file byte-identical.
        players.sort_by(|a, b| a.id.cmp(&b.id));
        let saved = PlayerSaved {
            seed: self.seed,
            version: PLAYER_VERSION,
            players,
        };
        let tmp = self.path.with_extension("json.tmp");
        let mut file = std::fs::File::create(&tmp)?;
        file.write_all(&serde_json::to_vec_pretty(&saved).expect("the book is JSON"))?;
        file.sync_all()?;
        drop(file);
        std::fs::rename(&tmp, &self.path)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use westworld_core::{block_id, COIN, RAW_MEAT};

    fn temp(name: &str) -> PathBuf {
        let mut p = std::env::temp_dir();
        p.push(format!(
            "westworld-player-test-{name}-{}.json",
            std::process::id()
        ));
        let _ = std::fs::remove_file(&p);
        p
    }

    #[test]
    fn an_id_is_a_token_and_nothing_else() {
        assert!(valid_player_id("aB3-_x"));
        assert!(valid_player_id(&"z".repeat(PLAYER_ID_MAX)));
        assert!(!valid_player_id(""));
        assert!(!valid_player_id(&"z".repeat(PLAYER_ID_MAX + 1)));
        assert!(!valid_player_id("has space"));
        assert!(!valid_player_id("../escape"));
        assert!(!valid_player_id("ünïcode"));
    }

    #[test]
    fn the_book_remembers_and_comes_back() {
        let path = temp("roundtrip");
        let (file, none) = PlayerFile::open(&path, 7).expect("opens");
        assert!(none.is_none(), "a new world has no player file");
        let mut book = PlayerBook::new();
        let mut pack = Inventory::new();
        pack.add(RAW_MEAT, 3).unwrap();
        pack.add(block_id("plank"), 8).unwrap();
        pack.add(COIN, 10).unwrap();
        book.put("player-one".into(), pack);
        file.save(&book).expect("saves");
        let (_, loaded) = PlayerFile::open(&path, 7).expect("reopens");
        let loaded = loaded.expect("the file holds a book");
        assert_eq!(loaded.len(), 1);
        let back = loaded.get("player-one").expect("the player is known");
        assert_eq!(back.count(RAW_MEAT), 3);
        assert_eq!(back.count(block_id("plank")), 8);
        assert_eq!(back.count(COIN), 10);
        // A foreign world's file is refused, never mixed in.
        assert!(PlayerFile::open(&path, 8).is_err());
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn a_future_version_is_refused() {
        let path = temp("version");
        let (file, _) = PlayerFile::open(&path, 7).expect("opens");
        file.save(&PlayerBook::new()).expect("saves");
        let mut v: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        v["version"] = serde_json::json!(9);
        std::fs::write(&path, serde_json::to_vec(&v).unwrap()).unwrap();
        assert!(PlayerFile::open(&path, 7).is_err());
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn the_same_book_writes_the_same_bytes() {
        // A restart that changes nothing leaves the file byte-identical:
        // the book sorts by id, so the write is a function of the state.
        let path = temp("stable");
        let (file, _) = PlayerFile::open(&path, 7).expect("opens");
        let mut book = PlayerBook::new();
        let mut a = Inventory::new();
        a.add(COIN, 5).unwrap();
        let mut b = Inventory::new();
        b.add(RAW_MEAT, 1).unwrap();
        book.put("zzz".into(), b);
        book.put("aaa".into(), a);
        file.save(&book).expect("saves");
        let first = std::fs::read(&path).unwrap();
        file.save(&book).expect("saves again");
        let second = std::fs::read(&path).unwrap();
        assert_eq!(first, second);
        let _ = std::fs::remove_file(&path);
    }
}
