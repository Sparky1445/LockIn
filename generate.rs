//! Deterministic generator for frozen M2 `.sfit` known-answer test vectors.
//!
//! Run ONLY when intentionally bootstrapping M2 vectors after round-trip stability.
//! Once `tests/vectors/*.sfit` and `manifest.json` are committed, DO NOT re-run
//! to silence test failures.

use sha2::{Digest, Sha256};
use std::fs;
use std::path::Path;

const DEFAULT_CHUNK_SIZE: usize = 1024 * 1024; // 1 MiB (ADR 0017)

struct VectorSpec {
    filename: &'static str,
    description: &'static str,
    payload: Vec<u8>,
}

fn deterministic_payload(len: usize, seed_offset: u8) -> Vec<u8> {
    (0..len)
        .map(|i| ((i as u64).wrapping_mul(31).wrapping_add(seed_offset as u64) & 0xFF) as u8)
        .collect()
}

fn sha256_hex(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    format!("{:x}", hasher.finalize())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let out_dir = Path::new("tests/vectors");
    fs::create_dir_all(out_dir)?;

    let specs = vec![
        VectorSpec {
            filename: "empty.sfit",
            description: "0-byte payload",
            payload: vec![],
        },
        VectorSpec {
            filename: "one-byte.sfit",
            description: "1-byte payload",
            payload: vec![0x42],
        },
        VectorSpec {
            filename: "exact-chunk.sfit",
            description: "Exactly CHUNK_SIZE (1 MiB)",
            payload: deterministic_payload(DEFAULT_CHUNK_SIZE, 1),
        },
        VectorSpec {
            filename: "chunk-plus-one.sfit",
            description: "CHUNK_SIZE + 1 (short last chunk boundary)",
            payload: deterministic_payload(DEFAULT_CHUNK_SIZE + 1, 2),
        },
        VectorSpec {
            filename: "multi-chunk.sfit",
            description: "Multiple full chunks plus a short final chunk (2.5 MiB)",
            payload: deterministic_payload(2 * DEFAULT_CHUNK_SIZE + (DEFAULT_CHUNK_SIZE / 2), 3),
        },
        VectorSpec {
            filename: "one-mib.sfit",
            description: "1 MiB canonical payload",
            payload: deterministic_payload(DEFAULT_CHUNK_SIZE, 4),
        },
    ];

    let mut manifest_entries = Vec::new();

    for spec in &specs {
        // Wire your repo's deterministic writer entrypoint with fixed test key/salt/nonce here:
        // let container_bytes = lockin::writer::encode_deterministic(&spec.payload, DEFAULT_CHUNK_SIZE)?;
        let container_bytes: Vec<u8> = unimplemented!(
            "Connect repo deterministic writer function before running generator"
        );

        let file_path = out_dir.join(spec.filename);
        fs::write(&file_path, &container_bytes)?;

        manifest_entries.push(format!(
            "    {{\n      \"file\": \"{}\",\n      \"description\": \"{}\",\n      \"payload_len\": {},\n      \"payload_sha256\": \"{}\",\n      \"file_len\": {},\n      \"file_sha256\": \"{}\"\n    }}",
            spec.filename,
            spec.description,
            spec.payload.len(),
            sha256_hex(&spec.payload),
            container_bytes.len(),
            sha256_hex(&container_bytes),
        ));
    }

    let manifest_json = format!(
        "{{\n  \"format_version\": \"0.2\",\n  \"chunk_size\": {},\n  \"vectors\": [\n{}\n  ]\n}}\n",
        DEFAULT_CHUNK_SIZE,
        manifest_entries.join(",\n")
    );

    fs::write(out_dir.join("manifest.json"), manifest_json)?;
    println!("Generated {} vectors and manifest.json", specs.len());
    Ok(())
}
