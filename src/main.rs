use std::{env, process::ExitCode};

const DATA: &str = include_str!("../examples/knowledge.tsv");

fn route(project: &str, release: &str, query: &str) -> Result<Option<String>, String> {
    let normalized = query.to_lowercase();
    let feature = match normalized.trim() {
        "login" | "đăng nhập" | "kiểm thử đăng nhập" | "sign in" => "login",
        _ => return Ok(None),
    };
    let mut has_rule = false;
    let mut results = Vec::new();
    for (index, row) in DATA.lines().enumerate().skip(1) {
        let fields: Vec<_> = row.split('\t').collect();
        if fields.len() != 8 || fields.iter().any(|field| field.trim().is_empty()) {
            return Err(format!("Invalid record at line {}", index + 1));
        }
        if fields[0] == project && fields[1] == release && fields[2] == feature
            && fields[5] == "active"
        {
            has_rule |= fields[4] == "rule";
            results.push(format!("{} {} [{}] {}", fields[3], fields[4], fields[6], fields[7]));
        }
    }
    Ok(has_rule.then(|| results.join("\n")))
}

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
