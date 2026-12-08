# M1 Break Log — Sachin

Branch: `Sachin_m1` (card said `m1/sachin-tests`)
Target: `crates/safeit-format/src/preamble.rs`
Purpose: demonstrate that each validation check is necessary.
Run: 8 December 2026, against the merged `Codebase-Module-1` workspace, `cargo 1.97.0`.

> Method. Delete exactly one check, run `cargo test -p safeit-format`, record which
> tests went red, restore the check, re-run. Predictions were written before the
> mutation, in the earlier revision of this file, and are reproduced unchanged.

## Results

| Check removed | Predicted red (written first) | Actually went red | Restored |
|---|---|---|---|
| Input length check | `a_preamble_shorter_than_64_bytes_is_refused` | **6** — `an_empty_preamble_is_refused`, `a_preamble_shorter_than_64_bytes_is_refused`, `the_public_parser_reports_only_denied`, plus Prince's `zero_length_input_is_refused`, `sixty_three_byte_input_is_refused`, `public_parse_collapses_internal_errors_to_denied` | yes |
| Magic check | `a_file_that_does_not_start_with_sfit_is_refused` | **6** — that test, `the_tifs_end_magic_is_not_accepted_as_start_magic`, `the_public_parser_reports_only_denied`, plus Prince's `non_sfit_magic_is_refused`, `trailer_magic_is_not_accepted_as_header_magic`, `public_parse_collapses_internal_errors_to_denied` | yes |
| Reserved-bytes check | `a_nonzero_first_reserved_byte_is_refused`, `a_nonzero_last_reserved_byte_is_refused` | **4** — both predicted, plus Prince's two equivalents | yes |
| Flags check | `flag_bit_eight_is_refused`, `flag_bit_thirty_one_is_refused` | **4** — both predicted, plus Prince's `unknown_low_reserved_flag_bit_is_refused`, `highest_unknown_flag_bit_is_refused` | yes |
| `header_len` cap | `header_length_above_the_cap_is_refused`, `a_u32_max_header_length_is_refused` | **4** — both predicted, plus Prince's two equivalents | yes |
| Chunk-size range check | `a_chunk_size_below_the_floor_is_refused`, `a_chunk_size_above_the_ceiling_is_refused`, `a_zero_chunk_size_is_refused` | **6** — all three predicted, plus Prince's three equivalents | yes |

**Every prediction was correct.** No mutation passed silently, so no check in
`parse_inner` is decorative. All six were restored and `cargo test --workspace`
is green at 60 tests.

## What the extra failures mean

Each mutation broke roughly twice as many tests as predicted, because Prince's
own test module covers the same checks from the implementer's side. The
predictions named only this file's tests and were right about every one of them.

Two cases deserve comment.

**Removing the length check broke `the_public_parser_reports_only_denied`.** That
test does not mention length at all; it asserts that the public `parse()` returns
an anonymous refusal. It went red because with the length check gone, the empty
input it feeds in no longer refuses — so the test that guards the error-oracle
property is also, incidentally, a liveness check on the first validation step.
That coupling was not designed and is worth knowing about.

**Removing the magic check broke the same test, for the same reason.** Two
unrelated-looking deletions take out the same oracle test. If that test ever goes
red in CI, the cause is as likely to be a missing early check as a leaked error.

## Finding for the M2 retrospective

This suite and Prince's suite are near-identical in coverage: same error variants,
same boundaries, frequently the same assertion in different words. `M1-README.md`
warns about exactly this — *"If Sachin's tests all pass the moment Prince's code
lands, one of them did it wrong."* They did all pass on first integration.

The cause is structural, not anyone's fault: both suites were written from the
same table in the same task card, so the Break lane re-derived the implementer's
checklist instead of attacking it. For M2 the Break lane should write its cases
from `SPEC.md` directly, without reading the implementer's card, and should
include at least one case the specification does not mention — truncation
mid-section, a duplicated section, a length that is valid alone but invalid in
combination with another.

The duplication is not wasted: it is a genuine cross-check that two people read
SPEC §1 the same way. But it is not yet an adversarial test suite.

## Session evidence

- [x] Wrote each prediction before running the mutation
- [x] Ran the suite after each single-check deletion
- [x] Restored the check immediately after recording the outcome
- [x] `cargo test --workspace` passes after all checks restored — 60 tests
- [x] One mutation at a time; no two checks removed together
