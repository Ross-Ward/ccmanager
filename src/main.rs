use std::process::ExitCode;

mod backlog;
mod git;
mod links;
mod payload;
mod render;
mod statusline;

const HELP: &str = "\
ClaudeCodeManager - manage Claude Code configuration

Usage:
  ccmanager statusline   Render the Claude Code status line (reads JSON on stdin)
  ccmanager sl           Alias for `statusline`
  ccmanager --help       Show this help
";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("statusline") | Some("sl") => statusline::run(),
        Some("--help") | Some("-h") | None => {
            print!("{HELP}");
            ExitCode::SUCCESS
        }
        Some(other) => {
            eprintln!("Unknown command: {other}\n\n{HELP}");
            ExitCode::FAILURE
        }
    }
}
