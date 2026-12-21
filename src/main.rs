use std::{env, process::ExitCode};

use virtual_qa::router::route;

fn main() -> ExitCode {
    let args: Vec<_> = env::args().skip(1).collect();
    if args.len() != 3 || args.iter().any(|s| s.trim().is_empty()) {
        eprintln!("Usage: virtual-qa PROJECT RELEASE QUERY");
        return ExitCode::FAILURE;
    }
    match route(&args[0], &args[1], &args[2]) {
        Ok(Some(context)) => {
            println!("{context}");
            ExitCode::SUCCESS
        }
        Ok(None) => {
            eprintln!("BLOCKED: no active rule for this scope");
            ExitCode::from(2)
        }
        Err(message) => {
            eprintln!("{message}");
            ExitCode::FAILURE
        }
    }
}
