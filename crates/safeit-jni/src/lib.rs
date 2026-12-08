//! Java-to-Rust bridge. Retained but **not on the v1 path** (ADR 0013).
//!
//! This is the only crate in the workspace permitted to contain `unsafe`, and
//! every `unsafe` block must carry a written safety argument. It deliberately
//! does not use `#![forbid(unsafe_code)]`; `deny` is set instead so that an
//! `unsafe` block is a conscious, reviewed exception rather than an accident.
//!
//! Stub crate: implementation is out of scope for v1.
#![deny(unsafe_op_in_unsafe_fn)]

/// Placeholder so the crate has a public item and documentation builds.
pub const MODULE: &str = "safeit-jni";

#[cfg(test)]
mod tests {
    #[test]
    fn crate_is_wired_into_the_workspace() {
        assert_eq!(super::MODULE, "safeit-jni");
    }
}
