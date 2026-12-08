//! Sachin's M1 negative tests for the SafeIT 0x40-byte preamble.
//!
//! Integration assumptions to confirm with Prince before compiling:
//! - This module is included from safeit-format/src/lib.rs (or preamble.rs).
//! - `parse_inner`, `Preamble`, and `Error` are visible in the parent module.
//! - Error variants are named as in M1-SACHIN.md.
//! - `parse_inner` accepts exactly the fixed preamble; if it validates more than
//!   the preamble, agree on the contract before changing these tests.
//!
//! Do not implement the parser in this file.

#[cfg(test)]
mod tests {
    use crate::error::{Denied, Error};
    use crate::preamble::{parse, parse_inner, Preamble, PREAMBLE_LEN as SPEC_PREAMBLE_LEN};

    const PREAMBLE_LEN: usize = 0x40;
    const MAX_HEADER_LEN: u32 = 1 << 20;
    const MAX_SLOTS_LEN: u32 = 4 << 20;
    const MAX_POLICY_LEN: u32 = 1 << 20;
    const MIN_CHUNK_SIZE: u64 = 4 << 10;
    const MAX_CHUNK_SIZE: u64 = 64 << 20;

    // SPEC.md §1: every field is populated with a valid value.
    // UUID bytes use version 7 and the RFC 4122 variant.
    fn valid() -> [u8; PREAMBLE_LEN] {
        let mut bytes = [0u8; PREAMBLE_LEN];

        bytes[0x00..0x04].copy_from_slice(b"SFIT");
        bytes[0x04..0x06].copy_from_slice(&0x0001u16.to_le_bytes());
        bytes[0x06..0x08].copy_from_slice(&0x0001u16.to_le_bytes());
        bytes[0x08..0x0C].copy_from_slice(&0u32.to_le_bytes());
        bytes[0x0C..0x10].copy_from_slice(&0u32.to_le_bytes());
        bytes[0x10..0x14].copy_from_slice(&0u32.to_le_bytes());
        bytes[0x14..0x18].copy_from_slice(&0u32.to_le_bytes());
        bytes[0x18..0x20].copy_from_slice(&0u64.to_le_bytes());
        bytes[0x20..0x28].copy_from_slice(&MIN_CHUNK_SIZE.to_le_bytes());

        // UUIDv7: version nibble 7 at byte 6; RFC variant 10 at byte 8.
        bytes[0x28..0x38].fill(0);
        bytes[0x2E] = 0x70;
        bytes[0x30] = 0x80;

        // 0x38..0x40 is RESERVED and must remain zero.
        bytes
    }

    fn set_u16(bytes: &mut [u8; PREAMBLE_LEN], offset: usize, value: u16) {
        bytes[offset..offset + 2].copy_from_slice(&value.to_le_bytes());
    }

    fn set_u32(bytes: &mut [u8; PREAMBLE_LEN], offset: usize, value: u32) {
        bytes[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
    }

    fn set_u64(bytes: &mut [u8; PREAMBLE_LEN], offset: usize, value: u64) {
        bytes[offset..offset + 8].copy_from_slice(&value.to_le_bytes());
    }

    fn assert_error(input: &[u8], expected: Error) {
        assert_eq!(parse_inner(input).unwrap_err(), expected);
    }

    #[test]
    fn an_empty_preamble_is_refused() {
        assert_error(&[], Error::ShortInput);
    }

    #[test]
    fn a_preamble_shorter_than_64_bytes_is_refused() {
        assert_error(&valid()[..63], Error::ShortInput);
    }

    #[test]
    fn exactly_64_valid_preamble_bytes_are_accepted() {
        assert!(parse_inner(&valid()).is_ok());
    }

    #[test]
    fn a_file_that_does_not_start_with_sfit_is_refused() {
        let mut bytes = valid();
        bytes[0] = 0x00;
        assert_error(&bytes, Error::BadMagic);
    }

    #[test]
    fn the_tifs_end_magic_is_not_accepted_as_start_magic() {
        let mut bytes = valid();
        bytes[0..4].copy_from_slice(b"TIFS");
        assert_error(&bytes, Error::BadMagic);
    }

    #[test]
    fn an_unsupported_version_above_current_is_refused() {
        let mut bytes = valid();
        set_u16(&mut bytes, 0x04, 0x0002);
        assert_error(&bytes, Error::BadVersion);
    }

    #[test]
    fn a_zero_version_is_refused() {
        let mut bytes = valid();
        set_u16(&mut bytes, 0x04, 0x0000);
        assert_error(&bytes, Error::BadVersion);
    }

    #[test]
    fn a_nonzero_first_reserved_byte_is_refused() {
        let mut bytes = valid();
        bytes[0x38] = 1;
        assert_error(&bytes, Error::ReservedNonZero);
    }

    #[test]
    fn a_nonzero_last_reserved_byte_is_refused() {
        let mut bytes = valid();
        bytes[0x3F] = 1;
        assert_error(&bytes, Error::ReservedNonZero);
    }

    #[test]
    fn flag_bit_eight_is_refused() {
        let mut bytes = valid();
        set_u32(&mut bytes, 0x08, 1 << 8);
        assert_error(&bytes, Error::UnknownFlags);
    }

    #[test]
    fn flag_bit_thirty_one_is_refused() {
        let mut bytes = valid();
        set_u32(&mut bytes, 0x08, 1 << 31);
        assert_error(&bytes, Error::UnknownFlags);
    }

    #[test]
    fn all_eight_known_flag_bits_are_accepted() {
        let mut bytes = valid();
        set_u32(&mut bytes, 0x08, 0x0000_00FF);
        assert!(parse_inner(&bytes).is_ok());
    }

    #[test]
    fn header_length_at_the_cap_is_accepted() {
        let mut bytes = valid();
        set_u32(&mut bytes, 0x0C, MAX_HEADER_LEN);
        assert!(parse_inner(&bytes).is_ok());
    }

    #[test]
    fn header_length_above_the_cap_is_refused() {
        let mut bytes = valid();
        set_u32(&mut bytes, 0x0C, MAX_HEADER_LEN + 1);
        assert_error(&bytes, Error::LengthCap);
    }

    #[test]
    fn slots_length_above_the_cap_is_refused() {
        let mut bytes = valid();
        set_u32(&mut bytes, 0x10, MAX_SLOTS_LEN + 1);
        assert_error(&bytes, Error::LengthCap);
    }

    #[test]
    fn policy_length_above_the_cap_is_refused() {
        let mut bytes = valid();
        set_u32(&mut bytes, 0x14, MAX_POLICY_LEN + 1);
        assert_error(&bytes, Error::LengthCap);
    }

    #[test]
    fn a_u32_max_header_length_is_refused() {
        let mut bytes = valid();
        set_u32(&mut bytes, 0x0C, u32::MAX);
        assert_error(&bytes, Error::LengthCap);
    }

    #[test]
    fn a_chunk_size_below_the_floor_is_refused() {
        let mut bytes = valid();
        set_u64(&mut bytes, 0x20, MIN_CHUNK_SIZE - 1);
        assert_error(&bytes, Error::ChunkSize);
    }

    #[test]
    fn a_chunk_size_at_the_floor_is_accepted() {
        let mut bytes = valid();
        set_u64(&mut bytes, 0x20, MIN_CHUNK_SIZE);
        assert!(parse_inner(&bytes).is_ok());
    }

    #[test]
    fn a_chunk_size_at_the_ceiling_is_accepted() {
        let mut bytes = valid();
        set_u64(&mut bytes, 0x20, MAX_CHUNK_SIZE);
        assert!(parse_inner(&bytes).is_ok());
    }

    #[test]
    fn a_chunk_size_above_the_ceiling_is_refused() {
        let mut bytes = valid();
        set_u64(&mut bytes, 0x20, MAX_CHUNK_SIZE + 1);
        assert_error(&bytes, Error::ChunkSize);
    }

    #[test]
    fn a_zero_chunk_size_is_refused() {
        let mut bytes = valid();
        set_u64(&mut bytes, 0x20, 0);
        assert_error(&bytes, Error::ChunkSize);
    }

    #[test]
    fn all_three_lengths_near_u32_max_are_refused() {
        let mut bytes = valid();
        set_u32(&mut bytes, 0x0C, u32::MAX);
        set_u32(&mut bytes, 0x10, u32::MAX);
        set_u32(&mut bytes, 0x14, u32::MAX);
        assert!(matches!(
            parse_inner(&bytes),
            Err(Error::LengthCap) | Err(Error::SectionRange)
        ));
    }

    // Row 24 of M1-SACHIN.md. Written once Prince's serializer landed:
    // `Preamble::to_bytes(&self) -> [u8; PREAMBLE_LEN]`.
    #[test]
    fn parsing_a_serialized_preamble_returns_the_original_value() {
        let original = parse_inner(&valid()).expect("the valid() helper must parse");
        let round_tripped = parse_inner(&original.to_bytes()).expect("serialized form must parse");
        assert_eq!(original, round_tripped);
        assert_eq!(original.to_bytes(), valid());
    }

    // The locally declared PREAMBLE_LEN must agree with the crate's own constant,
    // otherwise every offset in this file is being checked against the wrong layout.
    #[test]
    fn the_local_preamble_length_matches_the_crate_constant() {
        assert_eq!(PREAMBLE_LEN, SPEC_PREAMBLE_LEN);
    }

    // The public entry point must not leak which check failed (SPEC.md §10).
    #[test]
    fn the_public_parser_reports_only_denied() {
        assert_eq!(parse(&[]), Err(Denied));
        let mut bytes = valid();
        bytes[0] = 0x00;
        assert_eq!(parse(&bytes), Err(Denied));
    }

    // A parsed preamble is a plain value; constructing one directly and serializing
    // it must produce the same bytes the parser accepts.
    #[test]
    fn a_hand_built_preamble_serializes_to_an_acceptable_form() {
        let built = Preamble {
            version: 0x0001,
            suite: 0x0001,
            flags: 0,
            header_len: 0,
            slots_len: 0,
            policy_len: 0,
            payload_len: 0,
            chunk_size: MIN_CHUNK_SIZE,
            container_id: [0u8; 16],
        };
        assert!(parse_inner(&built.to_bytes()).is_ok());
    }
}
