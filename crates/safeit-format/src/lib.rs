#![forbid(unsafe_code)]

//! Container layout, streaming I/O, Merkle tree and the typestate guard.
//!
//! Stub crate: the workspace skeleton exists so that dependency directions are
//! enforced by Cargo from the first commit (M1 lane L2). The preamble parser
//! lands next, in M1 lane L1.

/// Placeholder so the crate has a public item and documentation builds.
pub const MODULE: &str = "safeit-format";

#[cfg(test)]
mod tests {
    #[test]
    fn crate_is_wired_into_the_workspace() {
        assert_eq!(super::MODULE, "safeit-format");
    }
}
