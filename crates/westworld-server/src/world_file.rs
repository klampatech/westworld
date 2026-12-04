//! The world file: an append-only log of the edits the players made (D35).
//!
//! The world is **generated**, so the only part of it that has to be
//! remembered is what the players changed. The log is a delta against the
//! generator: it stays true when the generator moves, and an edit is fourteen
//! bytes instead of a third of a megabyte.
//!
//! Three rules live here:
//!
//! - **The file belongs to one world.** It records the seed, and a file
//!   whose seed is not this world's is refused rather than mixed in.
//! - **The edit is written down before it is reported as done.** A hole the
//!   server cannot remember is not a hole.
//! - **A torn tail is skipped and reported, never guessed at.** A write that
//!   did not finish leaves half a record at the end; the checksum catches it.

use std::fs::OpenOptions;
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

use westworld_core::{EditRecord, EDIT_BYTES};

const MAGIC: &[u8; 4] = b"WWED";
const VERSION: u16 = 1;
/// Magic, version, seed and two reserved bytes.
pub const HEADER_BYTES: usize = 16;

/// What opening the file found.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Opened {
    /// The edits the file holds, oldest first.
    pub records: Vec<EditRecord>,
    /// How many bytes at the end were a torn record and were dropped.
    pub skipped_tail: usize,
}

#[derive(Debug)]
pub struct WorldFile {
    path: PathBuf,
}

impl WorldFile {
    /// Open (or create) the file for a world of this seed.
    pub fn open(path: &Path, seed: u64) -> std::io::Result<(Self, Opened)> {
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(path)?;
        let mut bytes = Vec::new();
        (&file).read_to_end(&mut bytes)?;

        if bytes.is_empty() {
            let mut file = file;
            file.write_all(&header(seed))?;
            file.sync_all()?;
            return Ok((
                Self {
                    path: path.to_path_buf(),
                },
                Opened::default(),
            ));
        }

        if bytes.len() < HEADER_BYTES || &bytes[0..4] != MAGIC {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                format!("{} is not a westworld edit log", path.display()),
            ));
        }
        let version = u16::from_le_bytes([bytes[4], bytes[5]]);
        if version != VERSION {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                format!(
                    "{} is version {version}, this server writes {VERSION}",
                    path.display()
                ),
            ));
        }
        let mut seed_bytes = [0u8; 8];
        seed_bytes.copy_from_slice(&bytes[6..14]);
        let file_seed = u64::from_le_bytes(seed_bytes);
        if file_seed != seed {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                format!(
                    "{} belongs to the world seeded {file_seed}, and this server serves {seed}",
                    path.display()
                ),
            ));
        }

        let mut records = Vec::new();
        let mut at = HEADER_BYTES;
        while at + EDIT_BYTES <= bytes.len() {
            let mut raw = [0u8; EDIT_BYTES];
            raw.copy_from_slice(&bytes[at..at + EDIT_BYTES]);
            match EditRecord::decode(&raw) {
                Some(record) => records.push(record),
                None => break,
            }
            at += EDIT_BYTES;
        }
        let skipped_tail = bytes.len() - at;
        if skipped_tail > 0 {
            // The tail is garbage; leaving it would make every later append
            // unreadable, so the file is cut back to the last good record.
            let mut file = file;
            file.set_len(at as u64)?;
            file.seek(SeekFrom::End(0))?;
            file.sync_all()?;
        }

        Ok((
            Self {
                path: path.to_path_buf(),
            },
            Opened {
                records,
                skipped_tail,
            },
        ))
    }

    /// Append one edit. The caller reports the edit as done only if this
    /// returns `Ok`.
    pub fn append(&self, record: &EditRecord) -> std::io::Result<()> {
        let mut file = OpenOptions::new().append(true).open(&self.path)?;
        file.write_all(&record.encode())?;
        file.sync_all()?;
        Ok(())
    }
}

fn header(seed: u64) -> [u8; HEADER_BYTES] {
    let mut out = [0u8; HEADER_BYTES];
    out[0..4].copy_from_slice(MAGIC);
    out[4..6].copy_from_slice(&VERSION.to_le_bytes());
    out[6..14].copy_from_slice(&seed.to_le_bytes());
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("westworld-test-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("a temp directory");
        dir.join("edits.wed")
    }

    fn record(x: i32) -> EditRecord {
        EditRecord {
            x,
            y: 70,
            z: -3,
            block: 0,
        }
    }

    #[test]
    fn a_new_file_is_empty_and_writable() {
        let path = temp("new");
        let _ = std::fs::remove_file(&path);
        let (file, opened) = WorldFile::open(&path, 7).expect("opens");
        assert_eq!(opened.records, vec![]);
        assert_eq!(opened.skipped_tail, 0);
        file.append(&record(1)).expect("appends");
        let (_, again) = WorldFile::open(&path, 7).expect("reopens");
        assert_eq!(again.records, vec![record(1)]);
    }

    #[test]
    fn the_log_is_append_only_and_reads_back_in_order() {
        let path = temp("order");
        let _ = std::fs::remove_file(&path);
        let (file, _) = WorldFile::open(&path, 7).expect("opens");
        for x in 1..=5 {
            file.append(&record(x)).expect("appends");
        }
        let (_, opened) = WorldFile::open(&path, 7).expect("reopens");
        assert_eq!(opened.records, (1..=5).map(record).collect::<Vec<_>>());
    }

    #[test]
    fn a_torn_tail_is_skipped_and_reported() {
        let path = temp("torn");
        let _ = std::fs::remove_file(&path);
        let (file, _) = WorldFile::open(&path, 7).expect("opens");
        file.append(&record(1)).expect("appends");
        file.append(&record(2)).expect("appends");
        // Half a record, as a write that did not finish would leave.
        let mut bytes = std::fs::read(&path).expect("reads");
        bytes.extend_from_slice(&record(3).encode()[..7]);
        std::fs::write(&path, &bytes).expect("writes");

        let (_, opened) = WorldFile::open(&path, 7).expect("reopens");
        assert_eq!(opened.records, vec![record(1), record(2)]);
        assert_eq!(opened.skipped_tail, 7);
        // And the file has been cut back, so the next append is readable.
        let (file, _) = WorldFile::open(&path, 7).expect("reopens");
        file.append(&record(4)).expect("appends");
        let (_, again) = WorldFile::open(&path, 7).expect("reopens");
        assert_eq!(again.records, vec![record(1), record(2), record(4)]);
    }

    #[test]
    fn another_worlds_file_is_refused_rather_than_mixed_in() {
        let path = temp("seed");
        let _ = std::fs::remove_file(&path);
        let (file, _) = WorldFile::open(&path, 7).expect("opens");
        file.append(&record(1)).expect("appends");
        let err = WorldFile::open(&path, 8).expect_err("the other seed must be refused");
        assert!(err.to_string().contains("seeded 7"));
        // And the file is still the first world's.
        let (_, opened) = WorldFile::open(&path, 7).expect("reopens");
        assert_eq!(opened.records, vec![record(1)]);
    }

    #[test]
    fn a_file_that_is_not_an_edit_log_is_refused() {
        let path = temp("junk");
        std::fs::write(&path, b"this is not a world").expect("writes");
        assert!(WorldFile::open(&path, 7).is_err());
    }

    #[test]
    fn a_future_version_is_refused() {
        let path = temp("version");
        let _ = std::fs::remove_file(&path);
        let (_, _) = WorldFile::open(&path, 7).expect("opens");
        let mut bytes = std::fs::read(&path).expect("reads");
        bytes[4] = 9;
        std::fs::write(&path, &bytes).expect("writes");
        assert!(WorldFile::open(&path, 7).is_err());
    }

    #[test]
    fn the_header_is_sixteen_bytes() {
        assert_eq!(header(1).len(), HEADER_BYTES);
        assert_eq!(&header(1)[0..4], MAGIC);
    }

    #[test]
    fn the_file_survives_being_opened_twice_in_a_row() {
        let path = temp("twice");
        let _ = std::fs::remove_file(&path);
        let (a, _) = WorldFile::open(&path, 3).expect("opens");
        a.append(&record(1)).expect("appends");
        let (b, _) = WorldFile::open(&path, 3).expect("opens again");
        b.append(&record(2)).expect("appends");
        let (_, opened) = WorldFile::open(&path, 3).expect("reopens");
        assert_eq!(opened.records, vec![record(1), record(2)]);
    }
}
