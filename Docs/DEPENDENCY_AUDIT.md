# Cryptographic dependencies — pinned versions, MSRV constraint, audit status

**Lane:** M1 L2 (Kavy) · **Date:** 2026-12-08
**Decision:** versions resolved and verified; crates **remain disabled** until M2.
**Status of the versions below: verified, not guessed.** Every version in the
table was resolved and compiled together on 2026-12-08 in an isolated crate.

---

## 1. The finding that matters

**At default version ranges, this dependency set does not satisfy the project's
own MSRV.**

| Crate | Newest at time of writing | Declares |
|---|---|---|
| `ed25519-dalek` | 2.2.0 | `rust-version = "1.81"` |
| `zeroize` | 1.9.2 | `rust-version = "1.85"` |

`Cargo.toml` declares `rust-version = "1.80"`, and CI has a job that builds on
1.80 specifically to prove that claim. Enabling these nine with ordinary caret
ranges makes that job fail on its first run — not because the code is wrong, but
because the MSRV promise and the ecosystem have drifted apart.

**Resolution chosen: pin the two offenders exactly and keep MSRV at 1.80.**
Verified to resolve and build: 66 transitive crates, nothing declaring above
1.65.

## 2. The exact block to paste into `[workspace.dependencies]` in M2

```toml
sha2             = "0.10"      # 0.10.9 resolved
hkdf             = "0.12"      # 0.12.4
aes-gcm          = "0.10"      # 0.10.3
chacha20poly1305 = "0.10"      # 0.10.1
hpke             = "0.12"      # 0.12.0  — see §4, no published audit
argon2           = "0.5"       # 0.5.3
subtle           = "2.5"       # 2.6.1 resolved; do NOT pin =2.5.0, hpke needs 2.6
ed25519-dalek    = "=2.1.1"    # EXACT: 2.2.0 requires Rust 1.81 > our MSRV 1.80
zeroize          = "=1.8.1"    # EXACT: 1.9.2 requires Rust 1.85 > our MSRV 1.80
```

Two traps found while verifying this, both of which cost an hour to find and
thirty seconds to avoid:

- **`subtle` must stay a caret range.** Pinning `=2.5.0` fails to resolve: `hpke`
  requires 2.6. The lockfile lands on 2.6.1.
- **The two exact pins are load-bearing.** Remove either `=` and the next
  `cargo update` silently breaks the MSRV job, with an error that points at the
  compiler version rather than at the change that caused it.

## 3. Why they are not enabled yet

`M1-KAVY.md` contradicted itself: Part 3 says to enable the nine one at a time,
while the task prompt at the end of the same card says *"Do not add any
cryptography dependencies yet."* The contradiction was resolved in favour of
**not enabling**, for reasons that outlive the card:

- No code in M1 or M2 calls any of them. `CLAUDE.md` requires a dependency to be
  named and justified; "a card listed it" is not a justification.
- Nine unused crypto crates make `cargo audit` report advisories against code
  that never executes. An audit channel full of irrelevant findings is one the
  team learns to skim.
- `hpke` has **no published audit** and sits on the device-binding path. Adopting
  it before that review happens (M4) inverts the order the review exists for.
- Exact pins block automated security updates. Carrying that from December to
  March, for crates nothing calls, is cost with no matching benefit.

What enabling would have uniquely proven — that the set builds on Windows at
1.80 — is the one thing still outstanding. It is cheap to get: the first M2 build
after pasting the block above runs that exact check in CI.

## 4. The table

| Crate | Pin | Used for | Published audit |
|---|---|---|---|
| `sha2` | `0.10` | Merkle tree, transcript prehash | No dedicated audit. No advisory on record. |
| `hkdf` | `0.12` | `share_licence`, `KEK` derivation | No dedicated audit. Thin wrapper over `hmac`. |
| `aes-gcm` | `0.10` | AEAD, suite `0x0001` | **Yes** — NCC Group, Feb 2020, MobileCoin-sponsored. |
| `chacha20poly1305` | `0.10` | AEAD, suite `0x0002` | **Yes** — same NCC Group report. |
| `ed25519-dalek` | `=2.1.1` | Container signature, Ed25519ph (ADR 0014) | **Yes** — Quarkslab audited the dalek libraries; Cure53 published a separate Ed25519 report. Must be ≥2.0: RUSTSEC-2022-0093 is a signing-oracle flaw in 1.x. |
| `hpke` | `0.12` | Sealing `share_device_r` to a device key | **None found. Highest-risk entry here.** |
| `argon2` | `0.5` | Passphrase slots | No crate audit; algorithm is the PHC winner (RFC 9106). |
| `subtle` | `2.5` | Constant-time tag and token comparison | Covered by the Quarkslab dalek review. |
| `zeroize` | `=1.8.1` | Wiping key material on drop | No dedicated audit. Small, widely reviewed. |

## 5. Carried into M4

**`hpke` needs a decision before it is adopted**, not after. Either find a
published review, or write an ADR accepting the risk that states what the
fallback is if one surfaces. It is the only crate here with nothing behind it,
and it is the one that makes a copied container inert.

## 6. Sources

- NCC Group, *RustCrypto AES-GCM and ChaCha20+Poly1305 implementation review*, 2020-02-12
- Quarkslab, *Security audit of dalek libraries*
- Cure53, *Pentest report: Ed25519*
- RustSec advisory RUSTSEC-2022-0093
- Resolution and build verified locally, 2026-12-08, cargo 1.97.0
