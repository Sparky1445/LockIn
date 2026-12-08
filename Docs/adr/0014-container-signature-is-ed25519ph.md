# ADR 0014 — The container signature is Ed25519ph over a prehashed transcript

**Status:** Accepted · **Date:** 2026-12-08 · **Lane:** M1 L1 (Atharwa)
**Resolves:** `Docs/Context/KNOWN_CONTRADICTIONS.md` #1
**Requires a revision to:** `SPEC.md` §9

---

## Context

`SPEC.md` §9 specifies the container signature twice, incompatibly.

- Line 345 says to sign the raw transcript, "no manual prehash".
- Line 359 says the client sends `SHA-512(transcript)` to the server.

These cannot both be implemented. Ed25519 and Ed25519ph are different signature
schemes with different domain separation: a signature produced by one does not
verify under the other. If the signer followed line 359 and the verifier followed
line 345, every container the project ever produced would fail verification — and
the failure would appear at integration in M6, not at implementation in M2.

The irony is recorded in the spec itself: §9 carries a v0.2 note claiming to have
*fixed* a 4-byte divergence in this exact construction.

The transcript is
`"safeit/v1/container-sig" ‖ preamble(0x00..0x40) ‖ PUBLIC_HEADER`.

Two further facts constrain the choice. First, `issuer_sk` lives only on the
server (ADR 0012), so the client must transmit *something* to be signed. Second,
`PUBLIC_HEADER` is bounded by `MAX_HEADER_LEN` at 1 MiB, so the transcript is
small but not trivial, and sending it whole over HTTP on every pack is wasteful.

## Decision

**Use Ed25519ph (RFC 8032 §5.1) on both sides, with the context string
`safeit/v1/container-sig`.**

1. The client computes `SHA-512(transcript)` and sends the 64-byte digest to
   `POST /v1/containers/{cid}/sign`.
2. The server signs that digest with Ed25519ph, not plain Ed25519.
3. The verifier recomputes the transcript from the container, prehashes it, and
   verifies with Ed25519ph and the same context string.
4. The context string is registered in `safeit_crypto::labels`, never inlined.

Line 345 of `SPEC.md` §9 is wrong and must be struck. Line 359 is right but
incomplete: it must say *which* scheme consumes the digest.

## Consequences

**Positive.** The server never receives the transcript, only its digest, so the
sign endpoint is constant-size regardless of header length. Ed25519ph's context
string gives domain separation from any other Ed25519 use the project adds later
— a signature over a container can never be replayed as a signature over
something else.

**Negative.** Ed25519ph is less widely implemented than plain Ed25519.
`ed25519-dalek` supports it, but any future interoperating implementation must
use the prehashed variant, and getting this wrong fails silently in the sense
that it looks like an ordinary bad-signature refusal.

**The server signs a digest it cannot check.** It never sees the transcript, so
it cannot verify the digest corresponds to the container whose `cid` is in the
path. A client could request a signature over an arbitrary 64-byte value. This is
acceptable only because the signature says "the server authorised a container
under this `cid`", not "the server inspected these bytes" — but it must be
written down, because it is a trust boundary that looks like a verification step.

## Mandatory test

Two parts, and the second is the one that matters:

1. A signature produced by the prehashed path verifies under the prehashed path.
2. **A signature produced by the prehashed path fails plain Ed25519
   verification**, asserted explicitly.

Part 2 is what proves the two sides agree on the scheme rather than merely both
working. Without it, a future refactor to plain Ed25519 on both sides would keep
part 1 green — a check that cannot fail (`CLAUDE.md` invariant 6).

## Alternatives considered

**Plain Ed25519 over the full transcript.** Simpler and more widely supported,
and it would make line 345 correct. Rejected because it requires sending up to
1 MiB to the server on every pack, and because it gives no domain separation.

**Sign the `recipe_digest` instead.** Rejected: that binds the signature to what
the server issued, not to what the client actually built, so a client could
assemble a different container under an authorised recipe.
