## Container Format and Integrity Architecture

### Preamble Layout and Section Ordering

Every `.sfit` container begins with a fixed-width binary preamble followed by ordered, length-delimited sections so a parser can validate magic bytes, protocol version, and structural bounds before allocating payload buffers:

| Field | Size | Encoding | Purpose |
| :--- | :--- | :--- | :--- |
| Magic Bytes | Fixed | Raw Bytes | Identifies the `.sfit` container format |
| Format Version | Fixed | Little-Endian | Enforces wire compatibility (`v0.2`) |
| Flags / Cipher Suite | Fixed | Bitfield | Selects AEAD and KDF parameters |
| Chunk Size | 4 / 8 B | Little-Endian | Records the active chunk size (`[4 KiB, 64 MiB]`) |
| Chunk Count / Payload Len | 8 B | `LE64` | Upper-bounds allocation and detects truncation |

*(Match exact byte offsets in the table above against `Docs/SPEC.md §2`.)*

Following the preamble, sections appear in strict canonical order:
1. **Preamble** — magic, version, cryptographic parameters, and chunking metadata.
2. **Header / Key-Wrap Metadata** — salt, nonce base, and wrapped content key material.
3. **Encrypted Chunk Stream** — `N` sequential AEAD-sealed chunks, each authenticated with a 16-byte tag and bound to its position via `LE64` chunk index and `LE64` total chunk count in the Additional Authenticated Data (AAD).
4. **Merkle Footer / Root Commitment** — the binary Merkle tree commitment over all chunk digests and the total leaf count.

### Chunking Parameter Selection

While the specification permits chunk sizes from `MIN_CHUNK_SIZE = 4 KiB` to `MAX_CHUNK_SIZE = 64 MiB` and caps total chunks at `MAX_CHUNKS = (1 << 32) - 1`, implementations default to `CHUNK_SIZE = 1 MiB` (`1,048,576` bytes):

- **Metadata and Tag Overhead:** Each chunk incurs a fixed AEAD authentication tag and a 32-byte Merkle leaf hash. At 4 KiB, a 1 GiB file requires 262,144 chunks (~12 MiB of tag and leaf overhead). At 1 MiB, the same file requires 1,024 chunks (~48 KiB of tag and leaf overhead—under 0.005%).
- **Memory Footprint and Streaming:** Choosing 64 MiB minimizes tree depth but forces streaming readers and writers to buffer up to 64 MiB per worker before authenticating or emitting plaintext. A 1 MiB default bounds per-stream memory to ~1 MiB while enabling parallel chunk processing.
- **Random-Access Granularity:** Verifying an arbitrary byte range requires fetching and authenticating the enclosing chunk. A 1 MiB chunk keeps worst-case read amplification bounded to 1 MiB without bloating the Merkle index.

### Merkle Tree Commitment and Leaf-Count Binding

To allow selective chunk verification without downloading the entire archive, chunk ciphertexts (and their AEAD tags) are hashed into a binary Merkle tree whose root is authenticated in the container. Crucially, **the Merkle root commits explicitly to the total leaf count** (and domain-separates internal nodes from leaf nodes).

Without leaf-count binding in the root commitment, an attacker could exploit tree-padding or unbalanced-tree ambiguity—either truncating trailing chunks (a suffix-truncation attack where a valid subtree root is presented as the full file) or reinterpreting an internal node's hash as a leaf hash (second-preimage/extension ambiguity). Binding the exact `LE64` leaf count into the root calculation ensures that any dropped, appended, or re-framed chunk invalidates the root signature, even when the attacker controls non-terminal subtrees.
