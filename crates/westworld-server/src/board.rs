//! The board: server-owned postings (Phase 1c, unit 1).
//!
//! `docs/WESTERN-LAYER.md` § 2.3 makes the board the expansion's spine: a
//! train robbery, a bounty hunt, an escort job and a missing cow are
//! otherwise four bespoke systems with four UIs and four triggers — on the
//! board they are the same thing, **a posting**, so a new western feature
//! costs one new posting kind and no new delivery.
//!
//! Three rules live here, and they are the same rules the world file lives
//! by (D35) applied to a different kind of state:
//!
//! - **The server owns the postings.** A client reads the board and asks to
//!   take a posting; it never decides what a posting is or whether it can be
//!   taken (D30/D32). The handlers in `main.rs` measure the reach against
//!   where the *server* says the player is.
//! - **A posting is written down before it is reported as taken.** The file
//!   is saved before the accept answers, so a posting the server cannot
//!   remember is not a posting it granted.
//! - **The file belongs to one world.** It records the seed, and a file
//!   whose seed is not this world's is refused rather than mixed in — the
//!   edit log's rule, for the board's own file.
//!
//! What a posting *says* and what it *offers* is decision #4
//! (`docs/WESTERN-LAYER.md` § 7.3) — Kyle's. The content seeded here is a
//! placeholder in the spec's own six kinds, built so the machinery can be
//! proved; the kinds, the fields and the state machine are the part that
//! ships, and the words are the part that waits for the decision.

use std::io::{Read, Write};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

/// How close a player must be to the board's face to read it or take a
/// posting from it, in blocks. **A proposal**: the board proof measures
/// against it, and like the bench's framing numbers it is a number Kyle can
/// move without moving the machinery.
pub const BOARD_REACH: f32 = 5.0;

/// What a posting is asking for — the spec's own six kinds
/// (`docs/SPEC.md` § 8, Phase 1c). The roster grows by adding a kind; the
/// delivery does not change (WESTERN-LAYER § 2.3).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PostingKind {
    Job,
    Bounty,
    LostHerd,
    Price,
    Notice,
    Rumour,
}

impl PostingKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            PostingKind::Job => "job",
            PostingKind::Bounty => "bounty",
            PostingKind::LostHerd => "lost_herd",
            PostingKind::Price => "price",
            PostingKind::Notice => "notice",
            PostingKind::Rumour => "rumour",
        }
    }
}

/// Where a posting stands in its life.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PostingStatus {
    Open,
    Taken,
    Expired,
}

impl PostingStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            PostingStatus::Open => "open",
            PostingStatus::Taken => "taken",
            PostingStatus::Expired => "expired",
        }
    }
}

/// One posting on the board: a job, a bounty, a lost herd, a price, a
/// notice, a rumour — with an owner, a place, a deadline if it has one, and
/// a reward (WESTERN-LAYER § 2.3).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Posting {
    pub id: u32,
    pub kind: PostingKind,
    pub title: String,
    pub body: String,
    /// Who wants it done — a person, a trade, the town itself.
    pub owner: String,
    /// Where it stands. One town today; the wire (#5) carries postings
    /// between towns, and this is the field that says which.
    pub place: String,
    /// The world day by which the posting must be taken, if it has one.
    /// The clock's day counter never wraps, so a deadline only moves
    /// forward: a posting with deadline *d* is open through day *d* and
    /// expired from day *d+1*.
    pub deadline: Option<u32>,
    /// What it pays. Money is Phase 2's (#11); until then a reward is a
    /// string the server owns, and decision #4 settles what it offers.
    pub reward: String,
    pub status: PostingStatus,
    /// Who took it, and on which day — the server's own records of the
    /// world changing because the server changed it.
    pub taken_by: Option<String>,
    pub taken_day: Option<u32>,
}

impl Posting {
    /// Is this posting still open on `day`? A posting whose deadline has
    /// passed is not: the board's own reading expires it.
    pub fn is_open_on(&self, day: u32) -> bool {
        self.status == PostingStatus::Open && self.deadline.is_none_or(|d| day <= d)
    }

    /// The posting as the page draws it: every field the server owns, and
    /// no field the client decides.
    pub fn json(&self) -> serde_json::Value {
        serde_json::json!({
            "id": self.id,
            "kind": self.kind.as_str(),
            "title": self.title,
            "body": self.body,
            "owner": self.owner,
            "place": self.place,
            "deadline": self.deadline,
            "reward": self.reward,
            "status": self.status.as_str(),
            "taken_by": self.taken_by,
            "taken_day": self.taken_day,
        })
    }
}

/// The town's board: the postings it carries, in the order they were
/// seeded. The server owns it (D30); the file (`BoardFile`) is its memory.
#[derive(Clone, Debug, Default)]
pub struct Board {
    postings: Vec<Posting>,
    next_id: u32,
}

impl Board {
    /// Seed the board with the town's first postings — one of each of the
    /// spec's six kinds, as **placeholder content pending decision #4**
    /// (what a posting says and what it offers is Kyle's). The kinds, the
    /// fields and the state machine are the machinery; the words are the
    /// part that waits.
    pub fn seeded(day: u32) -> Self {
        let mut board = Board::default();
        // One row per seeded posting: kind, title, body, owner, place,
        // deadline, reward.
        type SeedRow = (
            PostingKind,
            &'static str,
            &'static str,
            &'static str,
            &'static str,
            Option<u32>,
            &'static str,
        );
        let seed: [SeedRow; 6] = [
            (
                PostingKind::Notice,
                "The board is up",
                "Readings are nailed here. Take what works.",
                "the town",
                "the town board",
                None,
                "—",
            ),
            (
                PostingKind::Job,
                "Haul planks to the corral",
                "The corral wants its rails mended before the drive. Two days' labour, by hand.",
                "the general store",
                "the town board",
                Some(day + 2),
                "supper and a night's lodging",
            ),
            (
                PostingKind::LostHerd,
                "One red steer, brand unread",
                "Slipped the night coach on the north road. Gentle, answers to no name.",
                "the Bar-X ranch",
                "the town board",
                Some(day + 2),
                "half the find",
            ),
            (
                PostingKind::Bounty,
                "Who shot the water tower's glass?",
                "The tower's tank is cracked and the town is thirsty. Find the hand that did it.",
                "the marshal",
                "the town board",
                Some(day + 3),
                "the town's thanks",
            ),
            (
                PostingKind::Price,
                "Juniper charcoal — two bits a sack",
                "The smithy buys by the sack and sells by the load.",
                "the smithy",
                "the town board",
                None,
                "two bits a sack",
            ),
            (
                PostingKind::Rumour,
                "They say the road north carries strangers now",
                "Said by the saloon's owner, who does not say how he knows.",
                "the saloon",
                "the town board",
                None,
                "—",
            ),
        ];
        for (kind, title, body, owner, place, deadline, reward) in seed {
            board.postings.push(Posting {
                id: board.next_id,
                kind,
                title: title.to_string(),
                body: body.to_string(),
                owner: owner.to_string(),
                place: place.to_string(),
                deadline,
                reward: reward.to_string(),
                status: PostingStatus::Open,
                taken_by: None,
                taken_day: None,
            });
            board.next_id += 1;
        }
        board
    }

    /// Every posting on the board, in order.
    pub fn postings(&self) -> &[Posting] {
        &self.postings
    }

    /// Mark every open posting past its deadline expired. The board's own
    /// reading: a posting that has run out is not taken by anyone, and the
    /// page says so rather than offering a hand it cannot take.
    pub fn expire(&mut self, day: u32) {
        for p in &mut self.postings {
            if p.status == PostingStatus::Open && !p.is_open_on(day) {
                p.status = PostingStatus::Expired;
            }
        }
    }

    /// Take a posting: the world changes because the server changed it.
    /// The caller saves the file before reporting the answer (D35's rule).
    pub fn take(&mut self, id: u32, client: &str, day: u32) -> Result<Posting, String> {
        let p = self
            .postings
            .iter_mut()
            .find(|p| p.id == id)
            .ok_or_else(|| "the board has no such posting".to_string())?;
        match p.status {
            PostingStatus::Taken => {
                return Err(format!(
                    "that posting is already taken{}",
                    p.taken_by
                        .as_deref()
                        .map(|by| format!(" — by {by} on day {}", p.taken_day.unwrap_or(day)))
                        .unwrap_or_default()
                ));
            }
            PostingStatus::Expired => {
                return Err("that posting has run out".to_string());
            }
            PostingStatus::Open => {}
        }
        if let Some(d) = p.deadline {
            if day > d {
                p.status = PostingStatus::Expired;
                return Err("that posting has run out".to_string());
            }
        }
        p.status = PostingStatus::Taken;
        p.taken_by = Some(client.to_string());
        p.taken_day = Some(day);
        Ok(p.clone())
    }

    /// The board as the page draws it: every posting the server owns.
    pub fn published(&self) -> Vec<serde_json::Value> {
        self.postings.iter().map(Posting::json).collect()
    }

    /// Land a posting that arrived by the wire (Phase 1c, unit 2): a new
    /// posting, open, with the place it came from as its `place`. The wire
    /// owns the words and the journey; the board owns the record — and the
    /// caller writes both files down before it reports the landing (D35).
    pub fn land(
        &mut self,
        kind: PostingKind,
        title: &str,
        body: &str,
        owner: &str,
        place: &str,
        reward: &str,
    ) -> Posting {
        let p = Posting {
            id: self.next_id,
            kind,
            title: title.to_string(),
            body: body.to_string(),
            owner: owner.to_string(),
            place: place.to_string(),
            deadline: None,
            reward: reward.to_string(),
            status: PostingStatus::Open,
            taken_by: None,
            taken_day: None,
        };
        self.postings.push(p.clone());
        self.next_id += 1;
        p
    }

    /// How many postings are open, and how many taken — the banner's and
    /// the proof's numbers.
    pub fn counts(&self) -> (usize, usize) {
        let taken = self
            .postings
            .iter()
            .filter(|p| p.status == PostingStatus::Taken)
            .count();
        (self.postings.len().saturating_sub(taken), taken)
    }
}

/// The board's file: `.world/board.json`, the board's memory across
/// restarts (D35's rule, for the board's own state).
///
/// The file records the world's seed and a version, and holds the postings
/// as JSON — a board is a few hundred bytes, and a board an operator can
/// read is worth more than a board packed tight. A torn or foreign file is
/// **refused, never guessed at**: the same rule the edit log lives by.
#[derive(Debug)]
pub struct BoardFile {
    path: PathBuf,
    /// The seed the file was opened with: the save writes back the seed
    /// the open accepted, so a file can never come to hold another world's
    /// board.
    seed: u64,
}

/// The file's shape.
#[derive(Serialize, Deserialize)]
struct BoardSaved {
    seed: u64,
    version: u32,
    postings: Vec<Posting>,
}

const BOARD_VERSION: u32 = 1;

impl BoardFile {
    /// Open (or not) the board file for a world of this seed.
    /// `Ok(None)` when the file does not exist yet — the caller seeds the
    /// board and saves. A seed mismatch, a wrong version or a file that is
    /// not a board is an error: refused, never mixed in.
    pub fn open(path: &Path, seed: u64) -> std::io::Result<(Self, Option<Board>)> {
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
        let saved: BoardSaved = serde_json::from_slice(&bytes).map_err(|e| {
            std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                format!("{} is not a board file: {e}", path.display()),
            )
        })?;
        if saved.version != BOARD_VERSION {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                format!(
                    "{} is version {}, this server writes {BOARD_VERSION}",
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
            Some(Board {
                next_id: saved.postings.iter().map(|p| p.id + 1).max().unwrap_or(1),
                postings: saved.postings,
            }),
        ))
    }

    /// Save the board. The write is atomic — a temporary file, synced, then
    /// renamed over the old one — so a server that dies mid-write leaves
    /// the last good board, never a half-written one. The caller reports a
    /// posting as taken only if this returns `Ok` (D35's rule).
    pub fn save(&self, board: &Board) -> std::io::Result<()> {
        let saved = BoardSaved {
            seed: self.seed,
            version: BOARD_VERSION,
            postings: board.postings.clone(),
        };
        let tmp = self.path.with_extension("json.tmp");
        let mut file = std::fs::File::create(&tmp)?;
        file.write_all(&serde_json::to_vec_pretty(&saved).expect("the board is JSON"))?;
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
        let dir =
            std::env::temp_dir().join(format!("westworld-board-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("a temp directory");
        dir.join("board.json")
    }

    #[test]
    fn the_seed_is_deterministic_and_covers_the_six_kinds() {
        let a = Board::seeded(1);
        let b = Board::seeded(1);
        assert_eq!(a.published(), b.published());
        let kinds: Vec<&str> = a.postings().iter().map(|p| p.kind.as_str()).collect();
        let mut sorted = kinds.clone();
        sorted.sort_unstable();
        sorted.dedup();
        assert_eq!(sorted.len(), 6, "one posting of each kind: {kinds:?}");
        // Every posting carries the fields the spec names: owner, place,
        // reward — and a deadline only where it has one.
        for p in a.postings() {
            assert!(!p.owner.is_empty() && !p.place.is_empty() && !p.reward.is_empty());
            assert_eq!(p.status, PostingStatus::Open);
        }
    }

    #[test]
    fn taking_a_posting_changes_the_world_and_says_who_took_it() {
        let mut board = Board::seeded(1);
        let id = board.postings()[0].id;
        let taken = board.take(id, "c1", 1).expect("the posting is open");
        assert_eq!(taken.status, PostingStatus::Taken);
        assert_eq!(taken.taken_by.as_deref(), Some("c1"));
        assert_eq!(taken.taken_day, Some(1));
        // And the board remembers: a second hand is told it is taken.
        let err = board.take(id, "c2", 1).expect_err("already taken");
        assert!(err.contains("already taken"), "{err}");
        assert!(err.contains("c1"), "the refusal names who took it: {err}");
    }

    #[test]
    fn a_posting_past_its_deadline_runs_out() {
        let mut board = Board::seeded(1);
        // The job's deadline is day 3 (seeded on day 1, +2).
        let job_id = board
            .postings()
            .iter()
            .find(|p| p.kind == PostingKind::Job)
            .expect("the job is seeded")
            .id;
        let open_on = |board: &Board, day: u32| {
            board
                .postings()
                .iter()
                .find(|p| p.id == job_id)
                .expect("the job")
                .is_open_on(day)
        };
        assert!(open_on(&board, 3));
        assert!(!open_on(&board, 4));
        // The board's own reading expires it on the read.
        board.expire(4);
        let expired = board
            .postings()
            .iter()
            .find(|p| p.id == job_id)
            .expect("the job")
            .status;
        assert_eq!(expired, PostingStatus::Expired);
        let err = board.take(job_id, "c1", 4).expect_err("run out");
        assert!(err.contains("run out"), "{err}");
    }

    #[test]
    fn an_unknown_posting_is_refused_by_name() {
        let mut board = Board::seeded(1);
        let err = board.take(999, "c1", 1).expect_err("no such posting");
        assert!(err.contains("no such posting"), "{err}");
    }

    #[test]
    fn the_file_round_trips_the_board() {
        let path = temp("roundtrip");
        let _ = std::fs::remove_file(&path);
        let (file, none) = BoardFile::open(&path, westworld_core::DEFAULT_SEED).expect("opens");
        assert!(none.is_none(), "a new file holds no board");
        let mut board = Board::seeded(1);
        board.take(board.postings()[0].id, "c1", 1).expect("takes");
        file.save(&board).expect("saves");
        let (_, loaded) = BoardFile::open(&path, westworld_core::DEFAULT_SEED).expect("reopens");
        assert_eq!(
            loaded.expect("the board is there").published(),
            board.published()
        );
    }

    #[test]
    fn another_worlds_file_is_refused_rather_than_mixed_in() {
        let path = temp("seed");
        let _ = std::fs::remove_file(&path);
        let (file, _) = BoardFile::open(&path, 7).expect("opens");
        file.save(&Board::seeded(1)).expect("saves");
        let err = BoardFile::open(&path, 8).expect_err("the other seed is refused");
        assert!(err.to_string().contains("seeded 7"), "{err}");
    }

    #[test]
    fn a_file_that_is_not_a_board_is_refused() {
        let path = temp("junk");
        std::fs::write(&path, b"this is not a board").expect("writes");
        assert!(BoardFile::open(&path, westworld_core::DEFAULT_SEED).is_err());
    }

    #[test]
    fn a_future_version_is_refused() {
        let path = temp("version");
        let _ = std::fs::remove_file(&path);
        let (file, _) = BoardFile::open(&path, westworld_core::DEFAULT_SEED).expect("opens");
        file.save(&Board::seeded(1)).expect("saves");
        let mut bytes: serde_json::Value =
            serde_json::from_slice(&std::fs::read(&path).expect("reads")).expect("parses");
        bytes["version"] = serde_json::json!(9);
        std::fs::write(&path, serde_json::to_vec(&bytes).expect("writes")).expect("writes");
        let err = BoardFile::open(&path, westworld_core::DEFAULT_SEED).expect_err("refused");
        assert!(err.to_string().contains("version 9"), "{err}");
    }

    #[test]
    fn the_save_leaves_no_temporary_behind() {
        let path = temp("tmp");
        let _ = std::fs::remove_file(&path);
        let (file, _) = BoardFile::open(&path, westworld_core::DEFAULT_SEED).expect("opens");
        file.save(&Board::seeded(1)).expect("saves");
        assert!(path.exists());
        assert!(!path.with_extension("json.tmp").exists());
    }
}
