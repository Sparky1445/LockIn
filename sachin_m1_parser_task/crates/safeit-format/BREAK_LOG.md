# M1 Break Log — Sachin

Branch: `m1/sachin-tests`  
Target: `crates/safeit-format` preamble parser  
Purpose: demonstrate that each validation check is necessary.

> Fill in predictions BEFORE deleting a check. Run the test suite, record the
> actual failing test(s), restore the check, and rerun the suite. Do not commit
> with any check removed.

| Check temporarily removed | Predicted test(s) that go red (write before run) | Actual test(s) that went red | Restored? |
|---|---|---|---|
| Input length check | `a_preamble_shorter_than_64_bytes_is_refused` | TODO | TODO |
| Magic check | `a_file_that_does_not_start_with_sfit_is_refused` | TODO | TODO |
| Reserved-bytes check | `a_nonzero_first_reserved_byte_is_refused`, `a_nonzero_last_reserved_byte_is_refused` | TODO | TODO |
| Flags check | `flag_bit_eight_is_refused`, `flag_bit_thirty_one_is_refused` | TODO | TODO |
| `header_len` cap | `header_length_above_the_cap_is_refused`, `a_u32_max_header_length_is_refused` | TODO | TODO |
| Chunk-size range check | `a_chunk_size_below_the_floor_is_refused`, `a_chunk_size_above_the_ceiling_is_refused`, `a_zero_chunk_size_is_refused` | TODO | TODO |

## Session evidence

- [ ] Wrote each prediction before running the mutation.
- [ ] Ran tests after each single-check deletion.
- [ ] Restored the check immediately after recording the outcome.
- [ ] `cargo test --workspace` passes after all checks are restored.
- [ ] Saved command output / commit reference: TODO

## Notes

Record any unexpected failure, compile issue, or mismatch with `Docs/SPEC.md`
here. Do not change a test vector or silently alter the specification to make
a test pass.
