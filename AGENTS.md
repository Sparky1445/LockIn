# AGENTS.md — SafeIT project brief for language models

**You are reading the only file you need to read before starting work on this repository.**

This file exists because `Docs/` contains 22 documents and 22 companion context files, roughly
6,700 lines. Reading all of them to answer one task wastes most of your context window on material
irrelevant to that task. This file carries every fact you need to begin, and tells you the exact
document to open when you need more.

**Status of this file:** derived from `Docs/CLAUDE.md` v0.2, `Docs/SPEC.md` v0.2,
`Docs/MODULE_PLAN.md` v3.0, `Docs/ARCHITECTURE.md`, `Docs/GLOSSARY.md` and `Docs/GUIDE_FACTS.md`.
Last reconciled against the repository on **3 December 2026**.

---

## 0. Your reading contract

Read this file fully. Then:

- **Do not read `Docs/` wholesale.** Open a specific document only when §11 of this file names it
  for the task you were given, or when you need a number this file does not carry.
- **When this file and a document in `Docs/` disagree, the document wins and this file is stale.**
  Say so in your reply so a human can fix it. The one exception is §3 below (repository state),
  which several documents describe inaccurately for reasons §3 explains.
- **Authority order:** `Docs/CLAUDE.md` outranks everything except `Docs/WEEKLY_PLAN.md`, which
  outranks it on anything schedule-related. `Docs/MODULE_PLAN.md` v3.0 supersedes both on the
  calendar.
- If you were given a task card from `WorkSplits/`, that card is your task definition. This file
  is the background it assumes.

---

## 1. What SafeIT is

SafeIT wraps any file — PDF, DOCX, video, anything — into a `.sfit` container that is:

- **cryptographically inert off an enrolled device** — a copy on an unenrolled machine cannot be
  decrypted, because the key material it needs is not there and cannot be derived there
- **tamper-evident** — any modification is detectable
- **time-limited** — access expires by cryptographic construction, not by a date comparison
- **remotely revocable per recipient** — withdrawing one recipient does not affect the others
- **forensically watermarked** — a leaked page is attributable to the recipient who opened it

Final-year B.Tech CSE major project. Team of five.

### What SafeIT explicitly does NOT claim

**A file cannot be prevented from being copied, screenshotted, or photographed.** That is
impossible on hardware the user controls.

Never write a comment, documentation line, commit message, variable name, or UI string implying
otherwise. It is factually wrong and it destroys the project's central argument, which is that it
is honest about this boundary where commercial DRM is not. The claim is about what a copy is
*worth*, not about preventing one.

Likewise: **revocation and expiry are forward-acting.** They cause the *next* open to fail. A file
already open on someone's screen cannot be killed mid-session — doing so would require a
client-side boolean poll, which invariant 2 forbids. Write "the next open fails", never
"terminated", "instantly revoked", or "the open file dies".

---

## 2. Repository state — read this before you look for code

**There is no Rust code in this repository.** As of 3 December 2026 the repository contains four
commits, all dated 19 November 2026, all documentation:

```
Docs/          22 documents + Docs/Context/ (22 companion files)
WorkSplits/    week-by-week task cards, one file per person
```

`git ls-files` returns **zero** `.rs` files and **no `Cargo.toml`**. There is no `crates/`
directory, no `server/`, no `viewer/`, no `tests/vectors/`, and no `docs/adr/`.

**Several documents will tell you otherwise. They are wrong about the present tense, not lying.**
`Docs/GUIDE_FACTS.md` describes a six-crate workspace with "142 tests green", marked fidelity C
(verified by execution). That was true on 3 September 2026, in a working environment that was
subsequently lost and had never been pushed. `Docs/CLAUDE.md` §"Repository layout" and
§"Commands" describe the same absent workspace.

**Consequences for you:**

- If a task says "modify `preamble.rs`", the file does not exist. Say so and offer to create it
  from `Docs/SPEC.md` §1, rather than hallucinating its current contents.
- Never claim to have read a source file in this repository. There are none.
- `cargo` commands quoted in `Docs/CLAUDE.md` cannot run yet.
- The first person to build the workspace should follow
  `WorkSplits/Week1(19Nov - 26Nov)/M1-KAVY.md`.

---

## 3. Tech stack — exact versions

| Layer | Technology | Version |
|---|---|---|
| Core format and all cryptography | Rust | 1.98.1, edition 2021, **MSRV 1.80** |
| Encrypter app (sender GUI) | Rust + `egui` | — |
| Decipher app (viewer GUI) | Rust + `egui` | — |
| Policy server | Java + **Javalin**, SQLite via JDBC, **no ORM** | Java 25 LTS, Javalin 7.2.3 |
| Cryptographic primitives | RustCrypto crates only | see below |
| Build / CI | Cargo workspace, GitHub Actions | — |

**Crypto dependencies, all RustCrypto:** `aes-gcm`, `chacha20poly1305`, `aes-gcm-siv`, `hkdf`,
`hpke`, `argon2`, `ed25519-dalek`, `sha2`, `zeroize`, `subtle`, plus `ciborium` (CBOR), `serde`,
`uuid`, `clap`, `thiserror`.

**Retired — never propose these.** Spring Boot, Axum, Tauri, pdf.js, PostgreSQL, Docker, TPM 2.0.
Each was cut deliberately (ADR 0013 and the adversarial review). If a document mentions them it is
stale. Javalin + SQLite replaced Spring + Postgres; `egui` replaced Tauri; pack-time PNG
rasterisation replaced pdf.js.

**Never implement a cryptographic primitive.** Compose the crates above. If a task appears to
require a custom cipher, PRNG, padding scheme, or KDF, stop and say so.

---

## 4. Architecture

Three deployable components:

```
┌─────────────────┐   ┌─────────────────┐   ┌──────────────────────────┐
│ Encrypter app   │   │ Decipher app    │   │ Policy server            │
│ Rust + egui     │   │ Rust + egui     │   │ Java, Javalin + SQLite   │
│ packs .sfit     │   │ opens .sfit     │   │ holds issuer_sk,         │
│                 │   │                 │   │ server_root_cid          │
└─────────────────┘   └─────────────────┘   └──────────────────────────┘
```

The policy server **never sees a file, a plaintext, or a CEK.** It holds keys, policy and
parameters, and issues a signed **Sealed Recipe**.

### The six crates and their allowed dependency direction

| Crate | Responsibility |
|---|---|
| `safeit-format` | Container layout, streaming I/O, Merkle tree, typestate guard |
| `safeit-crypto` | Suite registry, split-key KDF, Sealed Recipe, key hygiene |
| `safeit-policy` | Rights model and evaluation engine |
| `safeit-device` | Fuzzy fingerprint, keystore abstraction, offline cache |
| `safeit-jni` | Java↔Rust bridge — retained but **NOT on the v1 path** (ADR 0013); the only crate permitted `unsafe` |
| `safeit-cli` | `safeit` dev and demo harness |

```
format  → nothing internal
crypto  → format
policy  → nothing internal
device  → crypto
jni, cli → everything
```

**`safeit-format` must never depend on `safeit-device` or `safeit-policy`.** Enforce this in
`Cargo.toml`, not by convention.

`#![forbid(unsafe_code)]` in every crate except `safeit-jni`.

> `safeit-core` is **shorthand for the four core crates**, never a crate name. Never create it.
> `safeit-license` does not exist; it was folded into `safeit-device`.

### The seven server endpoints — one Javalin service, six SQLite tables

| Endpoint | Method | Returns |
|---|---|---|
| `/v1/enrol` | POST | `device_id`, `pk_fpr`, `enrolled_at` |
| `/v1/recipients/{id}/devices` | GET | device list |
| `/v1/containers` | POST | the **Sealed Recipe** |
| `/v1/containers/{cid}/sign` | POST | 64-byte Ed25519 signature |
| `/v1/licence` | POST | epoch shares, HPKE-sealed to the device key |
| `/v1/revoke` | POST | `{revoked_at, effective_from_epoch}` |
| `/v1/audit/{cid}` | GET | hash-chained entries + server signature |

**Every failure on every endpoint is byte-identical:**
`HTTP 403 {"err": "denied", "ref": "<opaque random>"}`. `ref` is **not** derived from the
container ID or anything the client holds.

---

## 5. The key hierarchy — memorise this before writing any crypto

```
CEK               = OsRng(32)                       one RANDOM key per container
share_device_r    = OsRng(32), HPKE-sealed to recipient r's device key, lives in the .sfit
share_licence_r_e = HKDF(server_root_cid, "safeit/v1/epoch" ‖ cid ‖ device_id_r ‖ LE64(e))
                    -- server-side only; server_root_cid NEVER leaves the server
KEK_{r,e}         = HKDF(kdf_salt, share_device_r ‖ share_licence_r_e,
                         "safeit/v1/kek" ‖ cid ‖ recipient_r ‖ LE64(e))
slot_{r,e}        = AEAD(KEK_{r,e}, nonce, aad = cid ‖ recipient_r ‖ slot_type ‖ LE64(e), CEK)
```

Shares are **per recipient and per epoch**. That is precisely what makes per-recipient revocation
work and expiry cryptographic rather than a comparison.

```
EPOCH_COUNT = 32                                     fixed
epoch_len   = max(3600, ceil(window / EPOCH_COUNT))  seconds, one-hour floor
e(t)        = floor((t − not_before) / epoch_len)    0 ≤ e ≤ 31
```

`issuer_sk` lives **only on the server** (ADR 0012). Clients never sign. The reason a compromised
Decipher cannot mint containers is that it cannot sign — not the Cargo feature flag. State it that
way; the feature-flag argument was verified false as originally built.

**Crypto rules:**

- Domain-separate every derived key with a label from `safeit_crypto::labels`. Never inline a
  label string. One key, one purpose.
- Nonces are a deterministic counter over a fresh per-container CEK. **If you touch re-encryption
  or in-place edit, the CEK must rotate** — reusing a (key, nonce) pair destroys AES-GCM entirely.
- Constant-time comparison (`subtle::ConstantTimeEq`) for every tag, MAC and token.
- Unknown crypto suite → refuse. Never fall back to an older suite; that is a downgrade attack.
- Key material never reaches a log, a `Debug` impl, a panic message, or a `String`. `Secret32`'s
  `Debug` prints `<redacted>`.

---

## 6. Format constants

Endianness is **little-endian everywhere**. The preamble is a **fixed `0x40` bytes**; everything
variable-length follows it.

```
MAGIC      = "SFIT"   at offset 0x0000, 4 bytes
END_MAGIC  = "TIFS"   last 4 bytes of the file — makes truncation detectable

MAX_HEADER_LEN = 1 << 20   = 1 MiB
MAX_SLOTS_LEN  = 4 << 20   = 4 MiB
MAX_POLICY_LEN = 1 << 20   = 1 MiB
MIN_CHUNK_SIZE = 4 << 10   = 4 KiB
MAX_CHUNK_SIZE = 64 << 20  = 64 MiB
MAX_CHUNKS     = (1 << 32) - 1
```

Signature transcript:
`"safeit/v1/container-sig" ‖ preamble(0x00..0x40) ‖ PUBLIC_HEADER`

Chunk AAD uses **LE64 for both the index and the count**. SPEC v0.1 used LE32 while `MAX_CHUNKS`
was `1 << 32`; v0.2 fixed both.

---

## 7. The six invariants — code violating these is wrong even if it compiles

**1. Verify before you parse.** The signature check precedes any semantic interpretation of
container bytes. Enforced at the type level in `safeit-format::typestate`: `UnverifiedContainer`
cannot decrypt, and only `verify_signature()` produces something that can. Never add a method that
bypasses the chain.

**2. Decryption capability is cryptographic, never conditional.** Never write
`if (licence_valid) { decrypt() }`. Without the epoch licence share, `KEK_{r,e}` does not form and
the CEK does not unwrap. An attacker who patches out a check is left holding a wrong key, not an
open door. **Any function returning `bool` that gates access to the CEK is a design bug — report
it rather than writing it.**

> State this precisely. The split key gates *whether you get a key at all*. It does **not** gate
> individual rights: once the CEK exists, `rights`, `max_opens` and `device_limit` are ordinary
> comparisons on the attacker's machine and are defeated by a tier-2 attacker. Do not overclaim.

**3. Nothing secret crosses a process or language boundary in the clear.** The server HPKE-seals
its licence response **to the device key**; any relaying layer passes an opaque blob it cannot
open. `getKey()`, `decryptAll()` and `isLicenceValid()` must not exist.

**4. Every length read from a file is hostile until bounds-checked.** Check against
`safeit_format::limits` *before* allocating. All offset arithmetic uses `checked_add` /
`checked_mul`. No `read_to_end` on user input — stream it.

**5. Fail closed, and fail silently.** Unimplemented paths return an error, never a permissive
default. Externally there is exactly **one** failure — `Denied` plus an opaque reference code.
Internal variants exist for logs only. Distinct user-facing errors turn the container into a
decryption oracle. **This includes the UI:** "expired" must not get a screen distinguishable from
"wrong device".

**6. No check that cannot fail.** The adversarial review found three green signals that were green
only because they could not go red: a CI step `|| true`'d over a test target that did not exist, a
test whose body was an empty block, and a feature flag referenced by zero lines of code. A check
that cannot fail is worse than no check, because it will be trusted. **If you add a gate, add the
failing case that proves it works.**

If a task appears to require violating any invariant, **stop and ask**. Do not work around it.

---

## 8. Hard prohibitions — never emit these

| Never write | Why | Write instead |
|---|---|---|
| `CEK = HKDF(shares)` | Silently destroys per-recipient revocation (ADR 0010) | Random CEK, wrapped under `KEK_{r,e}` per recipient per epoch |
| `if (licence_valid) { decrypt() }` | Invariant 2 | Derive the KEK; it either forms or it does not |
| "the file cannot be copied / screenshotted" | Factually false | "a copy is cryptographically inert off an enrolled device" |
| "revocation is instant", "the session is terminated" | Forward-acting only | "the **next** open fails" |
| "past the deadline, no valid share exists anywhere in the universe" | Retired overclaim | "the server will not derive a share for an epoch outside the window" |
| Distinguishable error messages | Each one is a decryption oracle | One opaque `Denied` plus a random reference code |
| A watermark drawn by the UI layer | Removable by whoever controls the UI, who is the attacker | Composite it into the bitmap inside Rust |
| A document parser in the viewer | Rasterisation happens at pack time so the viewer's input surface is the container format and PNG | Decode PNG only |
| Editing a test vector to make a test pass | If a vector fails, the format changed — that is the finding | Report it |
| `safeit-core` or `safeit-license` as crate names | Neither exists | The four core crates, collectively |
| American spelling in prose | House style | British: `licence` (noun), `authorise`, `rasterise` |
| `unwrap()` / `expect()` in library code | House style | `thiserror`; tests may unwrap |

---

## 9. The module plan

Eleven modules, 23 weeks, **23 Nov 2026 → 30 Apr 2027**. The whole team works on **one module at a
time**, split into five lanes; nobody holds the same lane twice in a row.

> `Docs/CLAUDE.md` says "22 weeks from 1 Aug 2026, ends 1 Jan 2027". That is the superseded
> calendar. `Docs/MODULE_PLAN.md` v3.0 is current.

| Module | What | Weeks | Dates |
|---|---|---|---|
| **M1** | Foundations and unblocking | W01–W02 | 23 Nov – 4 Dec |
| **M2** | The container on disk | W03–W05 | 7 Dec – 25 Dec |
| **M3** | The two-half key | W06–W08 | 28 Dec – 15 Jan |
| **M4** | Device binding | W09–W10 | 18 Jan – 29 Jan |
| **M5** | The policy server | W11–W13 | 1 Feb – 19 Feb |
| **M6** | **The vertical slice — the demo** | W14–W15 | 22 Feb – 5 Mar |
| **M7** | Expiry and revocation, proven | W16 | 8 Mar – 12 Mar |
| **M8** | The sender app | W17–W18 | 15 Mar – 26 Mar |
| **M9** | The viewer app | W19–W20 | 29 Mar – 9 Apr |
| **M10** | Attack lab and measurement | W21 | 12 Apr – 16 Apr |
| **M11** | Thesis, paper, defence | W22–W23 | 19 Apr – 30 Apr |

### The five lanes

| Lane | Role | What it means |
|---|---|---|
| **L1** | Build | The module's primary implementation |
| **L2** | Build | The adjacent half — the inverse operation, the second data path |
| **L3** | **Break** | Negative tests, **written before L1/L2's code exists**, against the agreed signature |
| **L4** | Prove | The ADR, the doc update, the report section for this module |
| **L5** | Wire | Fixtures, the CLI subcommand, whatever makes this module's output usable by the next |

**L3 starts first, not last.** If the breaker's tests all pass the moment the implementation lands,
one of the two did it wrong.

**Seats:** `A` Atharwa · `W1`, `W2` the two other full-stack developers · `S` cybersecurity ·
`M` AI/ML. Five people.

### Dates that cannot move

| Date | What |
|---|---|
| Fri 4 Dec 2026 | **Wire contract frozen** — every endpoint path, JSON field, casing convention and the Base64 alphabet, in one file both sides read |
| Fri 25 Dec 2026 | `tests/vectors/` frozen |
| **Fri 5 Mar 2027** | **MVD recorded** — end-to-end demo working on two machines, on video |
| Fri 9 Apr 2027 | Code freeze |
| Fri 30 Apr 2027 | Submission *(department's exact date still unconfirmed)* |

**Cut order if time runs short:** M9, then M8, then half of M10, then M7. **Never cut M1–M6.**

### Current position

M1 is nominally due **4 December 2026**, and no code has been committed. Treat any M1 task as
still open and starting from zero. The M1 lane assignments are in
`WorkSplits/Week1(19Nov - 26Nov)/`, one card per person.

---

## 10. Working agreement

**Do without asking:** implement a task named in the current module's lane; add tests, especially
negative and edge-case ones; fix clippy warnings; improve docs; add ADRs; refactor within a crate
provided the public API and all tests hold.

**Stop and ask before:**

- changing anything in `Docs/SPEC.md` — the format is a contract and `tests/vectors/` will depend
  on it. A spec change is a version bump, not an edit.
- changing a crypto primitive, parameter, or key-derivation structure
- adding a dependency — name it, say why, note its audit status
- anything touching the signature transcript or the AAD construction
- regenerating or modifying `tests/vectors/` — frozen by design from 25 Dec
- weakening any invariant "temporarily, to get it working"

**Definition of done for any task:**

1. `cargo test --workspace` green; `cargo clippy --workspace --all-targets` zero warnings
2. New behaviour has tests, **including at least one negative case**
3. Public items documented; every `unsafe` block carries a written safety argument
4. If a decision was made, an ADR exists in `docs/adr/`
5. `Docs/WEEKLY_PLAN.md` updated at the end of a work session, not after every task

**Git workflow:** one branch per person per module; push at the end of every working day — the
working environment has been lost twice and the loss cost the entire September codebase. Merge in
lane order: L1, L2, L3 *(expect failures here; that is the point)*, L4, L5.

**When blocked:** report what you tried, what failed, and the two options you see. Do not invent a
design and proceed — on this project a plausible-looking wrong turn in crypto or format layout is
expensive to unwind.

---

## 11. When to open a document — and which one

Open **one** of these, only when the task needs it:

| You need | Open | Lines |
|---|---|---|
| The container byte layout, key hierarchy, AAD, limits | `Docs/SPEC.md` | ~400 |
| Why the project claims what it claims; attacker tiers T0–T4 | `Docs/THREAT_MODEL.md` §1 | 166 |
| What each security claim is bounded to | `Docs/SECURITY_PROPERTIES.md` ⚠ | — |
| System shape, layers, language split | `Docs/ARCHITECTURE.md` | ~440 |
| Who talks to whom, with which fields | `Docs/PROTOCOL_FLOWS.md` ⚠ | — |
| Terminology — **read before SPEC** | `Docs/GLOSSARY.md` | ~190 |
| Full agent rules, unabridged | `Docs/CLAUDE.md` | 246 |
| What a module is for, lane by lane | `Docs/MODULE_PLAN.md` | ~340 |
| Line-by-line walkthrough of a specific module's code | `Docs/MODULE_BREAKDOWN.md` | ~440 |
| Every verified fact with a fidelity rating | `Docs/GUIDE_FACTS.md` | ~740 |
| Whether a file may be cited as a source | `Docs/RECOVERY_NOTES.md` | — |
| Novelty argument vs prior art; patent risk | `Docs/RELATED_WORK.md`, `Docs/IP_AND_LEGAL_RISK.md` | — |
| What the demo must do | `Docs/DEMO_SCRIPT.md` ⚠ | — |
| The 43 findings that shaped the design | `Docs/ADVERSARIAL_REVIEW.md` | — |
| Everything else, and the authority order | `Docs/DOC_INDEX.md` | — |

Every document has a companion `Docs/Context/<NAME>.context.md` stating its authority, when to
read it, when **not** to, and the facts in it you must not get wrong. **Reading the `.context.md`
first is usually cheaper than reading the document.**

### ⚠ Documents you must not take numbers from

`PROTOCOL_FLOWS.md`, `SECURITY_PROPERTIES.md`, `DEMO_SCRIPT.md` and `WEEKLY_PLAN.md` were
**reconstructed from summaries** after the September environment loss. They open with a warning
banner. They are reliable about *design intent* and **must never be the source of a number, field
name, byte offset, endpoint path, or date.** Take those from `SPEC.md`, the ADRs, or this file.

---

## 12. Decisions already made (ADRs)

ADRs are numbered; **the highest number wins**. `docs/adr/` does not exist in the repository yet —
the decisions below are recorded in `Docs/GUIDE_FACTS.md` until someone creates the directory.

| ADR | Decision |
|---|---|
| 0008 | **Kerckhoffs redesign** — algorithms are public and compiled into the client; the server holds keys, policy and parameters, delivered as a signed **Sealed Recipe** |
| 0009 | Rust owns format and secrets; Java owns intent and transport. No key, no full plaintext, **no decision** crosses into Java |
| 0010 | **Per-recipient KEK wrapping one random CEK** — supersedes SPEC v0.1 §5 |
| 0011 | **Epoch-keyed licence shares**, `EPOCH_COUNT = 32` |
| 0012 | **The server signs containers.** No client ever holds `issuer_sk` |
| 0013 | **Rust clients** (`egui`); Java stays on the server, downgraded to Javalin + SQLite |

### Three contradictions still open — M1 lane L1 resolves them

Do not guess at these. If a task touches one, say that it is unresolved.

1. **Signature transcript.** `SPEC.md` §9 line 345 says sign the raw transcript with "no manual
   prehash"; line 359 says the client sends `SHA-512(transcript)`. These cannot both hold.
   *(Proposed: Ed25519ph on both sides, context string `safeit/v1/container-sig`, with a mandatory
   test asserting that plain verification of a prehashed signature **fails**.)*
2. **`epoch_len` worked example.** `ARCHITECTURE.md` §1.3 prints `epoch_len: 20250` where
   `max(3600, ceil(2678400 / 32))` is **83700**. The formula is right; the example is wrong.
3. **Policy nonce.** `SPEC.md` §6 declares a nonce mandatory in the sealed policy; the normative
   CBOR block has no `nonce` key. *(Proposed: a 16-byte server-generated `policy_nonce`, delivered
   in the Sealed Recipe and covered by `recipe_sig`.)*

The full list of fifteen cross-document contradictions is in `Docs/Context/KNOWN_CONTRADICTIONS.md`.

---

## 13. Retired vocabulary — flag it if you see it

Reusing a retired term is how a superseded design creeps back into a document.

| Retired | Current |
|---|---|
| `CEK = HKDF(share_device ‖ share_licence)` | Random CEK, wrapped under `KEK_{r,e}` |
| "licence share" (single, per container) | **epoch licence share** — per recipient *and* per epoch |
| "the file cannot be edited" | "any modification is **detectable**" |
| "the open file dies mid-demo" | "the **next** open fails" |
| `safeit-core` as a crate | Shorthand for the four core crates |
| `safeit-license` | Folded into `safeit-device` |
| Axum, Tauri, pdf.js, Spring Boot, TPM 2.0 | Javalin + SQLite, `egui`, pack-time PNG |

---

## 14. How to respond

- **State which documents you read.** If you read none beyond this file, say so.
- **Never invent a file's contents.** §2 lists what exists. If you need a file that does not
  exist, say it does not exist and offer to create it from the named specification section.
- **Never invent a constant.** Every number you need is in §5 and §6. If one is not, open
  `Docs/SPEC.md` rather than estimating.
- **Mark uncertainty explicitly.** "SPEC does not specify this" is a useful answer. A confident
  guess at a byte offset or a key-derivation input is not.
- **When you make a design decision, write it as an ADR** in `docs/adr/NNNN-kebab-title.md` with
  Context, Decision, Consequences, Alternatives considered.
- **Comments explain why, not what.** Where a line exists for a security reason, name the attack
  it prevents — that comment is also thesis material.
- If you notice this file contradicting a document in `Docs/`, **say so in your reply.** This file
  is a convenience, not an authority, and it goes stale the moment the documents move.
