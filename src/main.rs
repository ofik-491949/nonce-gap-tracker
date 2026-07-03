use std::env;
use std::fs;
use std::path::PathBuf;
use std::process;

use nonce_tracker::tracker::{is_hex_address, parse_line, GapReport};
use nonce_tracker::TrackerError;

struct Cli {
    log: PathBuf,
    address: String,
}

fn parse_args(args: &[String]) -> Result<Cli, TrackerError> {
    let mut log: Option<PathBuf> = None;
    let mut address: Option<String> = None;
    let mut index = 0;
    while index < args.len() {
        match args[index].as_str() {
            "--address" => {
                index += 1;
                let value = args.get(index).ok_or_else(|| TrackerError::Usage {
                    message: String::from("--address needs a value"),
                })?;
                address = Some(value.clone());
            }
            flag if flag.starts_with("--") => {
                return Err(TrackerError::Usage { message: format!("unknown flag {}", flag) });
            }
            value => {
                if log.is_some() {
                    return Err(TrackerError::Usage {
                        message: String::from("only one log path is accepted"),
                    });
                }
                log = Some(PathBuf::from(value));
            }
        }
        index += 1;
    }
    let log = log.ok_or_else(|| TrackerError::Usage {
        message: String::from("missing JSONL log path"),
    })?;
    let address = address.ok_or_else(|| TrackerError::Usage {
        message: String::from("missing --address"),
    })?;
    if !is_hex_address(&address) {
        return Err(TrackerError::Usage {
            message: format!("address {} is not 0x-prefixed hex", address),
        });
    }
    Ok(Cli { log, address })
}

fn run(args: &[String]) -> Result<i32, TrackerError> {
    let cli = parse_args(args)?;
    let text = fs::read_to_string(&cli.log).map_err(|err| TrackerError::Io {
        path: cli.log.display().to_string(),
        source: err.to_string(),
    })?;
    let mut transactions = Vec::new();
    for (offset, line) in text.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        transactions.push(parse_line(line, offset + 1)?);
    }
    let report = GapReport::build(&cli.address, &transactions);
    print!("{}", report.summary());
    Ok(if report.has_findings() { 1 } else { 0 })
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    match run(&args) {
        Ok(code) => process::exit(code),
        Err(err) => {
            eprintln!("error: {}", err);
            process::exit(2);
        }
    }
}
