# Architecture Decision Records

One file per decision. **The highest number wins** where two records conflict.
Each record states Context, Decision, Consequences and Alternatives considered.

A decision is recorded here when it constrains code that does not exist yet, or
when it reverses something already written down. Records are never edited after
acceptance — they are superseded by a later record that says so.

| No. | Decision | Status |
|---|---|---|
| 0008 | Kerckhoffs redesign — public algorithms; the server holds keys, policy and parameters, delivered as a signed Sealed Recipe | Accepted |
| 0009 | Rust owns format and secrets; Java owns intent and transport. No key, no full plaintext and no decision crosses the boundary | Accepted |
| 0010 | Per-recipient KEK wrapping one random CEK — supersedes SPEC v0.1 §5 | Accepted |
| 0011 | Epoch-keyed licence shares, `EPOCH_COUNT = 32` | Accepted |
| 0012 | The server signs containers; no client ever holds `issuer_sk` | Accepted |
| 0013 | Rust clients with `egui`; Java stays on the server as Javalin + SQLite | Accepted |
| 0014 | The container signature is Ed25519ph over a prehashed transcript | Accepted |
| 0015 | The validity window is half-open, `[not_before, not_after)` | Accepted |
| 0016 | The sealed policy carries a server-generated nonce | Accepted |

0008–0013 were taken before this directory existed and are recorded in
`Docs/GUIDE_FACTS.md` §7. 0014–0016 resolve the three blocking contradictions
listed in `Docs/Context/KNOWN_CONTRADICTIONS.md` and each names the `SPEC.md`
section that must now be revised.
