# 0017. Default Chunking Parameters

Date: 2026-12-11
Status: Accepted

## Context

`SPEC.md` bounds valid chunk sizes between `MIN_CHUNK_SIZE` (4 KiB) and `MAX_CHUNK_SIZE` (64 MiB), and prior drafts of the report reference a 1 MiB chunk size without normative backing in the specification. Because every chunk is independently authenticated with an AEAD tag and hashed as a leaf in the container's Merkle tree, the default `CHUNK_SIZE` directly governs storage overhead, verification metadata size, peak memory footprint during streaming, and random-access read granularity.

Additionally, two invariants flagged in M1 must hold in the implementation alongside this decision:
1. `MAX_CHUNKS` is `(1 << 32) - 1` (not `1 << 32`), enforced via compile-time assertion in `limits.rs`.
2. Per-chunk AEAD Additional Authenticated Data (AAD) encodes both chunk index and total chunk count as little-endian 64-bit integers (`LE64`), resolving the `LE32` defect from `SPEC v0.1`.

## Decision

Set the default `CHUNK_SIZE` to **1 MiB (`1_048_576` bytes)**.

Keep `MIN_CHUNK_SIZE = 4 KiB` (`4_096` bytes) as the lower bound to prevent pathological metadata inflation on small payloads or constrained devices, and keep `MAX_CHUNK_SIZE = 64 MiB` (`67_108_864` bytes) as the upper bound to cap worst-case buffer allocation when reading untrusted or high-throughput archives.

## Consequences

- **Low authentication & tree overhead:** For a 1 GiB payload, 1 MiB chunks produce 1,024 leaves—keeping AEAD tag overhead (16 bytes/chunk = 16 KiB total, ~0.0015%) and Merkle proof paths (10 hashes = 320 bytes) negligible.
- **Bounded memory footprint:** Streaming readers and writers require only ~1 MiB per active chunk buffer (plus scratch space), making parallel chunk encryption/decryption practical without high RAM pressure.
- **Balanced random access:** Seeking to an arbitrary byte offset requires decrypting and verifying at most 1 MiB of ciphertext, which completes in sub-millisecond time on modern hardware.
- **Short-last-chunk behavior:** Any payload whose length is not an exact multiple of 1 MiB terminates with a single partial chunk in `[1, CHUNK_SIZE - 1]` bytes (with 0-byte payloads represented as zero chunks).

## Alternatives considered

- **4 KiB (`MIN_CHUNK_SIZE`):** Minimizes random-access read amplification and peak buffer size, but multiplies AEAD tag and Merkle leaf count by 256x compared to 1 MiB (~0.39% tag overhead alone and significantly larger serialized Merkle trees).
- **64 KiB – 256 KiB:** Good for small embedded targets, but increases syscall/AEAD framing frequency and Merkle tree size 4x–16x with minimal memory benefit on target desktop/server environments.
- **64 MiB (`MAX_CHUNK_SIZE`):** Minimizes tree depth, but forces readers to buffer and authenticate 64 MiB before releasing a single verified byte, degrading random-access latency and streaming memory usage.
