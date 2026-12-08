# Cryptographic dependencies — pinned versions and audit status

**Lane:** M1 L2 (Kavy) · **Date:** 2026-12-08 · **Status:** table complete, crates not yet enabled

`CLAUDE.md` requires that a dependency be named and justified before it is added,
and `M1-KAVY.md` asks for the exact pinned version and whether the crate has a
published security audit. That table is below.

## Current state

**All nine remain commented out in `[workspace.dependencies]`.** The workspace
builds with zero external crates today, which is why `cargo test` runs offline
and the MSRV job is cheap.

`M1-KAVY.md` contradicts itself on this point: Part 3 says to uncomment them one
at a time, while the task prompt at the end of the same card says *"Do not add
any cryptography dependencies yet. Do not write any implementation code."* The
tree has been left dependency-free, because nothing in M1 has a use for a cipher
and an unused dependency is an unreviewed attack surface. **Uncommenting is the
first task of M2**, one crate at a time with `cargo build` between each.

## The table

| Crate | Pinned | Used for | Published audit |
|---|---|---|---|
| `sha2` | `0.10` | Merkle tree, transcript prehash | No dedicated audit. Widely used; RustCrypto hashes have had no advisory. |
| `hkdf` | `0.12` | `share_licence`, `KEK` derivation | No dedicated audit. Thin wrapper over `hmac`. |
| `aes-gcm` | `0.10` | AEAD, suite `0x0001` | **Yes** — NCC Group, Feb 2020, sponsored by MobileCoin. |
| `chacha20poly1305` | `0.10` | AEAD, suite `0x0002` | **Yes** — same NCC Group report. |
| `ed25519-dalek` | `2.1` | Container signature (Ed25519ph, ADR 0014) | **Yes** — Quarkslab audited the dalek libraries; Cure53 published a separate Ed25519 report. **Pin ≥ 2.0**: RUSTSEC-2022-0093 is a signing-oracle issue affecting 1.x. |
| `hpke` | `0.12` | Sealing `share_device_r` to a device key | **No published audit found.** Highest-risk entry in this table — review before M4 and record the decision. |
| `argon2` | `0.5` | Passphrase slots | No dedicated audit for the Rust crate; the algorithm is the PHC winner (RFC 9106). |
| `subtle` | `2.5` | Constant-time tag and token comparison | Covered by the Quarkslab dalek review. |
| `zeroize` | `1.7` | Wiping key material on drop | No dedicated audit. Small, widely reviewed. |

Pin exact minors. No `*`, no caret range nobody has read.

## Notes for whoever enables these

**`hpke` is the one to look at properly.** It is the only crate here with no
audit at all, and it sits directly on the path that makes a container inert off
an enrolled device. Before M4, either find a review, or record in an ADR why the
risk is accepted and what the fallback is.

**`ed25519-dalek` must be 2.x.** The 1.x API allowed a caller to pass a public
key that did not match the signing key, which leaks the private key over repeated
signatures (RUSTSEC-2022-0093). 2.x removed that API shape. The project signs
only on the server, which narrows exposure, but there is no reason to take it.

**`cargo audit` runs in CI** and will flag any advisory filed against these
versions after this table was written. The table is a point-in-time record; CI is
the live check.

## Sources

- NCC Group, *RustCrypto AES-GCM and ChaCha20+Poly1305 implementation review*, 2020-02-12
- Quarkslab, *Security audit of dalek libraries*
- Cure53, *Pentest report: Ed25519*
- RustSec advisory RUSTSEC-2022-0093
