# M2 — The container on disk

**Weeks:** W03–W05, three weeks · **Module exit, not a date:** see `Docs/MODULE_PLAN.md` §2
**Branch per person. Merge in lane order at the end.**

---

## Read this before you start

M2 is where `.sfit` stops being a specification and becomes a file. By the end of
it, a container can be written, read back byte-for-byte, and refused when it has
been tampered with. **There is still no encryption** — the payload is written in
the clear. That is deliberate: getting the layout, the lengths and the integrity
tree right is hard enough on its own, and doing it without crypto means every
failure has exactly one cause.

The module ends with `tests/vectors/` frozen. **After that the format is a
contract.** A failing vector from then on means the format changed, and that is
the finding, not the obstacle.

### What changed since M1

Sachin has moved to UI/UX. The code team is four, and the five lanes are now
four — Wire has been folded into Prove. Seats: `A` Atharwa, `P` Prince,
`K` Kavy, `V` Avinash.

---

## Who does what

| Person | Lane | The one sentence |
|---|---|---|
| **Prince** | L1 Build | `write_container` — turn a payload and a header into a byte-exact `.sfit` |
| **Atharwa** | L2 Build | `read_container` — the inverse, streaming, every length checked before it is trusted |
| **Kavy** | L3 Break | Round-trip and truncation tests, written **before** the writer exists |
| **Avinash** | L4 Prove & Wire | The frozen vectors and their generator, the chunking ADR, the report section |

Your card is `M2-<YOURNAME>.md` in this folder.

### Why these assignments

Prince wrote the preamble parser in M1, so he knows the format better than
anyone — the writer is the piece where that knowledge pays. Atharwa takes the
reader because it must agree with the writer exactly, and the two need to be in
constant contact. Kavy breaks: he built the workspace in M1 and has not yet
written format code, and attacking it is the fastest way to learn it. Avinash
proves, which is his strength, and owns the vectors because freezing them is a
documentation act as much as a coding one.

This breaks the no-repeat rotation for two people. That was a deliberate trade:
M1 lost two of five lanes, and M2 ends with an irreversible freeze.

---

## The dependency that matters

```
Prince's write_container  ──>  Atharwa reads what it produces
                          ──>  Avinash's vectors are its output, frozen
Kavy's tests  ───────────────> run against both, written first
```

**Prince and Atharwa must agree the two signatures in writing on day one**, in
the group chat, before either writes code. Kavy writes his tests against those
signatures, not against either implementation.

Proposed, to be confirmed between them:

```rust
pub fn write_container<W: Write>(sink: &mut W, header: &Header, payload: &mut impl Read)
    -> Result<u64, Denied>;          // returns TOTAL_LEN

pub fn read_container<R: Read + Seek>(src: &mut R)
    -> Result<Container, Denied>;
```

**Avinash does not generate vectors until week three.** A frozen vector produced
from a writer that is still changing is worse than no vector, because it freezes
a bug.

---

## The week

| Week | What happens |
|---|---|
| **W03** | Signatures agreed in writing. Kavy writes the truncation suite against them. Prince starts the writer. Atharwa reads `SPEC.md` §2–§3 and starts the reader skeleton. Avinash drafts the chunking ADR. |
| **W04** | Writer and reader meet. First successful round-trip. Kavy's suite starts going from red to green — expect failures, that is the point. |
| **W05** | Vectors generated and **frozen**. ADR merged. Report section drafted. Everything green on all four machines. |

### Merge order

1. **Prince** — the writer
2. **Atharwa** — the reader
3. **Kavy** — the test suite *(expect failures here; fix them together)*
4. **Avinash** — vectors, generator, ADR, report section

---

## Module exit — all five must hold

- [ ] Round-trip holds for **0 bytes, 1 byte, 1 MiB, and a payload larger than one chunk**
- [ ] A file cut at **any** byte is refused
- [ ] Every malformed input is refused with the opaque `Denied` and nothing else
- [ ] `tests/vectors/` exists, is frozen, and the generator that produced it is committed
- [ ] The Merkle root commits to the leaf count, so chunks cannot be dropped silently

## What must not happen

**Editing a test vector to make a test pass.** If a vector fails, the format
changed. Find out why.

## Still open from M1

Avinash's `Docs/WIRE_CONTRACT.md` marks a number of fields `PROPOSED`. Atharwa
owes him sign-off on those. It does not block M2 — nothing here touches the
server — but it blocks M5, and the contract was meant to freeze at the end of M1.
