# M2 · Avinash — Freeze the format

**Lane:** L4 Prove & Wire · **Branch:** `m2/avinash-vectors`

---

## Your one sentence

Produce `tests/vectors/` — the frozen known-answer files that make the format a
contract — plus the generator that made them, the ADR behind the chunking
parameters, and the report section on the format.

## Why this lane is not the paperwork lane

Freezing the vectors is the single irreversible act of M2. After it, a failing
vector means **the format changed**, and that becomes the finding rather than
the obstacle. Everything the project does from M3 onward — the key hierarchy,
the server, the demo — assumes the container layout stopped moving here. You are
the person who decides it has.

You also wrote the wire contract in M1, which means you already have the habit
this needs: marking what is verified and what is assumed, and never letting the
second masquerade as the first.

---

## The one thing to get right about timing

**Do not generate vectors until week three.**

A vector produced from a writer that is still changing freezes a bug. Spend W03
on the ADR and the report section, W04 watching Prince and Atharwa converge, and
generate only when their round-trip has been green for a few days.

If the writer changes after you freeze, the correct response is to find out why
— not to regenerate. Regenerating is how a format silently drifts.

---

## Part 1 — the chunking ADR · W03

`SPEC.md` fixes `MIN_CHUNK_SIZE` at 4 KiB and `MAX_CHUNK_SIZE` at 64 MiB but
does not say what the **default** should be. The report currently says 1 MiB in
two places and nothing in the specification backs that up. That is your ADR.

What it has to answer:

- What is the default `CHUNK_SIZE`, and why that value?
- The trade-off: smaller chunks mean more per-chunk tag overhead and a bigger
  Merkle tree; larger chunks mean more memory held at once and coarser
  random access.
- Why the floor is 4 KiB and the ceiling 64 MiB.

**Two things to verify while you are in there**, both flagged in M1 and neither
confirmed:

1. `MAX_CHUNKS` is `(1 << 32) - 1`, not `1 << 32`. There is a compile-time
   assertion in `limits.rs` — confirm it says what the spec says.
2. **The chunk AAD uses LE64 for both the index and the count.** SPEC v0.1 used
   LE32 and that is the defect v0.2 fixed. Check the writer actually does it.

Format: Context / Decision / Consequences / Alternatives considered. Follow
`Docs/adr/0014`–`0016`; it will be `0017`.

## Part 2 — the vectors and the generator · W05

```
tests/vectors/
  empty.sfit            0-byte payload
  one-byte.sfit         1 byte
  exact-chunk.sfit      exactly CHUNK_SIZE
  chunk-plus-one.sfit   CHUNK_SIZE + 1, the short-last-chunk case
  multi-chunk.sfit      several full chunks plus a short one
  one-mib.sfit          1 MiB
  manifest.json         SHA-256 of each file, plus the payload that produced it
  generate.rs           the generator, committed
```

Three rules:

**The generator is committed, not just its output.** A vector nobody can
reproduce is a magic number.

**`manifest.json` carries a hash of every file.** The test asserts the hash, so a
vector modified in place fails loudly rather than silently becoming the new
truth.

**Write the README that says these are frozen** and what to do when one fails.
Put it in `tests/vectors/README.md`, because that is where someone will be
looking at the moment they are tempted to regenerate.

## Part 3 — the report section · W04–W05

The format section of the thesis. You already wrote Chapter 2 and it was good —
this is the same job for `SPEC.md` §2 and §3.

It must include the preamble layout table, the section order, the chunking
argument from your ADR, and the Merkle tree — specifically **why the root
commits to the leaf count**, because that is the part an examiner will ask
about. Prince's writer implements it; explain what it stops.

Check your draft against `GLOSSARY.md` §8, the retired-terms list, as you did
last time.

---

## Done when

- [ ] ADR 0017 on chunking, with the default justified
- [ ] `MAX_CHUNKS` and the LE64 AAD both verified against the code, not assumed
- [ ] Six vectors, generated **after** the round-trip was stable
- [ ] `manifest.json` with a hash per file; a test that asserts them
- [ ] `generate.rs` committed
- [ ] `tests/vectors/README.md` saying they are frozen and what to do on failure
- [ ] Report section drafted, checked against the retired-terms list

## What must not happen

**Regenerating a vector to make a test pass.** If a vector fails, the format
changed. That is the finding.

## On Thursday you say

> "These six files are frozen. From today, if one of them fails, it means
> somebody changed the format — and that is what we want it to mean. Here's the
> manifest: every file is hashed, so you cannot edit one quietly."

Thirty seconds, and it is the sentence that tells a teacher the project has
moved from writing code to maintaining a contract.

---

## Give Claude Code this

> Read `Docs/SPEC.md` sections 2 and 3, `Docs/Context/SPEC.context.md`, and
> `Docs/adr/README.md` for the ADR format used in this project.
>
> Two jobs.
>
> First, help me write ADR 0017 on the chunking parameters. SPEC fixes
> `MIN_CHUNK_SIZE` at 4 KiB and `MAX_CHUNK_SIZE` at 64 MiB but does not give a
> default. I need to choose one and justify it against the trade-off: per-chunk
> tag overhead and Merkle tree size versus memory held at once. Context /
> Decision / Consequences / Alternatives considered.
>
> Second, a generator that writes six known-answer `.sfit` files — 0 bytes, 1
> byte, exactly CHUNK_SIZE, CHUNK_SIZE+1, multi-chunk, 1 MiB — plus a
> `manifest.json` carrying a SHA-256 of each, and a test that asserts those
> hashes so a vector cannot be edited in place without failing.
>
> These files are going to be frozen: once committed, a failing vector means the
> format changed and must not be regenerated. Write the `tests/vectors/README.md`
> that says so.
>
> Explain the chunking trade-off properly as we go — it goes into my report
> chapter and I have to defend the number I pick.
