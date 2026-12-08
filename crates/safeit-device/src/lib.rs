#![forbid(unsafe_code)]

//! Device fingerprint, keystore abstraction and offline cache.
//!
//! Stub crate: the workspace skeleton exists so that dependency directions are
//! enforced by Cargo from the first commit (M1 lane L2). Implementation lands
//! in M4.

/// Placeholder so the crate has a public item and documentation builds.
pub const MODULE: &str = "safeit-device";

#[cfg(test)]
mod tests {
    #[test]
    fn crate_is_wired_into_the_workspace() {
        assert_eq!(super::MODULE, "safeit-device");
    }
}
