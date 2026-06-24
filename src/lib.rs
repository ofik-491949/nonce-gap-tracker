//! Sequential nonce accounting for JSONL transaction logs.
//!
//! The crate ships a hand-written JSONL reader so the binary builds with an
//! empty dependency set, plus a gap report that records the first missing
//! nonce of each run.

pub mod error;
pub mod tracker;

pub use error::TrackerError;
pub use tracker::{is_hex_address, normalize_address, parse_line, GapReport, Transaction};
