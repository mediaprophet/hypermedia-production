//! Profile B (`Anchor92`) 112-bit physical/optical anchor block and CRC-16-CCITT framing.
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

/// Bit length of an encoded Profile B logical anchor block (`4b mode + 12b shard_id + 80b digest + 16b CRC-16`).
pub const ANCHOR_V2_BITS: usize = 112;
/// Byte length of an encoded Profile B logical anchor block (`112 / 8`).
pub const ANCHOR_V2_BYTES: usize = 14;
/// Payload bytes covered by CRC-16-CCITT (`version_mode + shard_id + digest_80`).
pub const ANCHOR_V2_PAYLOAD_BYTES: usize = 12;
/// Maximum valid 12-bit K-anonymous shard routing prefix (`2^12 - 1`).
pub const MAX_SHARD_ID: u16 = 0x0FFF;
/// CRC-16-CCITT (FALSE) generator polynomial `x^16 + x^12 + x^5 + 1`.
pub const CRC16_CCITT_POLY: u16 = 0x1021;
/// Non-zero CRC-16-CCITT-FALSE initial seed so all-zero erasures fail closed.
pub const CRC16_CCITT_INIT: u16 = 0xFFFF;

/// Version and operational mode encoded in bits `0..=3` of `Anchor92`.
///
/// Nibble `0` and nibbles `6..=15` are deliberately unassigned and rejected
/// fail-closed so uninitialized or all-zero erasure frames never decode validly.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum AnchorMode {
    Public = 1,
    Custody = 2,
    Whisper = 3,
    Live = 4,
    Physical3D = 5,
}

impl AnchorMode {
    /// Decode a 4-bit mode nibble fail-closed.
    pub const fn from_nibble(nibble: u8) -> Result<Self, AnchorV2Error> {
        match nibble {
            1 => Ok(Self::Public),
            2 => Ok(Self::Custody),
            3 => Ok(Self::Whisper),
            4 => Ok(Self::Live),
            5 => Ok(Self::Physical3D),
            _ => Err(AnchorV2Error::InvalidMode(nibble)),
        }
    }

    /// Encode this mode into its 4-bit wire discriminant (`1..=5`).
    pub const fn to_nibble(self) -> u8 {
        self as u8
    }
}

/// Errors returned while constructing or parsing a Profile B [`Anchor92`] block.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AnchorV2Error {
    InvalidMode(u8),
    ShardIdOutOfRange(u16),
    CrcMismatch { expected: u16, actual: u16 },
    InvalidBit { index: usize, value: u8 },
}

/// Profile B 92-bit identifier (`12b shard_id + 80b scoped digest`) framed with
/// 4-bit [`AnchorMode`] and 16-bit CRC-16-CCITT into a 112-bit (14-byte) block.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Anchor92 {
    pub mode: AnchorMode,
    pub shard_id: u16,
    pub digest_80: [u8; 10],
}

/// Compute CRC-16/CCITT-FALSE (`poly = 0x1021`, `init = 0xFFFF`, MSB-first).
pub const fn crc16_ccitt(bytes: &[u8]) -> u16 {
    let mut crc = CRC16_CCITT_INIT;
    let mut idx = 0;
    while idx < bytes.len() {
        crc ^= (bytes[idx] as u16) << 8;
        let mut bit = 0;
        while bit < 8 {
            if (crc & 0x8000) != 0 {
                crc = (crc << 1) ^ CRC16_CCITT_POLY;
            } else {
                crc <<= 1;
            }
            bit += 1;
        }
        idx += 1;
    }
    crc
}

/// Convert 112 MSB-first `{0, 1}` bits into 14 bytes (masking bit `0` LSB).
pub const fn bits_to_bytes(bits: &[u8; ANCHOR_V2_BITS]) -> [u8; ANCHOR_V2_BYTES] {
    let mut bytes = [0u8; ANCHOR_V2_BYTES];
    let mut byte_idx = 0;
    while byte_idx < ANCHOR_V2_BYTES {
        let mut acc = 0u8;
        let mut bit_idx = 0;
        while bit_idx < 8 {
            acc = (acc << 1) | (bits[byte_idx * 8 + bit_idx] & 1);
            bit_idx += 1;
        }
        bytes[byte_idx] = acc;
        byte_idx += 1;
    }
    bytes
}

/// Expand 14 bytes into 112 MSB-first `{0, 1}` bits.
pub const fn bytes_to_bits(bytes: &[u8; ANCHOR_V2_BYTES]) -> [u8; ANCHOR_V2_BITS] {
    let mut bits = [0u8; ANCHOR_V2_BITS];
    let mut byte_idx = 0;
    while byte_idx < ANCHOR_V2_BYTES {
        let b = bytes[byte_idx];
        let mut bit_idx = 0;
        while bit_idx < 8 {
            bits[byte_idx * 8 + bit_idx] = (b >> (7 - bit_idx)) & 1;
            bit_idx += 1;
        }
        byte_idx += 1;
    }
    bits
}

/// Verify only the trailing 16-bit CRC-16-CCITT over the first 12 bytes.
pub const fn verify_crc16_bytes(bytes: &[u8; ANCHOR_V2_BYTES]) -> bool {
    let expected = crc16_ccitt(&[
        bytes[0], bytes[1], bytes[2], bytes[3], bytes[4], bytes[5],
        bytes[6], bytes[7], bytes[8], bytes[9], bytes[10], bytes[11],
    ]);
    let actual = ((bytes[12] as u16) << 8) | (bytes[13] as u16);
    expected == actual
}

impl Anchor92 {
    /// Construct a validated [`Anchor92`], rejecting out-of-range 12-bit shard keys.
    pub const fn new(
        mode: AnchorMode,
        shard_id: u16,
        digest_80: [u8; 10],
    ) -> Result<Self, AnchorV2Error> {
        if shard_id > MAX_SHARD_ID {
            return Err(AnchorV2Error::ShardIdOutOfRange(shard_id));
        }
        Ok(Self {
            mode,
            shard_id,
            digest_80,
        })
    }

    /// Construct a Profile B anchor sharing the exact 12-bit `shard_id` of a
    /// Profile A [`crate::CreationTreeAnchor`] and taking the next 80 bits of its digest
    /// (or explicit 80-bit digest prefix/suffix).
    pub const fn from_digest_128_prefix(mode: AnchorMode, digest_128: [u8; 16]) -> Self {
        let shard_id = ((digest_128[0] as u16) << 4) | ((digest_128[1] as u16) >> 4);
        let mut digest_80 = [0u8; 10];
        let mut i = 0;
        while i < 10 {
            digest_80[i] = digest_128[i + 2];
            i += 1;
        }
        Self {
            mode,
            shard_id,
            digest_80,
        }
    }

    /// Encode this anchor into the canonical 14-byte (112-bit) wire frame,
    /// rejecting `shard_id > 4095`.
    pub const fn try_to_bytes(&self) -> Result<[u8; ANCHOR_V2_BYTES], AnchorV2Error> {
        if self.shard_id > MAX_SHARD_ID {
            return Err(AnchorV2Error::ShardIdOutOfRange(self.shard_id));
        }
        Ok(self.to_bytes())
    }

    /// Encode this anchor into the 14-byte (112-bit) wire frame (masking `shard_id`
    /// to its 12 low bits).
    pub const fn to_bytes(&self) -> [u8; ANCHOR_V2_BYTES] {
        let shard = self.shard_id & MAX_SHARD_ID;
        let mut bytes = [0u8; ANCHOR_V2_BYTES];
        bytes[0] = (self.mode.to_nibble() << 4) | ((shard >> 8) as u8 & 0x0F);
        bytes[1] = (shard & 0xFF) as u8;
        let mut i = 0;
        while i < 10 {
            bytes[2 + i] = self.digest_80[i];
            i += 1;
        }
        let crc = crc16_ccitt(&[
            bytes[0], bytes[1], bytes[2], bytes[3], bytes[4], bytes[5],
            bytes[6], bytes[7], bytes[8], bytes[9], bytes[10], bytes[11],
        ]);
        bytes[12] = (crc >> 8) as u8;
        bytes[13] = (crc & 0xFF) as u8;
        bytes
    }

    /// Encode this anchor into 112 MSB-first `{0, 1}` bits.
    pub const fn to_bits(&self) -> [u8; ANCHOR_V2_BITS] {
        let bytes = self.to_bytes();
        bytes_to_bits(&bytes)
    }

    /// Decode and fail-closed verify a 14-byte Profile B frame.
    pub const fn from_bytes(bytes: [u8; ANCHOR_V2_BYTES]) -> Result<Self, AnchorV2Error> {
        let expected = crc16_ccitt(&[
            bytes[0], bytes[1], bytes[2], bytes[3], bytes[4], bytes[5],
            bytes[6], bytes[7], bytes[8], bytes[9], bytes[10], bytes[11],
        ]);
        let actual = ((bytes[12] as u16) << 8) | (bytes[13] as u16);
        if expected != actual {
            return Err(AnchorV2Error::CrcMismatch { expected, actual });
        }
        let mode = match AnchorMode::from_nibble(bytes[0] >> 4) {
            Ok(m) => m,
            Err(e) => return Err(e),
        };
        let shard_id = (((bytes[0] & 0x0F) as u16) << 8) | (bytes[1] as u16);
        let digest_80 = [
            bytes[2], bytes[3], bytes[4], bytes[5], bytes[6],
            bytes[7], bytes[8], bytes[9], bytes[10], bytes[11],
        ];
        Ok(Self {
            mode,
            shard_id,
            digest_80,
        })
    }

    /// Decode and fail-closed verify a 112-bit `{0, 1}` slice.
    pub const fn from_bits(bits: &[u8; ANCHOR_V2_BITS]) -> Result<Self, AnchorV2Error> {
        let mut idx = 0;
        while idx < ANCHOR_V2_BITS {
            if bits[idx] > 1 {
                return Err(AnchorV2Error::InvalidBit {
                    index: idx,
                    value: bits[idx],
                });
            }
            idx += 1;
        }
        Self::from_bytes(bits_to_bytes(bits))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crc16_ccitt_matches_standard_check_vector() {
        assert_eq!(crc16_ccitt(b"123456789"), 0x29B1);
        assert_ne!(crc16_ccitt(&[0u8; 12]), 0);
    }

    #[test]
    fn round_trips_all_modes_bytes_and_bits() {
        let modes = [
            AnchorMode::Public,
            AnchorMode::Custody,
            AnchorMode::Whisper,
            AnchorMode::Live,
            AnchorMode::Physical3D,
        ];
        for (i, &mode) in modes.iter().enumerate() {
            let anchor = Anchor92::new(
                mode,
                (0xABC + i as u16) & MAX_SHARD_ID,
                [0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77, 0x88, 0x99, 0xAA],
            )
            .unwrap();
            let bytes = anchor.to_bytes();
            let bits = anchor.to_bits();
            assert_eq!(Anchor92::from_bytes(bytes), Ok(anchor));
            assert_eq!(Anchor92::from_bits(&bits), Ok(anchor));
            assert!(verify_crc16_bytes(&bytes));
        }
    }

    #[test]
    fn fails_closed_on_crc_mismatch_invalid_mode_and_bad_shard() {
        let anchor = Anchor92::new(AnchorMode::Custody, 0xF9A, [0x42; 10]).unwrap();
        let mut bytes = anchor.to_bytes();
        bytes[7] ^= 0x01;
        assert!(matches!(
            Anchor92::from_bytes(bytes),
            Err(AnchorV2Error::CrcMismatch { .. })
        ));

        // Construct a frame with invalid mode nibble 0 and valid CRC-16 -> must fail closed.
        let mut bad_mode = [0u8; ANCHOR_V2_BYTES];
        bad_mode[0] = 0x0A; // mode 0, shard top 0xA
        bad_mode[1] = 0xBC;
        let crc = crc16_ccitt(&bad_mode[..12]);
        bad_mode[12] = (crc >> 8) as u8;
        bad_mode[13] = (crc & 0xFF) as u8;
        assert_eq!(
            Anchor92::from_bytes(bad_mode),
            Err(AnchorV2Error::InvalidMode(0))
        );

        // Mode nibble 6..=15 must also fail closed.
        bad_mode[0] = 0x6A;
        let crc = crc16_ccitt(&bad_mode[..12]);
        bad_mode[12] = (crc >> 8) as u8;
        bad_mode[13] = (crc & 0xFF) as u8;
        assert_eq!(
            Anchor92::from_bytes(bad_mode),
            Err(AnchorV2Error::InvalidMode(6))
        );

        // All-zero frame must fail closed on CRC.
        assert!(matches!(
            Anchor92::from_bytes([0u8; ANCHOR_V2_BYTES]),
            Err(AnchorV2Error::CrcMismatch { .. })
        ));

        // Out-of-range shard id (> 4095) must fail closed in constructor and try_to_bytes.
        assert_eq!(
            Anchor92::new(AnchorMode::Public, 4096, [0; 10]),
            Err(AnchorV2Error::ShardIdOutOfRange(4096))
        );
        let invalid = Anchor92 {
            mode: AnchorMode::Live,
            shard_id: 5000,
            digest_80: [1; 10],
        };
        assert_eq!(
            invalid.try_to_bytes(),
            Err(AnchorV2Error::ShardIdOutOfRange(5000))
        );

        // Non-binary bit value in from_bits must fail closed.
        let mut bits = anchor.to_bits();
        bits[10] = 2;
        assert_eq!(
            Anchor92::from_bits(&bits),
            Err(AnchorV2Error::InvalidBit {
                index: 10,
                value: 2
            })
        );
    }
}
