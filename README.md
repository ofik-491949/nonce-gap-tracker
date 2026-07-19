# nonce-gap-tracker

Reads a JSONL transaction log and reports sequential nonce gaps and duplicate
nonces for a single account address. Records are matched after lowercasing the
address; nonces are parsed as unsigned 64-bit integers and sorted before the
scan, so unsorted logs are accepted.

```
cargo run --quiet -- txs.jsonl --address 0xabc
```

Exit status is 0 for a clean sequence, 1 when a gap or duplicate is reported,
and 2 for usage or parse errors.
