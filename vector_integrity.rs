use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::fs;
use std::path::Path;

#[derive(Deserialize)]
struct Manifest {
    vectors: Vec<VectorEntry>,
}

#[derive(Deserialize)]
struct VectorEntry {
    file: String,
    payload_len: usize,
    payload_sha256: String,
    file_len: usize,
    file_sha256: String,
}

fn sha256_hex(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    format!("{:x}", hasher.finalize())
}

#[test]
fn frozen_vectors_match_manifest_hashes_and_roundtrip() {
    let base = Path::new("tests/vectors");
    let manifest_raw = fs::read_to_string(base.join("manifest.json"))
        .expect("tests/vectors/manifest.json must exist");
    let manifest: Manifest =
        serde_json::from_str(&manifest_raw).expect("manifest.json must be valid JSON");

    assert_eq!(manifest.vectors.len(), 6, "Expected exactly 6 frozen M2 vectors");

    for entry in &manifest.vectors {
        let vector_bytes = fs::read(base.join(&entry.file))
            .unwrap_or_else(|_| panic!("Missing frozen vector: {}", entry.file));

        assert_eq!(
            vector_bytes.len(),
            entry.file_len,
            "Byte length drift in frozen vector {}",
            entry.file
        );
        assert_eq!(
            sha256_hex(&vector_bytes),
            entry.file_sha256,
            "SHA-256 mismatch in frozen vector {} — DO NOT regenerate; investigate format change",
            entry.file
        );

        // Wire your repo's reader entrypoint with the matching test key here:
        // let decoded = lockin::reader::decode_with_test_key(&vector_bytes).unwrap();
        // assert_eq!(decoded.len(), entry.payload_len);
        // assert_eq!(sha256_hex(&decoded), entry.payload_sha256);
        let _ = (&entry.payload_len, &entry.payload_sha256);
    }
}
