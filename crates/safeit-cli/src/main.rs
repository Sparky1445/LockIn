#![forbid(unsafe_code)]

//! `safeit` — development and demonstration harness.
//!
//! Subcommands arrive with the modules that back them: `pack` and `open` in M6,
//! `enrol` in M4. Today it reports what the format layer knows and parses a
//! preamble from stdin if one is piped in, which is enough to prove the binary
//! links every crate and that the parser is reachable end to end.

use std::io::Read;

fn main() {
    println!("safeit {} — M1", env!("CARGO_PKG_VERSION"));
    println!(
        "format: magic {:?}, trailer {:?}, preamble {} bytes, version {:#06x}",
        core::str::from_utf8(&safeit_format::MAGIC).unwrap_or("?"),
        core::str::from_utf8(&safeit_format::END_MAGIC).unwrap_or("?"),
        safeit_format::PREAMBLE_LEN,
        safeit_format::VERSION,
    );
    println!(
        "linked: safeit-format, {}, {}, {}",
        safeit_crypto::MODULE,
        safeit_policy::MODULE,
        safeit_device::MODULE,
    );

    // If bytes are piped in, run them through the real parser. A refusal prints
    // the same single word the product would print: no cause, ever.
    let mut buf = Vec::new();
    if std::io::stdin().read_to_end(&mut buf).is_ok() && !buf.is_empty() {
        match safeit_format::parse(&buf) {
            Ok(preamble) => println!(
                "accepted: suite {:#06x}, chunk_size {}, container {:02x?}",
                preamble.suite,
                preamble.chunk_size,
                &preamble.container_id[..4],
            ),
            Err(_) => println!("Denied"),
        }
    }
}
