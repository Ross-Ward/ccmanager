//! `statusline` command: read the status line JSON from stdin and print the
//! rendered line to stdout.

use std::io::Read;
use std::process::ExitCode;

use crate::payload::StatusLinePayload;
use crate::render;

pub fn run() -> ExitCode {
    let mut input = String::new();
    if let Err(error) = std::io::stdin().read_to_string(&mut input) {
        eprintln!("Failed to read status line input from stdin: {error}");
        return ExitCode::FAILURE;
    }

    if input.trim().is_empty() {
        eprintln!("No status line input received on stdin.");
        return ExitCode::FAILURE;
    }

    let payload: StatusLinePayload = match serde_json::from_str(&input) {
        Ok(payload) => payload,
        Err(error) => {
            eprintln!("Failed to parse status line JSON: {error}");
            return ExitCode::FAILURE;
        }
    };

    println!("{}", render::format_status_line(&payload));
    ExitCode::SUCCESS
}
