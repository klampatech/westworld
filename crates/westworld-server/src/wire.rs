//! The wire: server-owned traffic between the town and the far end of the
//! telegraph line (Phase 1c, unit 2).
//!
//! `docs/WESTERN-LAYER.md` § 2.3 gives the telegraph a job: it carries
//! postings and state between towns. Prices move, rumours travel, the law's
//! attention moves — and a rumour travels at the speed of the wire, which
//! is slower than a horse and faster than a man on foot.
//!
//! The rules are the board's rules (D35 applied to the wire's own state):
//!
//! - **The server owns the traffic.** A message is sent by the world, not
//!   by a client; it lands on the board when the *server's* clock says its
//!   time has come, and the board read is where it lands — the board's own
//!   reading, the way an expired posting expires on a read.
//! - **A landing is written down before it is reported.** The wire's file
//!   and the board's file are both saved before the read answers, so a
//!   message the server cannot remember has not landed — and a restart
//!   never posts it twice.
//! - **The file belongs to one world.** It records the seed, and a file
//!   whose seed is not this world's is refused rather than mixed in.
//!
//! One town today: the poles run out of the town's west boardwalk (two of
//! them stand outside the town, `town.rs`) and the line ends at **the
//! railhead** — the town's name for anywhere else. Decision #8 names the
//! towns and their relations; when there are more, the wire is the machinery
//! that carries between them and no new delivery is needed. How the wire's
//! traffic is *seen* — clacking poles, a message at the office — is
//! decision #5, Kyle's; a landed posting on the board is diegetic
//! visibility and needs no new UI. What the seeded messages *say* is
//! decision #4, also Kyle's: the content here is a placeholder in the spec's
//! own kinds, built so the machinery can be proved.

use std::io::{Read, Write};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::board::{Board, PostingKind};

/// How long a message takes to cross the wire, in hours of the day. A
/// **proposal**: like `BOARD_REACH` and the bench's framing numbers, it is a
/// number Kyle can move without moving the machinery. At the default day
/// length (1440 real seconds) an hour is 60 real seconds, so a message the
/// wire takes at noon reads on the town's board by six — slower than a
/// horse, faster than a man on foot, in the only currency the world has:
/// the day.
pub const WIRE_TRAVEL_HOURS: f32 = 6.0;

/// The far end of the wire. One town today; the railhead is the town's name
/// for anywhere else, and the field a second town's traffic will carry when
/// there is a second town (decision #8).
pub const RAILHEAD: &str = "the railhead";

/// One message on the wire: a posting in flight, with the times that own
/// its journey. Absolute hours (`day * 24 + hour`) because the clock's day
/// counter never wraps, so an arrival is a number that only moves forward.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WireMessage {
    pub id: u32,
    pub kind: PostingKind,
    pub title: String,
    pub body: String,
    /// Who sent it — a trade, a freight, a town.
    pub owner: String,
    /// Where it came from. The landed posting carries this as its `place`,
    /// so the card says where the words stood before they stood here.
    pub origin: String,
    pub reward: String,
    /// When the wire took it, in absolute hours of the day.
    pub sent_abs: f32,
    /// When it lands: `sent_abs + WIRE_TRAVEL_HOURS`.
    pub arrive_abs: f32,
    /// Whether it has landed. A message lands once; the file remembers, so
    /// a restart never posts it twice.
    pub delivered: bool,
}

/// The wire's traffic: every message it has taken, in the order it took
/// them. The server owns it (D30); the file (`WireFile`) is its memory.
#[derive(Clone, Debug, Default)]
pub struct Wire {
    messages: Vec<WireMessage>,
    next_id: u32,
}

impl Wire {
    /// Seed the wire with the traffic it picks up when the world opens —
    /// **placeholder content pending decision #4**, like the board's own
    /// seed: a price that has moved and a rumour that is travelling. Sent
    /// now, both land `WIRE_TRAVEL_HOURS` later.
    pub fn seeded(sent_abs: f32) -> Self {
        let mut wire = Wire::default();
        wire.take(
            PostingKind::Price,
            "Juniper charcoal — three bits a sack",
            "Up from two bits: the railhead's trade pays in scrip, and the smithy's price follows the rail.",
            "the railhead trade",
            RAILHEAD,
        );
        wire.take(
            PostingKind::Rumour,
            "A stranger paid his bar tab in railway scrip",
            "Said by the morning freight's conductor, who will say no more than that.",
            "the morning freight",
            RAILHEAD,
        );
        let arrive = sent_abs + WIRE_TRAVEL_HOURS;
        for m in &mut wire.messages {
            m.sent_abs = sent_abs;
            m.arrive_abs = arrive;
        }
        wire
    }

    /// Take a message onto the wire. Its times are set by the caller, which
    /// owns the clock.
    pub fn take(
        &mut self,
        kind: PostingKind,
        title: &str,
        body: &str,
        owner: &str,
        origin: &str,
    ) -> &WireMessage {
        self.messages.push(WireMessage {
            id: self.next_id,
            kind,
            title: title.to_string(),
            body: body.to_string(),
            owner: owner.to_string(),
            origin: origin.to_string(),
            reward: "—".to_string(),
            sent_abs: 0.0,
            arrive_abs: 0.0,
            delivered: false,
        });
        self.next_id += 1;
        self.messages.last().expect("just pushed")
    }

    /// Land every message whose time has come onto the board. Returns how
    /// many landed. The caller writes both files down before it reports
    /// anything (D35's rule).
    pub fn deliver(&mut self, now_abs: f32, board: &mut Board) -> usize {
        let mut landed = 0;
        for m in &mut self.messages {
            if !m.delivered && now_abs >= m.arrive_abs {
                m.delivered = true;
                board.land(m.kind, &m.title, &m.body, &m.owner, &m.origin, &m.reward);
                landed += 1;
            }
        }
        landed
    }

    /// Every message the wire has taken, in order.
    pub fn messages(&self) -> &[WireMessage] {
        &self.messages
    }

    /// Replace the wire's messages — the file's memory, read back on start.
    pub fn restore(&mut self, messages: Vec<WireMessage>) {
        self.next_id = messages.iter().map(|m| m.id + 1).max().unwrap_or(0);
        self.messages = messages;
    }

    /// How many messages have not landed yet — the proof's and the banner's
    /// number.
    pub fn in_flight(&self) -> usize {
        self.messages.iter().filter(|m| !m.delivered).count()
    }
}

/// The wire's file: the same shape as the board's — seed, version, the
/// records as JSON — and the same refusals. A torn or foreign file is
/// **refused, never guessed at**.
#[derive(Debug)]
pub struct WireFile {
    path: PathBuf,
    /// The seed the file was opened with: the save writes back the seed the
    /// open accepted, so a file can never come to hold another world's wire.
    seed: u64,
}

/// The file's shape.
#[derive(Serialize, Deserialize)]
struct WireSaved {
    seed: u64,
    version: u32,
    messages: Vec<WireMessage>,
}

const WIRE_VERSION: u32 = 1;

impl WireFile {
    /// Open (or not) the wire file for a world of this seed.
    /// `Ok(None)` when the file does not exist yet — the caller seeds the
    /// wire and saves. A seed mismatch, a wrong version or a file that is
    /// not a wire is an error: refused, never mixed in.
    pub fn open(path: &Path, seed: u64) -> std::io::Result<(Self, Option<Vec<WireMessage>>)> {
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
        let saved: WireSaved = serde_json::from_slice(&bytes).map_err(|e| {
            std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                format!("{} is not a wire file: {e}", path.display()),
            )
        })?;
        if saved.version != WIRE_VERSION {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                format!(
                    "{} is version {}, this server writes {WIRE_VERSION}",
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
        Ok((
            Self {
                path: path.to_path_buf(),
                seed,
            },
            Some(saved.messages),
        ))
    }

    /// Save the wire. Atomic — a temporary file, synced, then renamed over
    /// the old one — so a server that dies mid-write leaves the last good
    /// wire, never a half-written one. The caller reports a landing only if
    /// this returns `Ok` (D35's rule).
    pub fn save(&self, wire: &Wire) -> std::io::Result<()> {
        let saved = WireSaved {
            seed: self.seed,
            version: WIRE_VERSION,
            messages: wire.messages.clone(),
        };
        let tmp = self.path.with_extension("json.tmp");
        let mut file = std::fs::File::create(&tmp)?;
        file.write_all(&serde_json::to_vec_pretty(&saved).expect("the wire is JSON"))?;
        file.sync_all()?;
        drop(file);
        std::fs::rename(&tmp, &self.path)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::{Board, PostingStatus};

    fn temp(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("westworld-wire-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("a temp directory");
        dir.join("wire.json")
    }

    #[test]
    fn the_seed_is_deterministic_and_travels() {
        let a = Wire::seeded(11.0);
        let b = Wire::seeded(11.0);
        assert_eq!(a.messages, b.messages);
        assert_eq!(a.messages.len(), 2, "a price and a rumour: state and word");
        assert_eq!(a.in_flight(), 2, "nothing has landed at noon");
        for m in &a.messages {
            assert_eq!(m.sent_abs, 11.0);
            assert_eq!(m.arrive_abs, 11.0 + WIRE_TRAVEL_HOURS);
            assert_eq!(m.origin, RAILHEAD, "the card says where it came from");
        }
        assert_eq!(a.messages[0].kind, PostingKind::Price);
        assert_eq!(a.messages[1].kind, PostingKind::Rumour);
    }

    #[test]
    fn nothing_lands_before_its_time() {
        let mut wire = Wire::seeded(11.0);
        let mut board = Board::default();
        assert_eq!(wire.deliver(11.0 + WIRE_TRAVEL_HOURS - 0.01, &mut board), 0);
        assert!(board.postings().is_empty(), "the wire is not early");
        assert_eq!(wire.in_flight(), 2);
    }

    #[test]
    fn a_message_lands_at_its_time_and_once() {
        let mut wire = Wire::seeded(11.0);
        let mut board = Board::default();
        assert_eq!(wire.deliver(11.0 + WIRE_TRAVEL_HOURS, &mut board), 2);
        assert_eq!(board.postings().len(), 2);
        // The price moved: three bits, up from the board's own two.
        let p = &board.postings()[0];
        assert_eq!(p.kind, PostingKind::Price);
        assert_eq!(p.place, RAILHEAD);
        assert_eq!(p.status, PostingStatus::Open);
        assert_eq!(p.deadline, None, "a price does not run out");
        assert_eq!(wire.in_flight(), 0);
        // And once: a second reading lands nothing again.
        assert_eq!(wire.deliver(30.0, &mut board), 0);
        assert_eq!(board.postings().len(), 2, "the rumour is not posted twice");
    }

    #[test]
    fn the_file_remembers_and_refuses_a_foreign_world() {
        let path = temp("file");
        let mut wire = Wire::seeded(11.0);
        let mut board = Board::default();
        // The wire is written down before it lands: an early save holds the
        // journey, not the arrival.
        assert_eq!(wire.deliver(16.99, &mut board), 0, "the wire is not early");
        let file = WireFile {
            path: path.clone(),
            seed: 42,
        };
        file.save(&wire).expect("the wire is written down");
        let (_opened, loaded) = WireFile::open(&path, 42).expect("the same world reads it");
        let loaded = loaded.expect("the file exists now");
        assert_eq!(loaded.len(), 2);
        assert!(
            loaded.iter().all(|m| !m.delivered),
            "the journey survived, not an arrival"
        );
        // Then the time comes: both land, and both are written down.
        assert_eq!(wire.deliver(17.0, &mut board), 2);
        assert_eq!(board.postings().len(), 2);
        file.save(&wire).expect("the landing is written down");
        let (_opened2, loaded2) = WireFile::open(&path, 42).expect("the same world reads it");
        let loaded2 = loaded2.expect("the file exists now");
        assert!(loaded2.iter().all(|m| m.delivered), "the landing survived");
        // A restart never posts a landing twice: the delivered flag is the
        // wire's memory, and the board's file holds the postings.
        let mut wire2 = Wire::default();
        wire2.restore(loaded2);
        let mut board2 = Board::default();
        assert_eq!(wire2.deliver(30.0, &mut board2), 0);
        assert!(board2.postings().is_empty());
        // And a foreign world is refused, never mixed in.
        let err = WireFile::open(&path, 43).expect_err("a stranger's seed");
        assert!(err.to_string().contains("seeded 42"), "{err}");
        let _ = std::fs::remove_file(&path);
    }
}
