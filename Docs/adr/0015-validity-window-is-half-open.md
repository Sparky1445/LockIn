# ADR 0015 — The validity window is half-open, `[not_before, not_after)`

**Status:** Accepted · **Date:** 2026-12-08 · **Lane:** M1 L1 (Atharwa)
**Resolves:** `Docs/Context/KNOWN_CONTRADICTIONS.md` #2
**Requires a revision to:** `ARCHITECTURE.md` §1.3

---

## Context

`ARCHITECTURE.md` §1.3 prints a worked example with `epoch_len: 20250` for a
31-day window. The specified formula gives a different answer:

```
window     = 31 days = 2 678 400 s
epoch_len  = max(3600, ceil(2 678 400 / 32))
           = max(3600, 83 700)
           = 83 700 s
```

The printed value is **20 250**, which is roughly a quarter of the correct figure
and corresponds to no formula in the specification. It appears to be arithmetic
done once by hand and never checked.

The formula itself is sound, but it is only sound if the window is half-open.
With a closed window `[not_before, not_after]`, the instant `t = not_after`
yields `e(t) = floor(window / epoch_len)`, which can equal 32 — one past the last
valid epoch, with no slot allocated for it.

## Decision

**The validity window is half-open: `[not_before, not_after)`.** The instant
`not_after` is outside the window and yields no epoch.

The worked example in `ARCHITECTURE.md` §1.3 is wrong and must be corrected to
`epoch_len: 83700`.

### Why 32 slots always suffice

For any `t` in `[not_before, not_after)`:

```
epoch_len  ≥ ceil(window / 32)        (by definition)
⇒ 32 · epoch_len ≥ window
⇒ e(t) = floor((t − not_before) / epoch_len)
       ≤ floor((window − 1) / epoch_len)
       < 32
⇒ 0 ≤ e(t) ≤ 31                                                            ∎
```

The one-hour floor only ever makes `epoch_len` larger, which makes `e(t)`
smaller, so it cannot break the bound. A window shorter than 32 hours simply
uses fewer than 32 distinct epochs; the unused slots are still allocated and
still wrapped, which costs space but keeps the slot layout uniform.

## Consequences

**Positive.** `e(t)` provably lands in `0..=31`, so the slot index is total — no
out-of-range branch is needed, and no "what if the clock is exactly on the
boundary" case exists. `EPOCH_COUNT = 32` is a hard bound, not a usual case.

**Negative.** A window stated as "valid until 5 March" ends at the first instant
of 5 March, not the last. The UI must say *"until 4 March, 23:59"* or show the
exact timestamp, or users will believe they have a day they do not have. Record
this in the wire contract as a presentation rule.

**Expiry stays coarse.** The last epoch runs to the end of its slot, so access
can persist up to `epoch_len − 1` seconds past `not_after` for a client that
already holds that slot's share. For a 7-day window that is up to about 5 hours.
This is a property of epoch-keying, not a defect introduced here, and the report
already states it honestly.

## Implementation requirement

A test at each boundary, asserting:

- `e(not_before) == 0`
- `e(not_after − 1)` is defined and `≤ 31`
- `e(not_after)` is **refused**, not clamped to 31

The third is the one that matters. Clamping would silently extend every container
by one full epoch.

## Alternatives considered

**Closed window with `EPOCH_COUNT = 33`.** Rejected: it changes a constant that
`SPEC.md` §5.2 fixes at 32 and that the slot layout depends on, to buy an edge
case worth one instant.

**Clamp `e(t)` to 31.** Rejected outright: it converts an out-of-window request
into a valid one, which is a permissive default on the expiry path
(`CLAUDE.md` invariant 5, fail closed).
