use crate::error::TrackerError;

/// A transaction extracted from one JSONL record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Transaction {
    pub address: String,
    pub nonce: u64,
    pub hash: Option<String>,
}

/// Lowercase an address so checksummed and plain forms compare equal.
pub fn normalize_address(raw: &str) -> String {
    raw.trim().to_ascii_lowercase()
}

/// Accept `0x` followed by 1 to 40 hexadecimal digits.
pub fn is_hex_address(raw: &str) -> bool {
    let body = match raw.strip_prefix("0x").or_else(|| raw.strip_prefix("0X")) {
        Some(body) => body,
        None => return false,
    };
    !body.is_empty() && body.len() <= 40 && body.chars().all(|c| c.is_ascii_hexdigit())
}

/// Parse one JSONL record into a [`Transaction`].
pub fn parse_line(line: &str, line_no: usize) -> Result<Transaction, TrackerError> {
    let trimmed = line.trim();
    if !trimmed.starts_with('{') || !trimmed.ends_with('}') {
        return Err(TrackerError::MalformedLine {
            line: line_no,
            reason: String::from("record must be a JSON object"),
        });
    }
    let address_raw = field_value(trimmed, "from")
        .or_else(|| field_value(trimmed, "address"))
        .ok_or_else(|| TrackerError::InvalidAddress { line: line_no, raw: String::new() })?;
    if !is_hex_address(address_raw) {
        return Err(TrackerError::InvalidAddress {
            line: line_no,
            raw: String::from(address_raw),
        });
    }
    let nonce_raw = field_value(trimmed, "nonce")
        .ok_or_else(|| TrackerError::InvalidNonce { line: line_no, raw: String::new() })?;
    let nonce = nonce_raw.parse::<u64>().map_err(|_| TrackerError::InvalidNonce {
        line: line_no,
        raw: String::from(nonce_raw),
    })?;
    let hash = field_value(trimmed, "hash").map(String::from);
    Ok(Transaction { address: normalize_address(address_raw), nonce, hash })
}

fn field_value<'a>(line: &'a str, key: &str) -> Option<&'a str> {
    let needle = format!("\"{}\"", key);
    let start = line.find(&needle)? + needle.len();
    let rest = line[start..].trim_start();
    let rest = rest.strip_prefix(':')?.trim_start();
    if let Some(quoted) = rest.strip_prefix('"') {
        let end = quoted.find('"')?;
        Some(&quoted[..end])
    } else {
        let end = rest.find(|c: char| c == ',' || c == '}').unwrap_or(rest.len());
        Some(rest[..end].trim())
    }
}
