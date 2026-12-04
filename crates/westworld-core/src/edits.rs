//! The edit record: one block a player changed.
//!
//! The world is generated, not stored (D35): the generator brings the
//! country back and an edit log brings the holes back. An edit is therefore a
//! **delta against the generator**, so it stays true when the generator
//! moves, and it is fourteen bytes instead of a third of a megabyte.
//!
//! The record is declared here, once, so the writer and the reader cannot
//! drift apart.

use crate::blocks::BlockId;

/// Bytes one edit occupies in the log.
pub const EDIT_BYTES: usize = 14;

/// What a player did to one block.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EditRecord {
    pub x: i32,
    pub y: u16,
    pub z: i32,
    /// The block that is there now. `0` is air, which is what a break leaves.
    pub block: BlockId,
}

impl EditRecord {
    pub fn encode(&self) -> [u8; EDIT_BYTES] {
        let mut out = [0u8; EDIT_BYTES];
        out[0..4].copy_from_slice(&self.x.to_le_bytes());
        out[4..8].copy_from_slice(&self.z.to_le_bytes());
        out[8..10].copy_from_slice(&self.y.to_le_bytes());
        out[10..12].copy_from_slice(&self.block.to_le_bytes());
        let crc = crc16(&out[0..12]);
        out[12..14].copy_from_slice(&crc.to_le_bytes());
        out
    }

    /// Decode one record. A record whose checksum does not match is refused:
    /// a write that did not finish leaves a torn record at the end of the
    /// file, and a torn record must never be guessed at.
    pub fn decode(bytes: &[u8; EDIT_BYTES]) -> Option<Self> {
        let crc = u16::from_le_bytes([bytes[12], bytes[13]]);
        if crc != crc16(&bytes[0..12]) {
            return None;
        }
        Some(Self {
            x: i32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]),
            z: i32::from_le_bytes([bytes[4], bytes[5], bytes[6], bytes[7]]),
            y: u16::from_le_bytes([bytes[8], bytes[9]]),
            block: u16::from_le_bytes([bytes[10], bytes[11]]),
        })
    }
}

/// CRC-16/CCITT-FALSE. Small, and enough to notice a record that was cut off
/// half way through.
pub fn crc16(bytes: &[u8]) -> u16 {
    let mut crc: u16 = 0xFFFF;
    for b in bytes {
        crc ^= (*b as u16) << 8;
        for _ in 0..8 {
            crc = if crc & 0x8000 != 0 {
                (crc << 1) ^ 0x1021
            } else {
                crc << 1
            };
        }
    }
    crc
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_record_round_trips() {
        let r = EditRecord {
            x: -12,
            y: 70,
            z: 300,
            block: 12,
        };
        assert_eq!(EditRecord::decode(&r.encode()), Some(r));
    }

    #[test]
    fn a_record_costs_fourteen_bytes() {
        assert_eq!(EDIT_BYTES, 14);
        assert_eq!(
            EditRecord {
                x: 0,
                y: 0,
                z: 0,
                block: 0
            }
            .encode()
            .len(),
            14
        );
    }

    #[test]
    fn a_torn_record_is_refused() {
        let r = EditRecord {
            x: 4,
            y: 65,
            z: -9,
            block: 0,
        };
        let mut bytes = r.encode();
        bytes[5] ^= 0xFF;
        assert_eq!(EditRecord::decode(&bytes), None);
    }

    #[test]
    fn a_truncated_record_is_refused() {
        let r = EditRecord {
            x: 4,
            y: 65,
            z: -9,
            block: 0,
        };
        let bytes = r.encode();
        let mut short = [0u8; EDIT_BYTES];
        short.copy_from_slice(&bytes[..EDIT_BYTES]);
        short[13] = 0;
        assert_eq!(EditRecord::decode(&short), None);
    }

    #[test]
    fn the_checksum_notices_a_single_flipped_bit() {
        for bit in 0..12 {
            let r = EditRecord {
                x: 1,
                y: 2,
                z: 3,
                block: 4,
            };
            let mut bytes = r.encode();
            bytes[bit] ^= 1;
            assert_eq!(EditRecord::decode(&bytes), None, "bit {bit} went unnoticed");
        }
    }

    #[test]
    fn the_checksum_is_stable() {
        assert_eq!(crc16(b"123456789"), 0x29B1);
    }
}
