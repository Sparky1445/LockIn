//! Normative resource limits for untrusted SafeIT container fields.
//!
//! These caps are checked before downstream code allocates memory. Raising one changes the
//! parser's resource-exhaustion boundary and therefore requires an explicit format review.

/// Maximum cleartext public-header size: 1 MiB bounds attacker-controlled metadata allocation.
pub const MAX_HEADER_LEN: u32 = 1 << 20;

/// Maximum key-slot section size: 4 MiB bounds attacker-controlled wrapped-key metadata.
pub const MAX_SLOTS_LEN: u32 = 4 << 20;

/// Maximum sealed-policy size: 1 MiB bounds attacker-controlled policy allocation.
pub const MAX_POLICY_LEN: u32 = 1 << 20;

/// Minimum plaintext bytes per chunk: 4 KiB avoids pathological tiny-chunk overhead.
pub const MIN_CHUNK_SIZE: u64 = 4 << 10;

/// Maximum plaintext bytes per chunk: 64 MiB bounds per-chunk processing and buffering.
pub const MAX_CHUNK_SIZE: u64 = 64 << 20;

/// Maximum chunk count, one below 2^32.
///
/// SPEC v0.1 encoded the chunk index and count as LE32 with this cap at `1 << 32`, so
/// `aad(i = 0, n = 2^32)` wrapped to `aad(i = 0, n = 0)` — a collision inside the very
/// field meant to defend against truncation. v0.2 widened both to LE64 *and* kept this
/// cap one below the power of two, so the ambiguity cannot return if the encoding is
/// ever narrowed again.
pub const MAX_CHUNKS: u64 = (1u64 << 32) - 1;

/// Compile-time guard on the value above.
///
/// Prince's original version of this was a `#[test]`. Clippy pointed out that the
/// expression is constant, and moving it into a `const` block is strictly stronger:
/// a `#[test]` only fails when somebody runs the suite, whereas this fails the
/// build itself. The invariant can never be violated even temporarily.
const _: () = {
    assert!(MAX_CHUNKS < (1u64 << 32));
    assert!(MAX_CHUNKS == (1u64 << 32) - 1);
};

#[cfg(test)]
mod tests {
    use super::{
        MAX_CHUNKS, MAX_CHUNK_SIZE, MAX_HEADER_LEN, MAX_POLICY_LEN, MAX_SLOTS_LEN, MIN_CHUNK_SIZE,
    };

    /// Kept as a runtime test as well so the guarantee is visible in the test
    /// output that goes into the report, not only in a successful compile.
    #[test]
    fn max_chunks_is_strictly_below_the_le32_wraparound() {
        const { assert!(MAX_CHUNKS < (1u64 << 32)) };
        assert_eq!(MAX_CHUNKS, (1u64 << 32) - 1);
    }

    /// Every cap must match SPEC §1 exactly. A silent edit here would widen the
    /// parser's resource boundary without anything going red.
    #[test]
    fn every_limit_matches_the_specification() {
        assert_eq!(MAX_HEADER_LEN, 1 << 20, "MAX_HEADER_LEN is 1 MiB");
        assert_eq!(MAX_SLOTS_LEN, 4 << 20, "MAX_SLOTS_LEN is 4 MiB");
        assert_eq!(MAX_POLICY_LEN, 1 << 20, "MAX_POLICY_LEN is 1 MiB");
        assert_eq!(MIN_CHUNK_SIZE, 4 << 10, "MIN_CHUNK_SIZE is 4 KiB");
        assert_eq!(MAX_CHUNK_SIZE, 64 << 20, "MAX_CHUNK_SIZE is 64 MiB");
    }

    /// The chunk range must be non-empty and the floor below the ceiling, or the
    /// range check in `parse_inner` would refuse every possible value.
    #[test]
    fn the_chunk_size_range_is_usable() {
        const { assert!(MIN_CHUNK_SIZE < MAX_CHUNK_SIZE) };
    }
}
