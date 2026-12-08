#![forbid(unsafe_code)]

//! `safeit` — development and demonstration harness.
//!
//! Subcommands arrive with the modules that back them: `pack` and `open` in M6,
//! `enrol` in M4. Today it only reports which crates the binary links, which is
//! enough to prove the binary target builds and the dependency graph resolves.

fn main() {
    println!("safeit {} — M1 skeleton", env!("CARGO_PKG_VERSION"));
    println!(
        "crates linked: {}, {}, {}, {}",
        safeit_format::MODULE,
        safeit_crypto::MODULE,
        safeit_policy::MODULE,
        safeit_device::MODULE,
    );
}
