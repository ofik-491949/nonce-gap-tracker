use std::fmt;

/// Errors produced while reading or analysing a nonce log.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TrackerError {
    /// Command line arguments were missing or inconsistent.
    Usage { message: String },
    /// A JSONL record was not a well-formed object.
    MalformedLine { line: usize, reason: String },
    /// The nonce field was absent or not a decimal integer.
    InvalidNonce { line: usize, raw: String },
    /// The address field was absent or not a 0x-prefixed hex string.
    InvalidAddress { line: usize, raw: String },
    /// A nonce was observed after a run of missing values.
    NonceGap { expected: u64, found: u64 },
    /// The same nonce appeared more than once for the tracked address.
    DuplicateNonce { nonce: u64 },
    /// The log file could not be read.
    Io { path: String, source: String },
}

impl fmt::Display for TrackerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TrackerError::Usage { message } => write!(f, "usage error: {}", message),
            TrackerError::MalformedLine { line, reason } => {
                write!(f, "line {}: malformed record ({})", line, reason)
            }
            TrackerError::InvalidNonce { line, raw } => {
                write!(f, "line {}: invalid nonce {:?}", line, raw)
            }
            TrackerError::InvalidAddress { line, raw } => {
                write!(f, "line {}: invalid address {:?}", line, raw)
            }
            TrackerError::NonceGap { expected, found } => {
                write!(f, "gap: expected nonce {} but found {}", expected, found)
            }
            TrackerError::DuplicateNonce { nonce } => write!(f, "duplicate nonce {}", nonce),
            TrackerError::Io { path, source } => write!(f, "cannot read {}: {}", path, source),
        }
    }
}

impl std::error::Error for TrackerError {}
