//! Parsing and serialisation of the fixed 64-byte SafeIT preamble.
//!
//! This is the first parser boundary for a potentially hostile `.sfit` file. Validation is
//! deliberately ordered from cheap structural checks to bounds checks. In particular, declared
//! lengths are capped before any caller can use them for allocation, unknown flag bits are
//! refused rather than silently discarded, and section offsets use checked arithmetic to prevent
//! integer-wraparound from turning an invalid range into a small valid-looking offset.

use crate::error::Error;
use crate::limits::{
    MAX_CHUNK_SIZE, MAX_HEADER_LEN, MAX_POLICY_LEN, MAX_SLOTS_LEN, MIN_CHUNK_SIZE,
};
use crate::Denied;

/// Fixed preamble size in bytes, as specified by SafeIT format §1.
pub const PREAMBLE_LEN: usize = 0x40;
/// Required four-byte file identifier at offset `0x00`.
pub const MAGIC: [u8; 4] = *b"SFIT";
/// Trailer identifier written at the end of a complete container.
pub const END_MAGIC: [u8; 4] = *b"TIFS";
/// The only currently supported preamble version.
pub const VERSION: u16 = 0x0001;
/// Bits 0–7 are assigned; bits 8–31 are reserved and must cause refusal.
pub const KNOWN_FLAGS_MASK: u32 = 0x0000_00FF;

const MAGIC_RANGE: core::ops::Range<usize> = 0x00..0x04;
const RESERVED_RANGE: core::ops::Range<usize> = 0x38..0x40;

/// The fields encoded in the fixed 64-byte SafeIT preamble.
///
/// `suite` remains a raw `u16`: interpreting it here would make a crypto-suite/downgrade
/// decision before the container signature has been verified.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Preamble {
    /// Format version (`0x0001` for this specification revision).
    pub version: u16,
    /// Raw crypto suite selector; deliberately not decoded in the format layer.
    pub suite: u16,
    /// Viewer hint flags. Reserved bits are rejected by [`parse_inner`].
    pub flags: u32,
    /// Length of the cleartext public header.
    pub header_len: u32,
    /// Length of the wrapped-key slots section.
    pub slots_len: u32,
    /// Length of the sealed-policy section.
    pub policy_len: u32,
    /// Total ciphertext payload length.
    pub payload_len: u64,
    /// Plaintext bytes per payload chunk.
    pub chunk_size: u64,
    /// UUIDv7 container identifier, preserved as its exact 16 encoded bytes.
    pub container_id: [u8; 16],
}

impl Preamble {
    /// Serialises this preamble into its exact 64-byte little-endian representation.
    ///
    /// This is intentionally available in every build, not just packer builds: the viewer must
    /// reconstruct the exact preamble bytes when verifying the signature transcript.
    pub fn to_bytes(&self) -> [u8; PREAMBLE_LEN] {
        let mut bytes = [0u8; PREAMBLE_LEN];
        bytes[0x00..0x04].copy_from_slice(&MAGIC);
        bytes[0x04..0x06].copy_from_slice(&self.version.to_le_bytes());
        bytes[0x06..0x08].copy_from_slice(&self.suite.to_le_bytes());
        bytes[0x08..0x0C].copy_from_slice(&self.flags.to_le_bytes());
        bytes[0x0C..0x10].copy_from_slice(&self.header_len.to_le_bytes());
        bytes[0x10..0x14].copy_from_slice(&self.slots_len.to_le_bytes());
        bytes[0x14..0x18].copy_from_slice(&self.policy_len.to_le_bytes());
        bytes[0x18..0x20].copy_from_slice(&self.payload_len.to_le_bytes());
        bytes[0x20..0x28].copy_from_slice(&self.chunk_size.to_le_bytes());
        bytes[0x28..0x38].copy_from_slice(&self.container_id);
        // The zero-initialised final eight bytes are RESERVED. Keeping them zero prevents an
        // older parser from accepting semantics it does not understand.
        bytes
    }

    /// Returns the absolute byte offset at which PAYLOAD begins, or `None` on overflow.
    ///
    /// The sum is performed in checked steps even though current caps make overflow unreachable;
    /// this keeps the arithmetic safe if the format limits are changed in a later version.
    pub fn payload_offset(&self) -> Option<u64> {
        let after_preamble = (PREAMBLE_LEN as u64).checked_add(u64::from(self.header_len))?;
        let after_slots = after_preamble.checked_add(u64::from(self.slots_len))?;
        after_slots.checked_add(u64::from(self.policy_len))
    }
}

/// Parses a preamble while exposing only an anonymous refusal to external callers.
///
/// Distinguishable errors can act as an oracle about attacker-controlled containers. Use
/// [`parse_inner`] only inside this crate and its tests when the precise cause is needed.
pub fn parse(bytes: &[u8]) -> Result<Preamble, Denied> {
    parse_inner(bytes).map_err(|_| Denied)
}

/// Parses a preamble and returns the internal reason for refusal.
///
/// Validation order is part of the contract: length, magic, version, reserved bytes, flags,
/// section caps, chunk size, then checked section arithmetic.
pub(crate) fn parse_inner(bytes: &[u8]) -> Result<Preamble, Error> {
    // 1. Length must be checked before any indexing; otherwise a short hostile input can panic.
    if bytes.len() < PREAMBLE_LEN {
        return Err(Error::ShortInput);
    }

    // 2. Reject non-SafeIT inputs before interpreting any field.
    if bytes[MAGIC_RANGE] != MAGIC {
        return Err(Error::BadMagic);
    }

    // 3. Refuse unknown versions rather than guessing how their fields should be interpreted.
    let version = u16::from_le_bytes([bytes[0x04], bytes[0x05]]);
    if version != VERSION {
        return Err(Error::BadVersion);
    }

    // 4. Non-zero reserved bytes may signal semantics this version cannot safely honour.
    if bytes[RESERVED_RANGE].iter().any(|byte| *byte != 0) {
        return Err(Error::ReservedNonZero);
    }

    let suite = u16::from_le_bytes([bytes[0x06], bytes[0x07]]);
    let flags = u32::from_le_bytes([bytes[0x08], bytes[0x09], bytes[0x0A], bytes[0x0B]]);

    // 5. Refuse unknown flags. Masking them would silently drop future security requirements.
    if flags & !KNOWN_FLAGS_MASK != 0 {
        return Err(Error::UnknownFlags);
    }

    let header_len = u32::from_le_bytes([bytes[0x0C], bytes[0x0D], bytes[0x0E], bytes[0x0F]]);
    let slots_len = u32::from_le_bytes([bytes[0x10], bytes[0x11], bytes[0x12], bytes[0x13]]);
    let policy_len = u32::from_le_bytes([bytes[0x14], bytes[0x15], bytes[0x16], bytes[0x17]]);

    // 6. Cap all attacker-controlled section lengths before downstream allocation is possible.
    if header_len > MAX_HEADER_LEN || slots_len > MAX_SLOTS_LEN || policy_len > MAX_POLICY_LEN {
        return Err(Error::LengthCap);
    }

    // Laid out four bytes per line so the offsets can be read straight off
    // SPEC §1. rustfmt would put each byte on its own line and lose that.
    #[rustfmt::skip]
    let payload_len = u64::from_le_bytes([
        bytes[0x18], bytes[0x19], bytes[0x1A], bytes[0x1B],
        bytes[0x1C], bytes[0x1D], bytes[0x1E], bytes[0x1F],
    ]);
    // Laid out four bytes per line so the offsets can be read straight off
    // SPEC §1. rustfmt would put each byte on its own line and lose that.
    #[rustfmt::skip]
    let chunk_size = u64::from_le_bytes([
        bytes[0x20], bytes[0x21], bytes[0x22], bytes[0x23],
        bytes[0x24], bytes[0x25], bytes[0x26], bytes[0x27],
    ]);

    // 7. Tiny chunks amplify per-chunk metadata; huge chunks create excessive buffering pressure.
    if !(MIN_CHUNK_SIZE..=MAX_CHUNK_SIZE).contains(&chunk_size) {
        return Err(Error::ChunkSize);
    }

    let mut container_id = [0u8; 16];
    container_id.copy_from_slice(&bytes[0x28..0x38]);

    let preamble = Preamble {
        version,
        suite,
        flags,
        header_len,
        slots_len,
        policy_len,
        payload_len,
        chunk_size,
        container_id,
    };

    // 8. Exercise the checked offset calculation now, before any later reader uses the offset.
    // A wrapped offset could point into the preamble or an earlier section instead of PAYLOAD.
    preamble.payload_offset().ok_or(Error::SectionRange)?;

    Ok(preamble)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::error::Error;
    use crate::limits::{MAX_HEADER_LEN, MAX_POLICY_LEN, MAX_SLOTS_LEN};

    fn valid_bytes() -> [u8; PREAMBLE_LEN] {
        Preamble {
            version: VERSION,
            suite: 1,
            flags: 0,
            header_len: 0,
            slots_len: 0,
            policy_len: 0,
            payload_len: 0,
            chunk_size: 1 << 20,
            container_id: [0x11; 16],
        }
        .to_bytes()
    }

    fn put_u32(bytes: &mut [u8; PREAMBLE_LEN], offset: usize, value: u32) {
        bytes[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
    }

    fn put_u64(bytes: &mut [u8; PREAMBLE_LEN], offset: usize, value: u64) {
        bytes[offset..offset + 8].copy_from_slice(&value.to_le_bytes());
    }

    #[test]
    fn exactly_sixty_four_valid_bytes_are_accepted() {
        assert!(parse_inner(&valid_bytes()).is_ok());
    }

    #[test]
    fn zero_length_input_is_refused() {
        assert_eq!(parse_inner(&[]), Err(Error::ShortInput));
    }

    #[test]
    fn sixty_three_byte_input_is_refused() {
        assert_eq!(parse_inner(&valid_bytes()[..63]), Err(Error::ShortInput));
    }

    #[test]
    fn non_sfit_magic_is_refused() {
        let mut bytes = valid_bytes();
        bytes[0] = 0;
        assert_eq!(parse_inner(&bytes), Err(Error::BadMagic));
    }

    #[test]
    fn trailer_magic_is_not_accepted_as_header_magic() {
        let mut bytes = valid_bytes();
        bytes[0..4].copy_from_slice(b"TIFS");
        assert_eq!(parse_inner(&bytes), Err(Error::BadMagic));
    }

    #[test]
    fn unsupported_version_is_refused() {
        let mut bytes = valid_bytes();
        bytes[4..6].copy_from_slice(&2u16.to_le_bytes());
        assert_eq!(parse_inner(&bytes), Err(Error::BadVersion));
    }

    #[test]
    fn zero_version_is_refused() {
        let mut bytes = valid_bytes();
        bytes[4..6].copy_from_slice(&0u16.to_le_bytes());
        assert_eq!(parse_inner(&bytes), Err(Error::BadVersion));
    }

    #[test]
    fn nonzero_first_reserved_byte_is_refused() {
        let mut bytes = valid_bytes();
        bytes[0x38] = 1;
        assert_eq!(parse_inner(&bytes), Err(Error::ReservedNonZero));
    }

    #[test]
    fn nonzero_last_reserved_byte_is_refused() {
        let mut bytes = valid_bytes();
        bytes[0x3F] = 1;
        assert_eq!(parse_inner(&bytes), Err(Error::ReservedNonZero));
    }

    #[test]
    fn unknown_low_reserved_flag_bit_is_refused() {
        let mut bytes = valid_bytes();
        put_u32(&mut bytes, 0x08, 1 << 8);
        assert_eq!(parse_inner(&bytes), Err(Error::UnknownFlags));
    }

    #[test]
    fn highest_unknown_flag_bit_is_refused() {
        let mut bytes = valid_bytes();
        put_u32(&mut bytes, 0x08, 1 << 31);
        assert_eq!(parse_inner(&bytes), Err(Error::UnknownFlags));
    }

    #[test]
    fn all_known_flag_bits_are_accepted() {
        let mut bytes = valid_bytes();
        put_u32(&mut bytes, 0x08, KNOWN_FLAGS_MASK);
        assert!(parse_inner(&bytes).is_ok());
    }

    #[test]
    fn header_length_at_cap_is_accepted() {
        let mut bytes = valid_bytes();
        put_u32(&mut bytes, 0x0C, MAX_HEADER_LEN);
        assert!(parse_inner(&bytes).is_ok());
    }

    #[test]
    fn header_length_above_cap_is_refused() {
        let mut bytes = valid_bytes();
        put_u32(&mut bytes, 0x0C, MAX_HEADER_LEN + 1);
        assert_eq!(parse_inner(&bytes), Err(Error::LengthCap));
    }

    #[test]
    fn slots_length_above_cap_is_refused() {
        let mut bytes = valid_bytes();
        put_u32(&mut bytes, 0x10, MAX_SLOTS_LEN + 1);
        assert_eq!(parse_inner(&bytes), Err(Error::LengthCap));
    }

    #[test]
    fn policy_length_above_cap_is_refused() {
        let mut bytes = valid_bytes();
        put_u32(&mut bytes, 0x14, MAX_POLICY_LEN + 1);
        assert_eq!(parse_inner(&bytes), Err(Error::LengthCap));
    }

    #[test]
    fn maximum_u32_header_length_is_refused() {
        let mut bytes = valid_bytes();
        put_u32(&mut bytes, 0x0C, u32::MAX);
        assert_eq!(parse_inner(&bytes), Err(Error::LengthCap));
    }

    #[test]
    fn chunk_size_below_minimum_is_refused() {
        let mut bytes = valid_bytes();
        put_u64(&mut bytes, 0x20, MIN_CHUNK_SIZE - 1);
        assert_eq!(parse_inner(&bytes), Err(Error::ChunkSize));
    }

    #[test]
    fn chunk_size_at_minimum_is_accepted() {
        let mut bytes = valid_bytes();
        put_u64(&mut bytes, 0x20, MIN_CHUNK_SIZE);
        assert!(parse_inner(&bytes).is_ok());
    }

    #[test]
    fn chunk_size_at_maximum_is_accepted() {
        let mut bytes = valid_bytes();
        put_u64(&mut bytes, 0x20, MAX_CHUNK_SIZE);
        assert!(parse_inner(&bytes).is_ok());
    }

    #[test]
    fn chunk_size_above_maximum_is_refused() {
        let mut bytes = valid_bytes();
        put_u64(&mut bytes, 0x20, MAX_CHUNK_SIZE + 1);
        assert_eq!(parse_inner(&bytes), Err(Error::ChunkSize));
    }

    #[test]
    fn zero_chunk_size_is_refused() {
        let mut bytes = valid_bytes();
        put_u64(&mut bytes, 0x20, 0);
        assert_eq!(parse_inner(&bytes), Err(Error::ChunkSize));
    }

    #[test]
    fn all_three_over_limit_lengths_are_refused_before_offset_use() {
        let mut bytes = valid_bytes();
        put_u32(&mut bytes, 0x0C, u32::MAX);
        put_u32(&mut bytes, 0x10, u32::MAX);
        put_u32(&mut bytes, 0x14, u32::MAX);
        assert_eq!(parse_inner(&bytes), Err(Error::LengthCap));
    }

    #[test]
    fn parsed_preamble_round_trips_through_serialisation() {
        let bytes = valid_bytes();
        let parsed = parse_inner(&bytes);
        assert!(parsed.is_ok());
        if let Ok(preamble) = parsed {
            assert_eq!(preamble.to_bytes(), bytes);
        }
    }

    #[test]
    fn public_parse_collapses_internal_errors_to_denied() {
        assert_eq!(parse(&[]), Err(Denied));
        let mut bytes = valid_bytes();
        bytes[0] = 0;
        assert_eq!(parse(&bytes), Err(Denied));
    }

    #[test]
    fn suite_identifier_is_preserved_as_raw_u16() {
        let mut bytes = valid_bytes();
        bytes[0x06..0x08].copy_from_slice(&0xBEEFu16.to_le_bytes());
        let parsed = parse_inner(&bytes);
        assert!(matches!(parsed, Ok(Preamble { suite: 0xBEEF, .. })));
    }
}

// Sachin's negative-test suite (M1 lane L3). It lives in its own file so that the
// tests written against the agreed signature stay visibly separate from the tests
// written by the implementer.
#[cfg(test)]
#[path = "preamble_tests.rs"]
mod preamble_tests;
