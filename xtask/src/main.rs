//! Repository tasks.
//!
//! Run through the Cargo alias in `.cargo/config.toml`:
//!
//! ```text
//! cargo xtask i18n check
//! cargo xtask i18n generate
//! ```

mod i18n;

use std::process::ExitCode;

const USAGE: &str = "\
usage: cargo xtask <command>

commands:
  i18n check      validate the i18n catalogues (keys, placeholders, resource names)
  i18n generate   write Android string resources from the i18n catalogues
";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let command: Vec<&str> = args.iter().map(String::as_str).collect();

    match command.as_slice() {
        ["i18n", "check"] => report(i18n::check()),
        ["i18n", "generate"] => report(i18n::generate()),
        ["help" | "--help" | "-h"] => {
            print!("{USAGE}");
            ExitCode::SUCCESS
        }
        _ => {
            eprint!("{USAGE}");
            ExitCode::from(2)
        }
    }
}

fn report(result: Result<(), Vec<String>>) -> ExitCode {
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(problems) => {
            for problem in &problems {
                eprintln!("error: {problem}");
            }
            eprintln!("\n{} problem(s) found.", problems.len());
            ExitCode::FAILURE
        }
    }
}
