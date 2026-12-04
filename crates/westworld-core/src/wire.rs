//! The chunk wire format — deliberately dull (D24).
//!
//! A chunk on the wire is:
//!
//! ```text
//! magic   "WWCH"                       4 bytes
//! version u16                          2 bytes
//! cx, cz  i32, i32                     8 bytes
//! palette u16 count, then count x u16  2 + 2n
//! runs    u32 count, then count x (u16 length, u16 palette index)
//! light   u32 count, then count x (u16 length, u8 sky light)
//! boxes   u32 count, then count x 30 bytes
//! ```
//!
//! Everything is little-endian. The format is declared **once**, here, so the
//! writer (the server) and the reader (the client) cannot drift apart.
//!
//! Cell order is `y` outermost, then `z`, then `x`: a horizontal layer of one
//! material is one long run, which is what a landscape of strata wants.
//!
//! The detail-box section is **additive** (D36): the voxel payload is
//! untouched and a chunk with no boxes simply carries a count of zero.

use crate::blocks::BlockId;
use crate::SECTION_VOLUME;

pub const CHUNK_W: usize = 16;
pub const CHUNK_H: usize = 256;
pub const WIRE_MAGIC: &[u8; 4] = b"WWCH";
pub const WIRE_VERSION: u16 = 1;

/// Bytes one detail box occupies on the wire.
pub const DETAIL_BOX_BYTES: usize = 30;

/// The index of a cell inside a chunk's flat arrays.
#[inline]
pub fn cell_index(x: usize, y: usize, z: usize) -> usize {
    y * CHUNK_W * CHUNK_W + z * CHUNK_W + x
}

/// One detail box: a sub-block cuboid the mesher turns into extra quads.
///
/// Boxes are how a town is drawn (D36) and how props are drawn (D18). A
/// box's material is a **block id**, not a tile, so a box and a block of the
/// same material show the same texture through one code path.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DetailBox {
    /// Centre in world coordinates.
    pub centre: [f32; 3],
    /// Full extents along each axis, in blocks.
    pub size: [f32; 3],
    pub material: BlockId,
    /// Quarter turns about the vertical axis, 0..=3.
    pub rotation: u16,
}

impl DetailBox {
    /// The wire form: six `f32`, a `u16` material, a `u16` rotation and a
    /// `u16` reserved for a future flag. Thirty bytes.
    pub fn encode(&self, out: &mut Vec<u8>) {
        for v in self.centre.iter().chain(self.size.iter()) {
            out.extend_from_slice(&v.to_le_bytes());
        }
        out.extend_from_slice(&self.material.to_le_bytes());
        out.extend_from_slice(&self.rotation.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
    }

    fn decode(b: &[u8]) -> Self {
        let f = |i: usize| f32::from_le_bytes([b[i], b[i + 1], b[i + 2], b[i + 3]]);
        Self {
            centre: [f(0), f(4), f(8)],
            size: [f(12), f(16), f(20)],
            material: u16::from_le_bytes([b[24], b[25]]),
            rotation: u16::from_le_bytes([b[26], b[27]]),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WireError {
    TooShort,
    BadMagic,
    BadVersion(u16),
    Truncated(&'static str),
    BadCellCount(usize),
    BadPaletteIndex(u16),
    BadLight(u8),
}

impl std::fmt::Display for WireError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            WireError::TooShort => write!(f, "payload is too short to be a chunk"),
            WireError::BadMagic => write!(f, "payload does not start with WWCH"),
            WireError::BadVersion(v) => write!(f, "unsupported chunk version {v}"),
            WireError::Truncated(what) => write!(f, "payload ends inside {what}"),
            WireError::BadCellCount(n) => {
                write!(f, "runs cover {n} cells, expected {SECTION_VOLUME}")
            }
            WireError::BadPaletteIndex(i) => write!(
                f,
                "run names palette index {i}, which is not in the palette"
            ),
            WireError::BadLight(l) => write!(f, "sky light {l} is above 15"),
        }
    }
}

impl std::error::Error for WireError {}

/// A chunk as the client holds it: a value that arrived, not one it computed
/// (D24).
#[derive(Clone, Debug, PartialEq)]
pub struct Chunk {
    pub cx: i32,
    pub cz: i32,
    pub blocks: Vec<BlockId>,
    /// Sky light per cell, 0..=15.
    pub light: Vec<u8>,
    pub boxes: Vec<DetailBox>,
}

impl Chunk {
    pub fn empty(cx: i32, cz: i32) -> Self {
        Self {
            cx,
            cz,
            blocks: vec![0; SECTION_VOLUME],
            light: vec![0; SECTION_VOLUME],
            boxes: Vec::new(),
        }
    }

    #[inline]
    pub fn get(&self, x: usize, y: usize, z: usize) -> BlockId {
        self.blocks[cell_index(x, y, z)]
    }

    #[inline]
    pub fn set(&mut self, x: usize, y: usize, z: usize, id: BlockId) {
        self.blocks[cell_index(x, y, z)] = id;
    }

    #[inline]
    pub fn light_at(&self, x: usize, y: usize, z: usize) -> u8 {
        self.light[cell_index(x, y, z)]
    }

    /// Encode to the wire format.
    pub fn encode(&self) -> Vec<u8> {
        // Build the palette from the blocks actually present, so an unused
        // block id never costs bytes.
        let mut palette: Vec<BlockId> = Vec::new();
        let mut lookup = vec![u16::MAX; 1 << 16];
        let mut runs: Vec<(u16, u16)> = Vec::new();
        for &b in &self.blocks {
            let idx = if lookup[b as usize] != u16::MAX {
                lookup[b as usize]
            } else {
                let i = palette.len() as u16;
                palette.push(b);
                lookup[b as usize] = i;
                i
            };
            match runs.last_mut() {
                Some(last) if last.1 == idx && last.0 < u16::MAX => last.0 += 1,
                _ => runs.push((1, idx)),
            }
        }

        let mut light_runs: Vec<(u16, u8)> = Vec::new();
        for &l in &self.light {
            match light_runs.last_mut() {
                Some(last) if last.1 == l && last.0 < u16::MAX => last.0 += 1,
                _ => light_runs.push((1, l)),
            }
        }

        let mut out = Vec::with_capacity(
            64 + runs.len() * 4 + light_runs.len() * 3 + self.boxes.len() * DETAIL_BOX_BYTES,
        );
        out.extend_from_slice(WIRE_MAGIC);
        out.extend_from_slice(&WIRE_VERSION.to_le_bytes());
        out.extend_from_slice(&self.cx.to_le_bytes());
        out.extend_from_slice(&self.cz.to_le_bytes());
        out.extend_from_slice(&(palette.len() as u16).to_le_bytes());
        for &p in &palette {
            out.extend_from_slice(&p.to_le_bytes());
        }
        out.extend_from_slice(&(runs.len() as u32).to_le_bytes());
        for (len, idx) in &runs {
            out.extend_from_slice(&len.to_le_bytes());
            out.extend_from_slice(&idx.to_le_bytes());
        }
        out.extend_from_slice(&(light_runs.len() as u32).to_le_bytes());
        for (len, l) in &light_runs {
            out.extend_from_slice(&len.to_le_bytes());
            out.push(*l);
        }
        out.extend_from_slice(&(self.boxes.len() as u32).to_le_bytes());
        for b in &self.boxes {
            b.encode(&mut out);
        }
        out
    }

    /// Decode from the wire format.
    pub fn decode(bytes: &[u8]) -> Result<Self, WireError> {
        let mut r = Reader { b: bytes, at: 0 };
        let magic = r.take(4).ok_or(WireError::TooShort)?;
        if magic != WIRE_MAGIC {
            return Err(WireError::BadMagic);
        }
        let version = r.u16().ok_or(WireError::TooShort)?;
        if version != WIRE_VERSION {
            return Err(WireError::BadVersion(version));
        }
        let cx = r
            .i32()
            .ok_or(WireError::Truncated("the chunk coordinates"))?;
        let cz = r
            .i32()
            .ok_or(WireError::Truncated("the chunk coordinates"))?;

        let palette_len = r.u16().ok_or(WireError::Truncated("the palette count"))? as usize;
        let mut palette = Vec::with_capacity(palette_len);
        for _ in 0..palette_len {
            palette.push(r.u16().ok_or(WireError::Truncated("the palette"))?);
        }

        let run_count = r.u32().ok_or(WireError::Truncated("the run count"))? as usize;
        let mut blocks = Vec::with_capacity(SECTION_VOLUME);
        for _ in 0..run_count {
            let len = r.u16().ok_or(WireError::Truncated("the block runs"))? as usize;
            let idx = r.u16().ok_or(WireError::Truncated("the block runs"))?;
            let id = *palette
                .get(idx as usize)
                .ok_or(WireError::BadPaletteIndex(idx))?;
            if blocks.len() + len > SECTION_VOLUME {
                return Err(WireError::BadCellCount(blocks.len() + len));
            }
            blocks.extend(std::iter::repeat_n(id, len));
        }
        if blocks.len() != SECTION_VOLUME {
            return Err(WireError::BadCellCount(blocks.len()));
        }

        let light_count = r.u32().ok_or(WireError::Truncated("the light run count"))? as usize;
        let mut light = Vec::with_capacity(SECTION_VOLUME);
        for _ in 0..light_count {
            let len = r.u16().ok_or(WireError::Truncated("the light runs"))? as usize;
            let l = r.u8().ok_or(WireError::Truncated("the light runs"))?;
            if l > 15 {
                return Err(WireError::BadLight(l));
            }
            if light.len() + len > SECTION_VOLUME {
                return Err(WireError::BadCellCount(light.len() + len));
            }
            light.extend(std::iter::repeat_n(l, len));
        }
        if light.len() != SECTION_VOLUME {
            return Err(WireError::BadCellCount(light.len()));
        }

        let box_count = r.u32().ok_or(WireError::Truncated("the box count"))? as usize;
        let mut boxes = Vec::with_capacity(box_count);
        for _ in 0..box_count {
            let raw = r
                .take(DETAIL_BOX_BYTES)
                .ok_or(WireError::Truncated("the detail boxes"))?;
            boxes.push(DetailBox::decode(raw));
        }

        Ok(Self {
            cx,
            cz,
            blocks,
            light,
            boxes,
        })
    }
}

struct Reader<'a> {
    b: &'a [u8],
    at: usize,
}

impl Reader<'_> {
    fn take(&mut self, n: usize) -> Option<&[u8]> {
        if self.at + n > self.b.len() {
            return None;
        }
        let s = &self.b[self.at..self.at + n];
        self.at += n;
        Some(s)
    }
    fn u8(&mut self) -> Option<u8> {
        self.take(1).map(|s| s[0])
    }
    fn u16(&mut self) -> Option<u16> {
        self.take(2).map(|s| u16::from_le_bytes([s[0], s[1]]))
    }
    fn u32(&mut self) -> Option<u32> {
        self.take(4)
            .map(|s| u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
    }
    fn i32(&mut self) -> Option<i32> {
        self.take(4)
            .map(|s| i32::from_le_bytes([s[0], s[1], s[2], s[3]]))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Chunk {
        let mut c = Chunk::empty(2, -1);
        for y in 0..64 {
            for z in 0..CHUNK_W {
                for x in 0..CHUNK_W {
                    let id = if y < 40 {
                        1
                    } else if y < 60 {
                        if (x + y) % 7 == 0 {
                            3
                        } else {
                            2
                        }
                    } else {
                        0
                    };
                    c.set(x, y, z, id);
                }
            }
        }
        for (i, l) in c.light.iter_mut().enumerate() {
            *l = ((i / 97) % 16) as u8;
        }
        c.boxes.push(DetailBox {
            centre: [1.5, 64.25, -3.0],
            size: [0.2, 1.0, 4.0],
            material: 12,
            rotation: 1,
        });
        c
    }

    #[test]
    fn a_chunk_round_trips() {
        let c = sample();
        let bytes = c.encode();
        let back = Chunk::decode(&bytes).expect("decodes");
        assert_eq!(back, c);
    }

    #[test]
    fn an_empty_chunk_round_trips_and_is_small() {
        let c = Chunk::empty(0, 0);
        let bytes = c.encode();
        assert!(
            bytes.len() < 64,
            "an empty chunk cost {} bytes",
            bytes.len()
        );
        assert_eq!(Chunk::decode(&bytes).unwrap(), c);
    }

    #[test]
    fn the_format_starts_with_the_magic_and_the_version() {
        let bytes = sample().encode();
        assert_eq!(&bytes[0..4], WIRE_MAGIC);
        assert_eq!(u16::from_le_bytes([bytes[4], bytes[5]]), WIRE_VERSION);
    }

    #[test]
    fn a_wrong_magic_is_refused() {
        let mut bytes = sample().encode();
        bytes[0] = b'X';
        assert_eq!(Chunk::decode(&bytes).unwrap_err(), WireError::BadMagic);
    }

    #[test]
    fn a_future_version_is_refused_rather_than_guessed_at() {
        let mut bytes = sample().encode();
        bytes[4] = 9;
        assert_eq!(Chunk::decode(&bytes).unwrap_err(), WireError::BadVersion(9));
    }

    #[test]
    fn a_truncated_payload_is_refused() {
        let bytes = sample().encode();
        for cut in [3usize, 10, 40, bytes.len() - 1] {
            assert!(
                Chunk::decode(&bytes[..cut]).is_err(),
                "cut at {cut} decoded"
            );
        }
    }

    /// The byte offset of the first block run's `(length, palette index)`
    /// pair, walked from the header rather than guessed at.
    fn first_run_offset(bytes: &[u8]) -> usize {
        let palette_len = u16::from_le_bytes([bytes[14], bytes[15]]) as usize;
        16 + palette_len * 2 + 4
    }

    #[test]
    fn runs_must_cover_exactly_the_section() {
        let bytes = sample().encode();
        // A payload that stops one byte early is refused, not guessed at.
        assert!(Chunk::decode(&bytes[..bytes.len() - 1]).is_err());

        // A run that claims more cells than the section has is refused
        // rather than overflowing. A uniform chunk encodes as two runs
        // (a `u16` length cannot hold 65,536), so the second run's length is
        // the one to inflate.
        let mut c = Chunk::empty(0, 0);
        c.blocks.iter_mut().for_each(|b| *b = 1);
        let mut enc = c.encode();
        let second_run = first_run_offset(&enc) + 4;
        enc[second_run] = 0xFF;
        enc[second_run + 1] = 0xFF;
        assert!(matches!(
            Chunk::decode(&enc).unwrap_err(),
            WireError::BadCellCount(_)
        ));
    }

    #[test]
    fn a_run_naming_a_palette_slot_that_is_not_there_is_refused() {
        let mut c = Chunk::empty(0, 0);
        c.blocks.iter_mut().for_each(|b| *b = 1);
        let mut enc = c.encode();
        let idx_at = first_run_offset(&enc) + 2;
        enc[idx_at] = 0x7F;
        assert_eq!(
            Chunk::decode(&enc).unwrap_err(),
            WireError::BadPaletteIndex(0x7F)
        );
    }

    #[test]
    fn a_detail_box_costs_thirty_bytes() {
        let mut with = Chunk::empty(0, 0);
        let mut without = Chunk::empty(0, 0);
        with.boxes.push(DetailBox {
            centre: [0.0; 3],
            size: [1.0; 3],
            material: 12,
            rotation: 0,
        });
        without.boxes.push(DetailBox {
            centre: [0.0; 3],
            size: [1.0; 3],
            material: 12,
            rotation: 0,
        });
        without.boxes.push(DetailBox {
            centre: [1.0; 3],
            size: [1.0; 3],
            material: 12,
            rotation: 0,
        });
        assert_eq!(
            with.encode().len() + DETAIL_BOX_BYTES,
            without.encode().len()
        );
    }

    #[test]
    fn a_detail_box_survives_the_round_trip_exactly() {
        let b = DetailBox {
            centre: [1.5, 64.25, -3.0],
            size: [0.2, 1.0, 4.0],
            material: 12,
            rotation: 3,
        };
        let mut c = Chunk::empty(0, 0);
        c.boxes.push(b);
        let back = Chunk::decode(&c.encode()).unwrap();
        assert_eq!(back.boxes[0], b);
    }

    #[test]
    fn cell_order_is_y_outermost() {
        assert_eq!(cell_index(0, 1, 0), 256);
        assert_eq!(cell_index(1, 0, 0), 1);
        assert_eq!(cell_index(0, 0, 1), 16);
    }
}
