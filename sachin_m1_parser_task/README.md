# Sachin's M1 parser-testing starter files

Files included:
- `crates/safeit-format/src/preamble_tests.rs` — 23 concrete parser checks plus
  an explicitly documented placeholder for the serialization round-trip test.
- `crates/safeit-format/BREAK_LOG.md` — six mutation-test predictions/outcomes.

## Important before integration

The GitHub task card specifies the parser function signatures and error names,
but it does not specify the exact `Preamble` serializer API or the Rust module
layout. The test file therefore assumes it is included as a child test module
where `parse_inner` and `Error` are visible. Confirm the visibility and exact
error type with Prince before compiling.

The task card requires 24 tests. The source currently contains 23 executable
tests; the 24th round-trip test is intentionally left as a documented
integration point because inventing a serializer method would be unsafe and
likely wrong. Add it as soon as the actual serialization API is agreed.

`valid()` is based on `Docs/SPEC.md` §1: 0x40-byte preamble, little-endian
fields, version 0x0001, suite 0x0001, known flags only, reserved bytes zero,
and a UUIDv7-shaped container ID. Verify each field with the project owner
before treating the helper as final.
