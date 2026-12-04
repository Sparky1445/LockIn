//! Error types for the SafeIT format boundary.

/// The single public refusal returned for every invalid preamble.
///
/// This type intentionally carries no parse-specific detail. A caller may attach an opaque
/// reference generated at its external request boundary; the parser must not reveal whether a
/// file failed magic, version, bounds, flags, or arithmetic validation.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Denied;

/// Detailed parser failures, visible only inside this crate and its unit tests.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Error {
    ShortInput,
    BadMagic,
    BadVersion,
    ReservedNonZero,
    UnknownFlags,
    LengthCap,
    ChunkSize,
    SectionRange,
}
