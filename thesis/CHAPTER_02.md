# Chapter 2 — Why the Obvious Goal Is Impossible, and What We Built Instead

**Status:** Week 1 Draft · **Author:** Avinash Kumar (M1)  
**Primary sources (authority order):** `Docs/THREAT_MODEL.md` §1–§7, `Docs/RELATED_WORK.md` §2–§5, `Docs/IP_AND_LEGAL_RISK.md`, `Docs/ARCHITECTURE.md` §1.1, `Docs/GLOSSARY.md`

---

## 2.1 The Goal as First Stated

Every secure document-sharing project begins with an intuitive demand from a sender: once a sensitive file has been protected, nobody should be able to alter it or pass it on to an unauthorised machine. In SafeIT's initial problem framing (`THREAT_MODEL.md` §1), that intuition was stated directly:

> *"Make the file so secure that once converted to final extension form, it cannot be edited or shared to any device."*

At first glance this sounds like a reasonable specification for an enterprise or academic information-rights tool. Examined under a realistic threat model, however, that sentence does not describe a hard engineering problem—it describes a **provably impossible** one. Before SafeIT could define a container format, a key hierarchy, or a server protocol, the team had to dismantle that initial claim, identify the exact physical and computational reasons it fails, and replace it with bounded guarantees that can be enforced, measured, and demonstrated honestly.

This chapter records that reframe. Section 2.2 explains why the obvious goal cannot hold on user-controlled hardware, including why hiding encryption algorithms on a server fails under Kerckhoffs's principle. Section 2.3 presents the reframed SafeIT thesis and the split-key, epoch-gated design we built instead—stating our expiry and revocation claims in their honest, forward-acting form per `RELATED_WORK.md` §2. Section 2.4 examines the four concrete costs and limits of this architecture: client runtime boundaries, analog attribution scope, operational trust and latency trade-offs, and legal and open-source licensing constraints.

---

## 2.2 Why the Obvious Goal Is Provably Impossible

The initial goal fails for three independent structural reasons (`THREAT_MODEL.md` §1.1), reinforced by a classical cryptographic principle (`ARCHITECTURE.md` §1.1).

### 2.2.1 The Client Is the Adversary

For an authorised recipient to read a document, some device under that recipient's physical control must hold the decrypted content in RAM at the moment of rendering. That single fact breaks pure software enforcement. Traditional digital rights management (DRM) viewers evaluate policy checks—comparing the system clock against an expiry timestamp, checking a device identifier, or inspecting a `print` flag—before rendering a page. Every such check compiles to a conditional branch instruction running on a CPU that the recipient owns.

Using a disassembler (`Ghidra` or `IDA`) and a debugger (`gdb` or `x64dbg`), a skilled reverse engineer (tier **T2**) can locate that branch, invert a jump instruction, or hook the rendering pipeline to dump plaintext from process memory. As Stamp (2003) observed in his critique of DRM, the intended recipient *is* the adversary, holding both the ciphertext and the execution environment needed to display it. Pure-software policy enforcement—whether PDF permission passwords or software-only Widevine L3 pipelines—fails for the same structural reason: **you cannot enforce policy on hardware you do not control.**

### 2.2.2 The Analog Hole

Even if an operating system provided an unbreakable execution environment that blocked memory inspection and binary patching, the software boundary ends at the monitor. Any human who can view a rendered page can point a smartphone camera at the screen, photograph a printout, or retype the text (`THREAT_MODEL.md` §1.1(b)). No cipher or container format can close the analog hole without preventing human sight altogether. Any system claiming to stop leaks after legitimate display makes a claim physics refutes. The defensible engineering response is not prevention, which is impossible, but **attribution**: binding every rendered page to an identifiable recipient so a captured image can be traced back to the session that displayed it.

### 2.2.3 Copying Is a Property of the Medium, Not the File

On any general-purpose operating system, a stored container is a finite byte sequence on disk. Regardless of extension—`.pdf` or `.sfit`—operating-system copy primitives (`cp`, file explorers, email attachments, USB drives) duplicate bytes without consulting the application that produced them (`THREAT_MODEL.md` §1.1(c)). Stopping bytes from travelling across devices would require controlling every filesystem, storage medium, and network stack the container touches. What a container format *can* control is not whether bytes are copied, but whether a copied `.sfit` has any value off its enrolled machine. Making copies **cryptographically inert** off an enrolled device is achievable; making bytes uncopyable is not.

### 2.2.4 Why "Secret Algorithms on the Server" Also Fails

SafeIT's earliest draft sought a different shortcut: keeping the encryption algorithm secret on a server while encrypting documents inside the client (`ARCHITECTURE.md` Part 1). Those two requirements contradict one another. Encryption is code transforming bytes; if plaintext never travels to the server, the encryption code must execute on the sender's machine, placing that code on user-controlled disk and memory.

Auguste Kerckhoffs codified the counter-rule in 1883: a cryptosystem must remain secure even if every detail of its design—except its secret keys—is public knowledge (`ARCHITECTURE.md` §1.1). History confirms this brutally:

| Secret Algorithm | Historical Outcome |
|---|---|
| **CSS** (DVD encryption) | Reverse-engineered from a player binary in 1999; defeated permanently |
| **A5/1** (GSM voice) | Design leaked in 1994; broken on commodity hardware |
| **Crypto-1** (MIFARE Classic) | Extracted from silicon and broken in minutes |
| **RC4** (originally trade-secret) | Leaked in 1994 and broken on structural weaknesses |
| **AES / ChaCha20** (contrast) | Public for 25 and 15 years respectively; unbroken under open scrutiny |

A public algorithm has been attacked by cryptographers worldwide and survived; a secret algorithm merely lacks evidence of its weaknesses. SafeIT abandoned algorithm secrecy in **ADR 0008**, standardising on public primitives (`AES-256-GCM`, `XChaCha20-Poly1305`, `HKDF-SHA-256`, `HPKE` X25519, and `Ed25519`) while keeping secrecy strictly on cryptographic keys and server-side share issuance (`SPEC.md` §4).

---

## 2.3 The Reframe: What We Built Instead

Discarding the impossible goal, SafeIT commits to four precise, testable claims (`THREAT_MODEL.md` §1.2):

> **SafeIT does not prevent copying. It makes a copy cryptographically inert off the enrolled device, makes any modification mathematically detectable, makes access revocable and expiring, and makes any leak that survives the analog hole attributable.**

Each claim maps directly to a concrete mechanism in the `.sfit` specification (`SPEC.md` v0.2) and our Rust/Java architecture (`ARCHITECTURE.md`).

### 2.3.1 Inert Off the Device: Split-Key Construction and Key Wrapping

To render a `.sfit` container useless on an unenrolled machine—and prevent the Policy Server alone from reading content—SafeIT separates encryption from authorisation using a **two-share split-key construction** (`SPEC.md` §5.0, ADR 0010).

For each container, the `Encrypter` generates a 32-byte random **Content Encryption Key (`CEK`)** and derives domain-separated subkeys for payload encryption (`K_payload`) and policy encryption (`K_policy`) via HKDF. For each authorised recipient *r*, the `Encrypter` also generates a 32-byte random **device share (`share_device_r`)**, sealed via HPKE (RFC 9180) to that recipient's X25519 **device key**, whose private half stays inside the OS keystore (Windows DPAPI or Linux Secret Service).

Neither the `.sfit` file nor the Policy Server stores the `CEK` in the clear. Instead, the Policy Server generates a per-container secret (`server_root_cid`) that never leaves the server and derives a per-recipient, per-epoch **epoch licence share (`share_licence_{r,e}`)** across 32 discrete time slices (*e* ∈ [0, 31]). During container creation, the server combines each `share_device_r` and `share_licence_{r,e}` through HKDF to compute `KEK_{r,e}`, seals those `KEK_{r,e}` values back to the sender's device key inside a signed **Sealed Recipe**, and immediately zeroises `share_device_r` (`PROTOCOL_FLOWS.md` §4.3). The `Encrypter` unseals those `KEK_{r,e}` values and wraps the random `CEK` into *R × 32* AEAD key slots inside the `.sfit` header (`SPEC.md` §5.0).

Three properties follow directly (`SPEC.md` §5.1):
1. **Recipient independence:** Because `share_device_r` is fresh per recipient and `share_licence_{r,e}` binds `device_id_r`, Alice's epoch licence share cannot open Bob's slot. Revoking Bob leaves Alice unaffected.
2. **Container inertness:** A `.sfit` copied to an unenrolled device carries `share_device_r` sealed to an absent keystore key and carries **no** epoch licence share.
3. **Licence inertness:** Intercepting a sealed licence response yields nothing without the recipient's non-exportable device private key.

### 2.3.2 Detectable Modification: Verify-Before-Parse and Chunked Merkle Integrity

Disk bytes can always be altered by a hex editor (tier **T1**), so SafeIT claims **tamper detection**, not immutability (`GLOSSARY.md` §8). Every payload chunk is AEAD-encrypted with associated data binding `container_id`, chunk index *i* (`LE64`), chunk count *n* (`LE64`), `SUITE_ID`, and `FLAGS` (`SPEC.md` §7). Reordering, dropping, cross-container transplanting, or truncating chunks fails authentication—truncation fails immediately at chunk 0 because *n* sits in every chunk's AAD.

Chunk tags feed a binary **Merkle tree** with domain separation (`0x00` leaves, `0x01` internal nodes) and a leaf-count-bound **root commitment** (`0x02 || LE64(leaf_count) || root`), preventing duplicate-last-node ambiguity (`SPEC.md` §8). The Policy Server signs the full container transcript using its server-only Ed25519 `issuer_sk` (ADR 0012), preventing a compromised `Decipher` from minting valid files. Inside Rust, a compile-time **typestate guard** (`UnverifiedContainer -> VerifiedContainer -> UnlockedContainer`) enforces `CLAUDE.md` Invariant 1: signature verification must pass before any semantic parsing or decryption compiles. Furthermore, pack-time rasterisation converts documents into PNG pages (`SPEC.md` §12), removing complex document parsers from the `Decipher` trust boundary (`RELATED_WORK.md` §5).

### 2.3.3 Honest Expiry and Forward-Acting Revocation

Earlier project drafts overstated what epoch-keying accomplishes, claiming that past a container's deadline no enforcement branch remained anywhere in the system. An audit against the specification and prior literature (`RELATED_WORK.md` §2) revealed why that framing fails: because `share_licence_{r,e}` is a deterministic HKDF function of `server_root_cid`, and `server_root_cid` remains stored in the Policy Server's `container` table, the server stays mathematically capable of recomputing any epoch share after `not_after`. What halts issuance is the server handler checking `e <= e(not_after)` and verifying that recipient *r* is not revoked.

We therefore state the expiry claim honestly (`RELATED_WORK.md` §2.4): **epoch-keying and server-side share issuance move the deadline-enforcement branch off the attacker's machine and onto ours.** A T2 attacker inspecting the `Decipher` binary has no local expiry branch to patch because the `epoch licence share` needed to form `KEK_{r,e}` is withheld by the Policy Server. Precomputing and erasing `server_root_cid` at pack time—then deleting elapsed shares on schedule (`RELATED_WORK.md` §2.5)—would strengthen this into forward-secure erasure; even without erasure, our v1 design provides a substantial boundary over client checks while acknowledging its ancestry in key-insulated encryption (Dodis et al., 2002), mediated key shares (Boneh et al., 2001), time-bound key assignment (Ateniese et al., 2006), and DVB Simulcrypt (`RELATED_WORK.md` §3). Compared to Bauer and Assmuth's Encrypted Container File (2024), which leaves post-distribution revocation open, and MLS (Helmich & Braubach, 2025), which targets live online groups, SafeIT targets static artefacts distributed once and opened later (`RELATED_WORK.md` §4).

Crucially, both expiry and revocation are **forward-acting** (`GLOSSARY.md` §3). When an issuer revokes recipient *r* via `/v1/revoke`, the Policy Server stops deriving `share_licence_{r,e}` for `e >= e(t_rev)`. A `Decipher` session already open holds the `CEK` in RAM and cannot be terminated mid-session without a client-side boolean poll—which `CLAUDE.md` Invariant 2 forbids because a T2 attacker would patch out the poll. SafeIT never claims to kill a live session; the honest guarantee is that **the next open fails.**

### 2.3.4 Attributable Leaks: In-Core Visible Watermarking

To counter the analog hole (tier **T4**), `Decipher` composites a visible watermark—carrying recipient identity, device identifier, and timestamp—directly into the RGBA pixel buffer inside the Rust core before pixels reach `egui` (`SPEC.md` §12, `GLOSSARY.md` §4). A UI overlay could be stripped by anyone controlling the display layer; in-core compositing ensures screen photographs capture attribution metadata alongside content.

---

## 2.4 What That Costs: The Four Honest Limits

Replacing an impossible absolute with bounded engineering introduces four explicit limits (`THREAT_MODEL.md` §3, §3a, §6; `SECURITY_PROPERTIES.md` §1–§3; `IP_AND_LEGAL_RISK.md`).

### Limit 1: Client-Side Runtime Exposure (T2/T3) and In-Session Rights

SafeIT defeats casual copying (**T0**) and byte tampering (**T1**), raises reverse-engineering cost against **T2** via native Rust binaries, `zeroize` on drop, and `mlock`/`VirtualLock`, and provides attribution against **T4** (`THREAT_MODEL.md` §3). Once a legitimate session opens, however, the `CEK` and rendered pixels reside in RAM. A **T2** attacker who dumps the `CEK` from process memory during a valid epoch retains access indefinitely because all 32 slots wrap the same `CEK` (`SECURITY_PROPERTIES.md` §3): epoch-keying bounds *issuance*, not *possession*. Kernel-level **T3** attackers are out of scope without hardware TEE attestation. Moreover, in-session rights (`Print`, `Annotate` deferred to v1.1, and `FLAGS`) remain software branches evaluated after `CEK` unwrapping (**R1**): the split-key gates *whether you get a key at all*, not viewer actions afterwards.

### Limit 2: Attribution Scope Under T4

In v1, goal **G6** relies solely on the **visible** watermark; an invisible DCT watermark is deferred to `v1.1` (`SECURITY_PROPERTIES.md` §2). A leaker who crops margins, blurs watermark tiles, or manually transcribes displayed text evades v1 attribution. SafeIT also cannot stop an authorised user from leaking the original unencrypted source file outside the `.sfit` workflow (`THREAT_MODEL.md` §6).

### Limit 3: Operational Trust, Granularity, and Revocation Latency

Server mediation introduces three operational bounds:
- **Directory trust:** Because the Policy Server runs the identity-to-`device_pk` directory, a malicious server could insert its own device key as an extra recipient (`THREAT_MODEL.md` §3a). SafeIT ships `pk_fpr` for out-of-band comparison, while the full verification UI ritual is deferred to `v1.1` as an accepted residual risk.
- **Operational zeroisation:** Server-side `ZEROIZE share_device_r` during `/v1/containers` is an operational guarantee enforced by code path and scrub tests, not a mathematical proof (`PROTOCOL_FLOWS.md` §4.3).
- **Granularity and offline latency:** With 32 epochs and a one-hour floor (`epoch_len = max(3600, ceil(window / 32))`), expiry over-run reaches up to `epoch_len - 1` seconds (~5 h 15 m on a 7-day window), and revocation latency equals the pre-issued `max_offline_days` window (`SPEC.md` §5.2). Local monotonic counters stop *cache-file* rollback, not *system-clock* rollback.

### Limit 4: Legal, Intellectual-Property, and Dependency-Licence Boundaries

Building access-control software carries legal and licensing constraints (`IP_AND_LEGAL_RISK.md`, `THREAT_MODEL.md` §7):
- **Patents and Indian law:** Core 1990s DRM patents (InterTrust, ContentGuard, IBM traitor tracing, hardware-ID binding, Merkle trees) have expired. OpenTV's active **US 10,437,968 B2** (expiring 2037) claims staggered per-device key-rotation timing, which SafeIT avoids structurally through a **deterministic** 32-epoch grid (`IP_AND_LEGAL_RISK.md` §2). Under India's Patents Act, Section 3(k) bars software *per se*, and Section 47(3) provides an academic research/instruction exemption (untested in court and inapplicable to commercial deployment).
- **Anti-circumvention and privacy:** India's Copyright Act **§65A** and **§65B** penalise *circumventing* technological measures or stripping rights metadata, not building protection systems—and our attack lab targets only our own system (`IP_AND_LEGAL_RISK.md` §3.3). Pseudonymous HMAC device fingerprints and audit logs fall under India's DPDP Act and GDPR, requiring enrolment notice and retention limits (`THREAT_MODEL.md` §7). Following Erickson & Mulligan (2004), SafeIT avoids general rights-expression languages and notes its dual-use context (`RELATED_WORK.md` §4.6).
- **Open-source licences:** SafeIT's `MIT OR Apache-2.0` licence rules out linking copyleft crates (`mupdf-rs` under AGPL was rejected in `SPEC.md` §12). Pack-time rasterisation executes `pdftoppm` (`poppler-utils`, GPL) strictly across an arm's-length subprocess boundary, while adding the missing `LICENSE` file and `cargo deny check licenses` CI gate remain required before publication (`IP_AND_LEGAL_RISK.md` §5).
