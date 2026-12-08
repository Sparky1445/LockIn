#![forbid(unsafe_code)]

//! Rights model and policy evaluation.
//!
//! Stub crate: the workspace skeleton exists so that dependency directions are
//! enforced by Cargo from the first commit (M1 lane L2). Implementation lands
//! in M5.

/// Placeholder so the crate has a public item and documentation builds.
pub const MODULE: &str = "safeit-policy";

#[cfg(test)]
mod tests {
    #[test]
    fn crate_is_wired_into_the_workspace() {
        assert_eq!(super::MODULE, "safeit-policy");
    }
}
