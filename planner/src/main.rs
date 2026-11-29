//! `storage-planner < input.json` writes the plan as JSON. Exit code 2: bad input.

use std::io::Read;
use std::process::ExitCode;

/// Input larger than this is a mistake.
const LIMIT: u64 = 1024 * 1024;

fn main() -> ExitCode {
    let mut text = String::new();
    if let Err(error) = std::io::stdin().take(LIMIT).read_to_string(&mut text) {
        eprintln!("cannot read the input: {error}");
        return ExitCode::from(2);
    }
    let input: storage_planner::Input = match serde_json::from_str(&text) {
        Ok(input) => input,
        Err(error) => {
            eprintln!("invalid input: {error}");
            return ExitCode::from(2);
        }
    };
    match storage_planner::plan(&input) {
        Ok(plan) => match serde_json::to_string_pretty(&plan) {
            Ok(json) => {
                println!("{json}");
                ExitCode::SUCCESS
            }
            Err(error) => {
                eprintln!("cannot write the plan: {error}");
                ExitCode::FAILURE
            }
        },
        Err(error) => {
            eprintln!("invalid input: {error}");
            ExitCode::from(2)
        }
    }
}
