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
use westworld_core::{item_def, ItemId};
use westworld_world::town;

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
    /// A job whose objective is met and whose pay is in the taker's purse
    /// (Phase 2, F2). It leaves the open board — the stamp is the board's
    /// own record of the world changing, the way a taken stamp is.
    Completed,
}

impl PostingStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            PostingStatus::Open => "open",
            PostingStatus::Taken => "taken",
            PostingStatus::Expired => "expired",
            PostingStatus::Completed => "completed",
        }
    }
}

/// What a job asks for (Phase 2, F2): the objective kinds are where the
/// economy's demand comes from — a bounty asking for hides is F3, a lost
/// herd is F8 — so **a new kind is a new entry here and a new match arm at
/// the server's progress check, not new code elsewhere**. The roadmap's own
/// note, built as the seam it asks for.
///
/// - `Kill`: the body's swing landed on an animal of this kind (the herd's
///   ox today; F17's predators will be other kinds).
/// - `Deliver`: the item was sold to the store while the job was active —
///   the store is the town's counter, and a delivery is a hand-in that
///   already moves money (F1's own machinery, carrying F2's objective).
/// - `Reach`: the body stood within `radius` blocks of the place's own
///   point. The server measures against where *it* says the player is (D32).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Objective {
    Kill {
        animal: String,
        count: u32,
    },
    Deliver {
        item: ItemId,
        count: u32,
    },
    Reach {
        place: String,
        x: f32,
        z: f32,
        radius: f32,
    },
}

impl Objective {
    /// How many the objective asks for.
    pub fn count(&self) -> u32 {
        match self {
            Objective::Kill { count, .. } => *count,
            Objective::Deliver { count, .. } => *count,
            Objective::Reach { .. } => 1,
        }
    }

    /// The objective as the page draws it: the kind and the fields the
    /// progress line needs, every name resolved from the server's own
    /// registry (D24) — a name the client cannot look up is a number the
    /// client cannot use.
    pub fn as_json(&self) -> serde_json::Value {
        match self {
            Objective::Kill { animal, count } => serde_json::json!({
                "kind": "kill", "animal": animal, "count": count,
            }),
            Objective::Deliver { item, count } => serde_json::json!({
                "kind": "deliver",
                "item": item,
                "item_name": item_def(*item).map(|d| d.name.as_str()).unwrap_or("?"),
                "count": count,
            }),
            Objective::Reach {
                place,
                x,
                z,
                radius,
            } => serde_json::json!({
                "kind": "reach", "place": place, "x": x, "z": z, "radius": radius,
            }),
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
    /// What the job asks for, if it is a job with an objective (Phase 2,
    /// F2). `None` for the notice, the price and the rumour: a posting
    /// that says something is not a posting that asks for something.
    #[serde(default)]
    pub objective: Option<Objective>,
    /// What the job pays in coins when it is done, if it pays at all
    /// (Phase 2, F2). The `reward` string is the voice; this is the money.
    #[serde(default)]
    pub pay: Option<u32>,
    /// How far the taker has got (Phase 2, F2): kills landed, items
    /// delivered, or 0 on the way to a place. The server owns the count —
    /// the client draws it and decides nothing.
    #[serde(default)]
    pub progress: u32,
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
            // The job's own fields (Phase 2, F2): what it asks for, what
            // it pays, and how far the taker has got. Every field the page
            // draws is the server's; the client decides nothing.
            "objective": self.objective.as_ref().map(Objective::as_json),
            "pay": self.pay,
            "progress": self.progress,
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
    /// spec's six kinds, and **three jobs, one per objective kind** (Phase
    /// 2, F2): the job is the game loop's menu — read the board, take a
    /// job, do the thing, get paid, spend it at the store. The kinds, the
    /// fields and the state machine are the machinery; the words and the
    /// reward table are **decision #4's default voice, shipped with the
    /// question in the handoff** — Kyle's numbers to move, not withheld
    /// for.
    pub fn seeded(day: u32) -> Self {
        let mut board = Board::default();
        // One row per seeded posting: kind, title, body, owner, place,
        // deadline, reward, objective, pay.
        type SeedRow = (
            PostingKind,
            &'static str,
            &'static str,
            &'static str,
            &'static str,
            Option<u32>,
            &'static str,
            Option<Objective>,
            Option<u32>,
        );
        let seed: [SeedRow; 8] = [
            (
                PostingKind::Notice,
                "The board is up",
                "Readings are nailed here. Take what works.",
                "the town",
                "the town board",
                None,
                "—",
                None,
                None,
            ),
            (
                PostingKind::Job,
                "The Bar-X wants two head",
                "Our oxen broke the north fence and scattered down the road. Bring back two — the ranch pays for the trouble, and the meat is yours.",
                "the Bar-X ranch",
                "the town board",
                Some(day + 3),
                "20 coins",
                Some(Objective::Kill {
                    animal: crate::animals::HERD_KIND.to_string(),
                    count: 2,
                }),
                Some(20),
            ),
            (
                PostingKind::Job,
                "The smokehouse wants two sides",
                "The winter store is thin. Two sides of raw meat to the smokehouse — the store pays its own price, and the job pays a job's wage on top.",
                "the general store",
                "the town board",
                Some(day + 2),
                "16 coins",
                Some(Objective::Deliver {
                    item: westworld_core::RAW_MEAT,
                    count: 2,
                }),
                Some(16),
            ),
            (
                PostingKind::Job,
                "The tower's tank wants eyes",
                "The hail cracked the tank and the town drinks what it can. Ride to the water tower, look her over, and tell the marshal what you saw.",
                "the marshal",
                "the town board",
                Some(day + 2),
                "10 coins",
                Some(Objective::Reach {
                    place: "the water tower".to_string(),
                    x: town::TOWER_CENTER[0],
                    z: town::TOWER_CENTER[1],
                    // A proposal, the drink's own reach's shape of number:
                    // close enough to look up at the tank, measured against
                    // where the server says the rider is (D32).
                    radius: 4.0,
                }),
                Some(10),
            ),
            (
                PostingKind::LostHerd,
                "One red steer, brand unread",
                "Slipped the night coach on the north road. Gentle, answers to no name.",
                "the Bar-X ranch",
                "the town board",
                Some(day + 2),
                "half the find",
                None,
                None,
            ),
            (
                PostingKind::Bounty,
                "Who shot the water tower's glass?",
                "The tower's tank is cracked and the town is thirsty. Find the hand that did it.",
                "the marshal",
                "the town board",
                Some(day + 3),
                "the town's thanks",
                None,
                None,
            ),
            (
                PostingKind::Price,
                "Juniper charcoal — two bits a sack",
                "The smithy buys by the sack and sells by the load.",
                "the smithy",
                "the town board",
                None,
                "two bits a sack",
                None,
                None,
            ),
            (
                PostingKind::Rumour,
                "They say the road north carries strangers now",
                "Said by the saloon's owner, who does not say how he knows.",
                "the saloon",
                "the town board",
                None,
                "—",
                None,
                None,
            ),
        ];
        for (kind, title, body, owner, place, deadline, reward, objective, pay) in seed {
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
                objective,
                pay,
                progress: 0,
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
        let idx = self
            .postings
            .iter()
            .position(|p| p.id == id)
            .ok_or_else(|| "the board has no such posting".to_string())?;
        let p = &self.postings[idx];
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
            PostingStatus::Completed => {
                return Err("that job is done and paid".to_string());
            }
            PostingStatus::Open => {}
        }
        if let Some(d) = p.deadline {
            if day > d {
                // The posting's own reading expires it, the way the board's
                // read does — and the file is the caller's to save.
                self.postings[idx].status = PostingStatus::Expired;
                return Err("that posting has run out".to_string());
            }
        }
        // One job at a time (Phase 2, F2's proposal): a taker already
        // working an objective job is refused **by name** — the board is the
        // contract system, and a contract system with no limit is a wish
        // list. The notices and the prices are not jobs; they do not block
        // a job, and a job does not block them.
        if p.objective.is_some() {
            if let Some(active) = self.postings.iter().find(|q| {
                q.id != id
                    && q.status == PostingStatus::Taken
                    && q.objective.is_some()
                    && q.taken_by.as_deref() == Some(client)
            }) {
                return Err(format!(
                    "you are already working \"{}\" for {}",
                    active.title, active.owner
                ));
            }
        }
        // Every check passed: the world changes because the server changed
        // it. The caller saves the file before reporting (D35's rule).
        let p = &mut self.postings[idx];
        p.status = PostingStatus::Taken;
        p.taken_by = Some(client.to_string());
        p.taken_day = Some(day);
        p.progress = 0;
        Ok(p.clone())
    }

    /// Note a kill the server just witnessed (Phase 2, F2): `n` toward the
    /// taker's kill objective for that animal, if they hold one. The caller
    /// writes the board file down before it reports (D35's rule). Returns
    /// whether a job answered the note.
    pub fn note_kill(&mut self, who: &str, animal: &str, n: u32) -> bool {
        let Some(p) = self.postings.iter_mut().find(|q| {
            q.status == PostingStatus::Taken
                && q.taken_by.as_deref() == Some(who)
                && matches!(&q.objective, Some(Objective::Kill { animal: a, .. }) if a == animal)
        }) else {
            return false;
        };
        p.progress = p.progress.saturating_add(n);
        true
    }

    /// Note a delivery the server just witnessed (Phase 2, F2): `n` toward
    /// the taker's deliver objective for that item, if they hold one. The
    /// caller writes the board file down before it reports. Returns whether
    /// a job answered the note.
    pub fn note_deliver(&mut self, who: &str, item: ItemId, n: u32) -> bool {
        let Some(p) = self.postings.iter_mut().find(|q| {
            q.status == PostingStatus::Taken
                && q.taken_by.as_deref() == Some(who)
                && matches!(&q.objective, Some(Objective::Deliver { item: i, .. }) if *i == item)
        }) else {
            return false;
        };
        p.progress = p.progress.saturating_add(n);
        true
    }

    /// The taker's active reach objective's place, if they hold one: the
    /// point and the radius the server measures an arrival against (Phase
    /// 2, F2). The board does not know where bodies are — the caller
    /// measures and calls [`note_reached`](Self::note_reached).
    pub fn reach_target(&self, who: &str) -> Option<(f32, f32, f32)> {
        self.postings.iter().find_map(|q| {
            if q.status != PostingStatus::Taken || q.taken_by.as_deref() != Some(who) {
                return None;
            }
            match &q.objective {
                Some(Objective::Reach { x, z, radius, .. }) => Some((*x, *z, *radius)),
                _ => None,
            }
        })
    }

    /// Note a reach the server just measured (Phase 2, F2): the taker's
    /// reach objective is met — the job's count is complete and the settle
    /// pays it. Returns whether a job answered the note.
    pub fn note_reached(&mut self, who: &str) -> bool {
        let Some(p) = self.postings.iter_mut().find(|q| {
            q.status == PostingStatus::Taken
                && q.taken_by.as_deref() == Some(who)
                && matches!(q.objective, Some(Objective::Reach { .. }))
                && q.progress < q.objective.as_ref().map(|o| o.count()).unwrap_or(1)
        }) else {
            return false;
        };
        p.progress = p.objective.as_ref().map(|o| o.count()).unwrap_or(1);
        true
    }

    /// The taker's objective job whose count is met and that pays (Phase 2,
    /// F2): `(posting id, coins)` — the settle pays it into the purse and
    /// marks it paid. `None` when nothing is due: no job, no pay promised,
    /// or a count not yet met. A purse that cannot hold the coins is **not**
    /// due's problem — the settle tries, and a job whose pay does not fit
    /// waits for room (the ticker retries; a spend makes room).
    pub fn due(&self, who: &str) -> Option<(u32, u32)> {
        self.postings.iter().find_map(|q| {
            if q.status != PostingStatus::Taken || q.taken_by.as_deref() != Some(who) {
                return None;
            }
            let o = q.objective.as_ref()?;
            if q.progress < o.count() {
                return None;
            }
            Some((q.id, q.pay?))
        })
    }

    /// Mark a job paid and done (Phase 2, F2): it leaves the open board —
    /// the completed stamp is the board's own record of the world changing,
    /// the way a taken stamp is. Returns whether a posting answered.
    pub fn mark_paid(&mut self, id: u32) -> bool {
        let Some(p) = self
            .postings
            .iter_mut()
            .find(|q| q.id == id && q.status == PostingStatus::Taken)
        else {
            return false;
        };
        p.status = PostingStatus::Completed;
        true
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
            // The wire carries the words and the journey; a landed posting
            // is the board's to give work to, and the jobs it seeds are the
            // board's own (Phase 2, F2).
            objective: None,
            pay: None,
            progress: 0,
        };
        self.postings.push(p.clone());
        self.next_id += 1;
        p
    }

    /// How many postings are open, and how many taken — the banner's and
    /// the proof's numbers. A completed job counts with the taken: it is
    /// done, and done is not open (Phase 2, F2).
    pub fn counts(&self) -> (usize, usize) {
        let taken = self
            .postings
            .iter()
            .filter(|p| matches!(p.status, PostingStatus::Taken | PostingStatus::Completed))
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
    use westworld_core::block_id;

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
        let deadline = board
            .postings()
            .iter()
            .find(|p| p.id == job_id)
            .expect("the job")
            .deadline
            .expect("the job has a deadline");
        let open_on = |board: &Board, day: u32| {
            board
                .postings()
                .iter()
                .find(|p| p.id == job_id)
                .expect("the job")
                .is_open_on(day)
        };
        assert!(open_on(&board, deadline), "open through its deadline");
        assert!(!open_on(&board, deadline + 1), "not open after it");
        // The board's own reading expires it on the read.
        board.expire(deadline + 1);
        let expired = board
            .postings()
            .iter()
            .find(|p| p.id == job_id)
            .expect("the job")
            .status;
        assert_eq!(expired, PostingStatus::Expired);
        let err = board.take(job_id, "c1", deadline + 1).expect_err("run out");
        assert!(err.contains("run out"), "{err}");
    }

    #[test]
    fn the_seed_gives_three_jobs_one_per_objective_kind() {
        // Phase 2, F2: the job is the game loop's menu — read the board,
        // take a job, do the thing, get paid, spend it at the store. Three
        // jobs ship, one per objective kind, and every job pays coins
        // (decision #4's default reward table, with the question in the
        // handoff).
        let board = Board::seeded(1);
        let jobs: Vec<&Posting> = board
            .postings()
            .iter()
            .filter(|p| p.kind == PostingKind::Job)
            .collect();
        assert_eq!(jobs.len(), 3, "three jobs: one per objective kind");
        let mut kinds: Vec<&str> = Vec::new();
        for job in &jobs {
            let o = job.objective.as_ref().expect("the job has an objective");
            kinds.push(match o {
                Objective::Kill { .. } => "kill",
                Objective::Deliver { .. } => "deliver",
                Objective::Reach { .. } => "reach",
            });
            assert!(job.pay.is_some(), "the job pays: {}", job.title);
            assert_eq!(job.progress, 0);
        }
        kinds.sort_unstable();
        assert_eq!(kinds, vec!["deliver", "kill", "reach"], "one of each kind");
        // The reach job points at the water tower's own middle.
        let reach = jobs
            .iter()
            .find_map(|j| match &j.objective {
                Some(Objective::Reach { x, z, .. }) => Some((*x, *z)),
                _ => None,
            })
            .expect("the reach job is seeded");
        assert_eq!(
            reach,
            (
                westworld_world::town::TOWER_CENTER[0],
                westworld_world::town::TOWER_CENTER[1]
            )
        );
        // The kill job asks for the herd's own kind.
        assert!(jobs.iter().any(|j| matches!(
            &j.objective,
            Some(Objective::Kill { animal, .. }) if animal == crate::animals::HERD_KIND
        )));
        // And the non-jobs ask for nothing: a posting that says something
        // is not a posting that asks for something.
        for p in board.postings() {
            if p.kind != PostingKind::Job {
                assert!(
                    p.objective.is_none(),
                    "{} asks for something it is not",
                    p.title
                );
            }
        }
    }

    #[test]
    fn one_job_at_a_time_and_refused_by_name() {
        // Phase 2, F2's proposal: a taker already working an objective job
        // is refused **by name** — the board is the contract system, and a
        // contract system with no limit is a wish list.
        let mut board = Board::seeded(1);
        let job_ids: Vec<u32> = board
            .postings()
            .iter()
            .filter(|p| p.kind == PostingKind::Job)
            .map(|p| p.id)
            .collect();
        let first_title = board
            .postings()
            .iter()
            .find(|p| p.id == job_ids[0])
            .expect("the job")
            .title
            .clone();
        board
            .take(job_ids[0], "c1", 1)
            .expect("the first job is open");
        let err = board
            .take(job_ids[1], "c1", 1)
            .expect_err("one job at a time");
        assert!(err.contains("already working"), "{err}");
        assert!(
            err.contains(&first_title),
            "the refusal names the job: {err}"
        );
        // Another hand is not blocked: the board is the town's, not one
        // taker's.
        board
            .take(job_ids[1], "c2", 1)
            .expect("another taker takes another job");
        // A notice is not a job: it does not block the jobs, and the jobs
        // do not block it.
        let mut board2 = Board::seeded(1);
        let notice = board2
            .postings()
            .iter()
            .find(|p| p.kind == PostingKind::Notice)
            .expect("the notice")
            .id;
        board2.take(notice, "c1", 1).expect("the notice is open");
        let job_id = board2
            .postings()
            .iter()
            .find(|p| p.kind == PostingKind::Job)
            .expect("a job")
            .id;
        board2
            .take(job_id, "c1", 1)
            .expect("a notice does not block a job");
    }

    #[test]
    fn a_kill_notes_the_taker_job_and_the_settle_pays_it() {
        // Phase 2, F2: the kill the server witnessed notes the job; the
        // count met, the job is due; the settle pays and marks it paid, and
        // a paid job leaves the open board — refused by name after.
        let mut board = Board::seeded(1);
        let kill_id = board
            .postings()
            .iter()
            .find_map(|p| match &p.objective {
                Some(Objective::Kill { .. }) => Some(p.id),
                _ => None,
            })
            .expect("the kill job is seeded");
        board.take(kill_id, "c1", 1).expect("the job is open");
        // A kill by another hand does not note it.
        assert!(!board.note_kill("c2", crate::animals::HERD_KIND, 1));
        // The first kill notes the job.
        assert!(board.note_kill("c1", crate::animals::HERD_KIND, 1));
        assert_eq!(
            board
                .postings()
                .iter()
                .find(|p| p.id == kill_id)
                .unwrap()
                .progress,
            1
        );
        // One kill is not due: the count is two.
        assert!(board.due("c1").is_none());
        // The second kill meets the count: the job is due, and pays 20.
        assert!(board.note_kill("c1", crate::animals::HERD_KIND, 1));
        assert_eq!(board.due("c1"), Some((kill_id, 20)));
        // The settle pays and marks: the job is completed, and nothing is
        // due again.
        assert!(board.mark_paid(kill_id));
        assert_eq!(
            board
                .postings()
                .iter()
                .find(|p| p.id == kill_id)
                .unwrap()
                .status,
            PostingStatus::Completed
        );
        assert!(board.due("c1").is_none());
        // And a completed job is refused by name: it is done and paid.
        let err = board.take(kill_id, "c3", 1).expect_err("done and paid");
        assert!(err.contains("done and paid"), "{err}");
    }

    #[test]
    fn a_delivery_notes_and_a_reach_completes() {
        // Phase 2, F2: the delivery the server witnessed notes the job;
        // the reach the server measured completes its job — the board names
        // the place, the caller measures, the settle pays either.
        let mut board = Board::seeded(1);
        let deliver_id = board
            .postings()
            .iter()
            .find_map(|p| match &p.objective {
                Some(Objective::Deliver { .. }) => Some(p.id),
                _ => None,
            })
            .expect("the deliver job is seeded");
        board.take(deliver_id, "c1", 1).expect("the job is open");
        assert!(board.note_deliver("c1", westworld_core::RAW_MEAT, 1));
        assert!(board.due("c1").is_none(), "one side is not two");
        assert!(board.note_deliver("c1", westworld_core::RAW_MEAT, 1));
        assert_eq!(board.due("c1"), Some((deliver_id, 16)));
        assert!(board.mark_paid(deliver_id));
        // A delivery of another item does not note it.
        let mut board2 = Board::seeded(1);
        board2.take(deliver_id, "c1", 1).expect("the job is open");
        assert!(!board2.note_deliver("c1", block_id("plank"), 1));
        // The reach job: the board does not know where bodies are.
        let reach_id = board2
            .postings()
            .iter()
            .find_map(|p| match &p.objective {
                Some(Objective::Reach { .. }) => Some(p.id),
                _ => None,
            })
            .expect("the reach job is seeded");
        board2
            .take(reach_id, "c1", 1)
            .expect_err("one job at a time");
        let mut board3 = Board::seeded(1);
        board3.take(reach_id, "c1", 1).expect("the job is open");
        let target = board3
            .reach_target("c1")
            .expect("the reach job names its place");
        assert_eq!(
            (target.0, target.1),
            (
                westworld_world::town::TOWER_CENTER[0],
                westworld_world::town::TOWER_CENTER[1]
            )
        );
        assert!(board3.note_reached("c1"));
        assert_eq!(board3.due("c1"), Some((reach_id, 10)));
        assert!(board3.mark_paid(reach_id));
        // A reach already noted is not noted twice.
        let mut board4 = Board::seeded(1);
        board4.take(reach_id, "c1", 1).expect("the job is open");
        assert!(board4.note_reached("c1"));
        assert!(!board4.note_reached("c1"), "the reach noted twice");
    }

    #[test]
    fn the_file_remembers_the_jobs_and_an_old_board_loads() {
        // Phase 2, F2: the job's fields ride the board's file — and a file
        // written before the jobs (no objective, no pay, no progress) loads
        // with the defaults, the way an old edit log loads into a new world.
        let path = temp("jobs");
        let (file, _) = BoardFile::open(&path, 42).expect("opens");
        let mut board = Board::seeded(1);
        let kill_id = board
            .postings()
            .iter()
            .find_map(|p| match &p.objective {
                Some(Objective::Kill { .. }) => Some(p.id),
                _ => None,
            })
            .expect("the kill job");
        board.take(kill_id, "c1", 1).expect("the job is open");
        board.note_kill("c1", crate::animals::HERD_KIND, 1);
        file.save(&board).expect("saves");
        let (_, loaded) = BoardFile::open(&path, 42).expect("reopens");
        let loaded = loaded.expect("the file holds a board");
        let p = loaded.postings().iter().find(|p| p.id == kill_id).unwrap();
        assert_eq!(p.status, PostingStatus::Taken);
        assert_eq!(p.progress, 1, "the progress rode the file");
        assert!(p.objective.is_some(), "the objective rode the file");
        assert_eq!(p.pay, Some(20));
        // And the old shape: a posting without the new fields loads with
        // the defaults.
        let old = serde_json::json!({
            "seed": 42, "version": 1,
            "postings": [{
                "id": 99, "kind": "job", "title": "an old job", "body": "from before",
                "owner": "the town", "place": "the board", "deadline": null,
                "reward": "—", "status": "open", "taken_by": null, "taken_day": null
            }]
        });
        std::fs::write(&path, serde_json::to_vec(&old).unwrap()).unwrap();
        let (_, loaded) = BoardFile::open(&path, 42).expect("an old file opens");
        let loaded = loaded.expect("the file holds a board");
        let p = loaded.postings().iter().find(|p| p.id == 99).unwrap();
        assert!(p.objective.is_none());
        assert!(p.pay.is_none());
        assert_eq!(p.progress, 0);
        let _ = std::fs::remove_file(&path);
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
