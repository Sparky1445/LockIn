# M2 · Prince — The container writer

**Lane:** L1 Build · **Branch:** `m2/prince-writer`

---

## Your one sentence

Write `write_container` — the function that turns a header and a payload into a
byte-exact `.sfit` file that Atharwa's reader can take apart again.

## Why you have this one

You wrote the preamble parser in M1, so you already know the first 64 bytes
better than anyone on the team. The writer is where that pays: it has to produce
exactly what your own parser accepts, and you are the person most likely to
notice when it does not.

**Start by reading `Docs/SPEC.md` §2 and §3**, and your own `preamble.rs` again.
`to_bytes()` is already there and already correct — the writer builds outward
from it.

---

## Day one, before you write anything

Agree these two signatures with Atharwa in the group chat, in writing. Kavy
writes his tests against them tomorrow, and if they move on Wednesday his week
is wasted.

```rust
pub fn write_container<W: Write>(sink: &mut W, header: &Header, payload: &mut impl Read)
    -> Result<u64, Denied>;          // returns TOTAL_LEN, the bytes written

pub fn read_container<R: Read + Seek>(src: &mut R)
    -> Result<Container, Denied>;
```

Agree one more thing with him explicitly: **who computes the Merkle root.** It
must be the writer, streaming, as chunks go out — the reader recomputes and
compares. If both of you implement it, you will have two subtly different trees
and spend a week finding out why.

---

## What you are building

The section order, from `SPEC.md` §2:

```
preamble      0x40 bytes, fixed          <- you already have to_bytes()
public header CBOR, <= MAX_HEADER_LEN
key slots     <= MAX_SLOTS_LEN           <- empty in M2, no crypto yet
sealed policy <= MAX_POLICY_LEN          <- empty in M2
payload       chunked, each chunk AEAD'd <- in M2 write chunks in the clear
merkle tree   one leaf per chunk
signature     64 bytes                   <- zeroed in M2, the server signs in M5
END_MAGIC     "TIFS"
```

Four things that are easy to get wrong and expensive to find later.

**`TOTAL_LEN` is written into the preamble but is not known until the end.**
Either buffer and backfill, or compute the length up front from the chunk count.
Say in a comment which you chose and why. If you backfill, the sink must be
seekable and the signature of the function has to say so.

**Chunk the payload by `CHUNK_SIZE`, and the last chunk is short.** A writer that
assumes every chunk is full produces a file whose last chunk is padded with
whatever was in the buffer. Test a payload of exactly `CHUNK_SIZE` and one of
`CHUNK_SIZE + 1` yourself before you hand it over.

**The Merkle root must commit to the leaf count.** If it does not, an attacker
drops the last chunk and the remaining tree still verifies. The usual fix is to
mix the count into the root derivation. Write the comment naming that attack.

**Stream it.** `MAX_CHUNK_SIZE` is 64 MiB and a payload can be far larger than
memory. No `read_to_end`, no `Vec<u8>` holding the whole file. `CLAUDE.md`
invariant 4.

---

## Done when

- [ ] `write_container` produces a file that your own `parse()` accepts
- [ ] `TOTAL_LEN` is correct and matches the actual bytes written
- [ ] `END_MAGIC` is the last four bytes, always
- [ ] The last chunk is handled correctly at `CHUNK_SIZE`, `CHUNK_SIZE ± 1`
- [ ] Merkle root commits to the leaf count, with a comment naming the attack
- [ ] Nothing holds the whole payload in memory
- [ ] No `unwrap()` or `expect()`; `cargo clippy` clean
- [ ] Every non-obvious line says **why**, naming the attack it prevents

## On Thursday you say

Write a 5 MiB file, hexdump the first 64 bytes and the last 4, and point at
`TOTAL_LEN`. Then truncate the file by one byte and show the reader refusing it.
Two minutes.

---

## Give Claude Code this

> Read `Docs/SPEC.md` sections 2 and 3, `Docs/Context/SPEC.context.md`, and
> `Docs/CLAUDE.md` invariants 4 and 5. Then read the existing
> `crates/safeit-format/src/preamble.rs` — I wrote it and the writer must produce
> exactly what it accepts.
>
> Implement `write_container<W: Write>(sink, header, payload) -> Result<u64, Denied>`
> in the `safeit-format` crate: preamble, CBOR public header, empty key-slot and
> policy sections, chunked payload, Merkle tree, zeroed signature, `TIFS` trailer.
> No encryption in this module — write chunks in the clear.
>
> Requirements, exactly:
> - Stream the payload. Nothing may hold the whole file in memory.
> - `TOTAL_LEN` must be correct; tell me whether you are backfilling or computing
>   it up front, and why.
> - The last chunk is short. Handle it, and tell me which test proves it.
> - The Merkle root must commit to the leaf count so a dropped final chunk fails.
> - No `unwrap()` or `expect()`.
>
> Build it one section at a time and show me each one before moving on — I have to
> explain this file to a teacher. Comment every non-obvious line with WHY and which
> attack it prevents.
