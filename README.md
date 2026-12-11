# Frozen Known-Answer Test Vectors (`tests/vectors/`)

**DO NOT REGENERATE OR EDIT THESE FILES IN PLACE.**

These six `.sfit` files are the frozen wire-format contract established at the end of Module 2:

| File | Payload Description |
| :--- | :--- |
| `empty.sfit` | `0` bytes (empty payload) |
| `one-byte.sfit` | `1` byte (`0x42`) |
| `exact-chunk.sfit` | `1,048,576` bytes (exact `CHUNK_SIZE` = 1 MiB) |
| `chunk-plus-one.sfit` | `1,048,577` bytes (`CHUNK_SIZE + 1`, exercises short final chunk) |
| `multi-chunk.sfit` | `2,621,440` bytes (2.5 MiB: two full chunks + one 512 KiB short chunk) |
| `one-mib.sfit` | `1,048,576` bytes (1 MiB canonical reference payload) |

## Integrity Enforcement

`manifest.json` records the SHA-256 digest of every `.sfit` vector file and its input payload. The integration test suite asserts these SHA-256 digests before running parser/reader verification. Modifying a vector file in place will fail the hash check immediately.

## What to Do When a Vector Fails

1. **Treat the failure as a format-breaking change**, not a stale test.
2. Inspect `git diff` on the writer, framing, AAD (`LE64` index/count), preamble layout, or Merkle tree construction to identify what altered the wire bytes.
3. Either revert the unintended wire change or, if an intentional spec revision is required, escalate to a new spec version and ADR rather than overwriting frozen M2 vectors.
