# M2 · Atharwa — The container reader

**Lane:** L2 Build · **Branch:** `m2/atharwa-reader`

---

## Your one sentence

Write `read_container` — take an untrusted `.sfit` from a stranger and either
produce something usable or refuse it, with every length checked before it is
believed.

## Why you have this one

In M1 you decided; this module you build. The reader is the half that faces the
attacker: the writer only ever handles your own data, the reader handles
whatever arrives. It also has to agree with Prince's writer exactly, and you are
the one who can call a meeting when it does not.

**Start by reading `Docs/SPEC.md` §2 and §3**, then Prince's `preamble.rs` — your
reader begins where his `parse()` ends.

---

## Day one

Agree the two signatures with Prince, in writing, in the group chat. Then agree
**who owns the Merkle root computation** — it has to be the writer, streaming,
with you recomputing and comparing. Two implementations of the same tree is a
week of your life.

---

## The order of operations, and why it is not negotiable

```
1. parse the preamble          (Prince's parse(), already written)
2. check TOTAL_LEN against the actual file size
3. check END_MAGIC is the last four bytes
4. bounds-check every section length against limits  <- BEFORE allocating
5. read the public header
6. stream the payload, chunk by chunk
7. recompute the Merkle root and compare
```

**Steps 2 and 3 come before anything else is read.** A file whose `TOTAL_LEN`
disagrees with its real size has been truncated or extended, and you know that
for four bytes of work. Doing it early means you never allocate anything for a
file that was never going to verify.

**Step 4 before step 5, always.** `header_len` is a number a stranger wrote. If
you pass it to `Vec::with_capacity` before checking it against
`MAX_HEADER_LEN`, a file claiming `0xFFFFFFFF` asks the operating system for four
gigabytes. That is `CLAUDE.md` invariant 4, and it is the single most likely way
this crate gets a CVE.

**Step 7 is not optional and not last-resort.** The root is what makes
modification detectable. A reader that returns data before comparing it has
returned unverified bytes to its caller.

## Three things that will feel wrong and are right

**One error for everything.** However the file is malformed — bad length, bad
magic, broken tree, truncation — the caller gets `Denied` and nothing else.
Internally you may distinguish as finely as you like, for logs. Externally,
never. `SPEC.md` §10: distinct errors turn the container into an oracle that
tells an attacker which barrier they have already cleared.

**Streaming, not loading.** `read_to_end` on a path an attacker controls is a
denial of service with extra steps. Process chunk by chunk.

**Refuse, do not repair.** If the last chunk is short in a way the header does
not predict, that is a refusal, not something to work around. A reader that
tolerates malformed input teaches writers to produce it.

---

## Done when

- [ ] `read_container` round-trips everything Prince's writer produces
- [ ] `TOTAL_LEN` and `END_MAGIC` are checked before any section is read
- [ ] Every length is bounds-checked **before** the allocation that uses it
- [ ] Merkle root recomputed and compared; a dropped or reordered chunk fails
- [ ] Exactly one public error, `Denied`, on every path
- [ ] Nothing loads the whole payload into memory
- [ ] No `unwrap()` or `expect()`; `cargo clippy` clean

## Also yours this module, outside the lane

Sign off the `PROPOSED` fields in `Docs/WIRE_CONTRACT.md`. Avinash flagged them
in M1 and the contract was supposed to freeze then. It does not block M2 — but it
blocks M5, and M5 is during GATE.

## On Thursday you say

Take a working container, flip one byte in the middle of the payload with a hex
editor, and run the reader. It says `Denied`. Then flip a byte in the header and
run it again: the same word, the same timing, no clue which one you touched.
That is the oracle property, demonstrated in thirty seconds.

---

## Give Claude Code this

> Read `Docs/SPEC.md` sections 2 and 3, `Docs/Context/SPEC.context.md`, and
> `Docs/CLAUDE.md` invariants 4 and 5. Then read
> `crates/safeit-format/src/preamble.rs`, which already exists — my reader starts
> where its `parse()` finishes.
>
> Implement `read_container<R: Read + Seek>(src) -> Result<Container, Denied>` in
> the `safeit-format` crate. No decryption in this module; the payload is in the
> clear.
>
> Requirements, exactly:
> - Check `TOTAL_LEN` against the real file size, and `END_MAGIC`, before reading
>   any section.
> - Bounds-check every length against `limits` BEFORE the allocation that uses it.
> - Stream the payload; never load it whole.
> - Recompute the Merkle root and compare before returning anything.
> - Exactly one public error value, `Denied`, on every failure path. Keep internal
>   causes for logs only.
> - No `unwrap()` or `expect()`.
>
> Walk me through each check as you write it and tell me which attack it stops. I
> have to explain this file to a teacher and to three teammates, so prefer
> readable over clever.
