# M2 · Kavy — Break the container

**Lane:** L3 Break · **Branch:** `m2/kavy-break`

---

## Your one sentence

Write the tests that prove a `.sfit` file cut, spliced, reordered or padded is
**refused** — and write them before Prince's writer exists.

## Why you start first, not last

You built the workspace in M1 and have not yet written format code. Attacking
the format is the fastest way to learn it, and the Break lane is where the
project's own rule lives: *no check that cannot fail.*

**Read this part carefully, because it is a correction to how M1 went.** In M1
the Break lane produced 23 good tests — and the retrospective found they were
near-identical to the implementer's own, because both had been written from the
same table in the same task card. Both suites passed the moment the code landed,
which `M1-README.md` explicitly warned was the failure mode.

So, for M2:

> **Write your cases from `Docs/SPEC.md` §2 and §3 directly. Do not read
> Prince's or Atharwa's cards. Include at least three cases the specification
> does not mention.**

If every one of your tests passes the first time the writer and reader meet, you
have written a round-trip suite, not an attack suite.

---

## Day one

Take the two signatures Prince and Atharwa agree in the group chat. You test
against those, and you start before either of them has written a line.

Then build the thing everything else depends on: a helper that produces a
**valid** container. Get it right from `SPEC.md` §2 field by field before you
write a single negative case.

```rust
fn valid_container(payload_len: usize) -> Vec<u8>
```

---

## Part 1 — the round-trip properties

These are the ones that must hold for every input, not just the easy ones:

| # | Property |
|---|---|
| 1 | 0-byte payload round-trips |
| 2 | 1-byte payload round-trips |
| 3 | Payload of exactly `CHUNK_SIZE` round-trips |
| 4 | Payload of `CHUNK_SIZE + 1` round-trips — the short-last-chunk case |
| 5 | Payload of 1 MiB round-trips |
| 6 | A payload spanning several chunks round-trips |

Rows 3 and 4 are the valuable ones. Off-by-one at a chunk boundary is the most
common bug in chunked formats.

## Part 2 — the truncation and splice suite

**A file cut at any byte must be refused.** Not "most bytes" — any. Write it as
a loop: build a valid container, then for every truncation point from 0 to
`len-1`, assert the reader refuses.

Then the deliberate corruptions:

| # | Break this | Expect |
|---|---|---|
| 7 | Truncate at every byte offset, in a loop | `Denied` at every one |
| 8 | Append one extra byte after `TIFS` | `Denied` |
| 9 | `TOTAL_LEN` one greater than the real size | `Denied` |
| 10 | `TOTAL_LEN` one less than the real size | `Denied` |
| 11 | Flip one bit in the middle of a chunk | `Denied` |
| 12 | Flip one bit in the Merkle tree region | `Denied` |
| 13 | Swap two chunks | `Denied` |
| 14 | Drop the final chunk and fix the count | `Denied` — this is the leaf-count commitment |
| 15 | Duplicate a chunk | `Denied` |
| 16 | Splice the header of one container onto the payload of another | `Denied` |
| 17 | `END_MAGIC` changed to `SFIT` | `Denied` |
| 18 | `END_MAGIC` removed entirely | `Denied` |

**Rows 13, 14, 15 and 16 are the ones that justify the Merkle tree.** If any of
them passes, the tree is not binding what it claims to bind — and that is a real
finding, not a broken test.

### Your three-plus cases the spec does not mention

This is the part that makes it an attack suite. Some starting ideas — find your
own, do not just take these:

- A container whose header declares a chunk count that disagrees with the number
  of chunks actually present
- A valid container with a second, complete container appended to it
- A chunk of length zero in the middle of the payload
- Section lengths that are each individually legal but sum past `TOTAL_LEN`

## Part 3 — break it on purpose

Same exercise as M1, and this time the log gets filled in as you go rather than
at the end. For each check in Prince's writer or Atharwa's reader:

1. Delete the check.
2. **Write your prediction down before running anything.**
3. Run `cargo test`.
4. Restore the check.

Commit it as `crates/safeit-format/M2_BREAK_LOG.md`. **If nothing fails, your
test was not testing what you thought** — that is the most useful outcome of the
module.

---

## Done when

- [ ] A correct `valid_container()` helper, checked against SPEC §2 field by field
- [ ] All six round-trip properties
- [ ] Truncation tested at **every** byte offset, in a loop
- [ ] All twelve corruption cases
- [ ] **At least three cases of your own that the specification does not mention**
- [ ] `M2_BREAK_LOG.md` with predictions written before outcomes
- [ ] Every check restored, `cargo test --workspace` green
- [ ] You can say, for any test, which attack it corresponds to

## On Thursday you say

> "Prince's writer commits the chunk count into the Merkle root. I'm going to
> remove that, drop the last chunk from a valid file, and fix the count so it
> looks consistent."

Then predict which single test goes red, run it, be right, restore it.

---

## Give Claude Code this

> Read `Docs/SPEC.md` sections 2 and 3, `Docs/Context/SPEC.context.md`, and
> `Docs/CLAUDE.md` invariants 4, 5 and 6.
>
> I am writing negative tests for a container format's writer and reader, in the
> `safeit-format` crate, **before either exists**. The agreed signatures are
> `write_container<W: Write>(sink, header, payload) -> Result<u64, Denied>` and
> `read_container<R: Read + Seek>(src) -> Result<Container, Denied>`.
>
> Do NOT write the writer or the reader. If a test cannot compile because they do
> not exist yet, that is expected.
>
> First help me write a `valid_container(payload_len)` helper that produces a
> correct `.sfit` per SPEC §2 — check every section against the spec with me,
> because every test depends on it being right.
>
> Then the suite: six round-trip properties, truncation at every byte offset in a
> loop, and corruption cases covering chunk swap, chunk drop with a fixed count,
> chunk duplication, and header/payload splicing between two containers.
>
> Important: I am deliberately NOT reading my teammates' task cards, because last
> module the test suites ended up mirroring the implementation. Derive the cases
> from the specification only, and suggest at least three the specification does
> not explicitly call out.
>
> Explain which attack each test corresponds to as you write it.
