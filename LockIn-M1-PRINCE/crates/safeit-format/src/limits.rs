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

/// Maximum chunk count. One below 2^32 prevents the LE32 count from wrapping 2^32 to zero,
/// which would make the chunk-AAD count ambiguous and weaken truncation/reordering protection.
pub const MAX_CHUNKS: u64 = (1u64 << 32) - 1;

#[cfg(test)]
mod tests {
    use super::MAX_CHUNKS;

    #[test]
    fn max_chunks_is_strictly_below_the_le32_wraparound() {
        assert!(MAX_CHUNKS < (1u64 << 32));
        assert_eq!(MAX_CHUNKS, (1u64 << 32) - 1);
    }
}
