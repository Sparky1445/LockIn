# Prince — M1 Preamble Parser

This folder contains the `safeit-format` crate files for the M1 Prince task.

## Integration

Copy `crates/safeit-format/` into the team's Cargo workspace after Kavy's workspace branch is available. Add this crate to the workspace members in the root `Cargo.toml` (do not replace the team's root workspace manifest).

## Checks

From the completed workspace root:

```sh
cargo fmt --all --check
cargo test -p safeit-format
cargo clippy -p safeit-format --all-targets -- -D warnings
```

This package has no external dependencies. `Denied` intentionally carries no parse-specific detail; generation/attachment of an opaque random reference belongs at the outer request boundary, where the project's randomness facilities are available.
