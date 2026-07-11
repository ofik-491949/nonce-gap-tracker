use nonce_tracker::{parse_line, GapReport, TrackerError, Transaction};

fn record(address: &str, nonce: u64) -> String {
    format!("{{\"from\":\"{}\",\"nonce\":{},\"hash\":\"0xdead\"}}", address, nonce)
}

fn collect(address: &str, nonces: &[u64]) -> Vec<Transaction> {
    nonces
        .iter()
        .map(|nonce| parse_line(&record(address, *nonce), 1).expect("record parses"))
        .collect()
}

#[test]
fn parses_address_nonce_and_hash() {
    let tx = parse_line(&record("0xABC", 7), 3).expect("record parses");
    assert_eq!(tx.address, "0xabc");
    assert_eq!(tx.nonce, 7);
    assert_eq!(tx.hash.as_deref(), Some("0xdead"));
}

#[test]
fn rejects_non_numeric_nonce() {
    let err = parse_line("{\"from\":\"0xabc\",\"nonce\":\"seven\"}", 4).unwrap_err();
    assert_eq!(err, TrackerError::InvalidNonce { line: 4, raw: String::from("seven") });
}

#[test]
fn rejects_missing_address() {
    let err = parse_line("{\"nonce\":2}", 9).unwrap_err();
    assert_eq!(err, TrackerError::InvalidAddress { line: 9, raw: String::new() });
}

#[test]
fn reports_first_gap_of_each_run() {
    let txs = collect("0xabc", &[0, 1, 3, 6]);
    let report = GapReport::build("0xabc", &txs);
    assert_eq!(report.gaps, vec![(2, 3), (4, 6)]);
    assert!(report.has_findings());
}

#[test]
fn collapses_duplicate_nonces() {
    let txs = collect("0xabc", &[1, 1, 2]);
    let report = GapReport::build("0xabc", &txs);
    assert_eq!(report.duplicates, vec![1]);
    assert!(report.gaps.is_empty());
    assert!(report.has_findings());
}

#[test]
fn ignores_transactions_from_other_accounts() {
    let mut txs = collect("0xabc", &[0, 1]);
    txs.extend(collect("0xdef", &[5]));
    let report = GapReport::build("0xabc", &txs);
    assert!(!report.has_findings());
    assert_eq!(report.observed, vec![0, 1]);
}
