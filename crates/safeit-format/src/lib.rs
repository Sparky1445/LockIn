#![forbid(unsafe_code)]

//! SafeIT's untrusted container-format boundary.
//!
//! This crate parses only the fixed preamble at this stage. Every length is checked against
//! normative limits before downstream code may allocate from it. Public parsing deliberately
//! collapses internal causes into [`Denied`] so malformed files cannot become an error oracle.

pub mod error;
pub mod limits;
pub mod preamble;

pub use error::Denied;
pub use preamble::{parse, Preamble, END_MAGIC, KNOWN_FLAGS_MASK, MAGIC, PREAMBLE_LEN, VERSION};
