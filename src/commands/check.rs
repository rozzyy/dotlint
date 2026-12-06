use crate::output;
use crate::parser;
use crate::rules::{all_rules, run_rules};
use crate::types::Severity;

pub fn run(path: &str, strict: bool, json: bool) -> i32 {
    let file = match parser::parse_file(path) {
        Ok(f) => f,
        Err(e) => {
            eprintln!("error: {e}");
            return 3;
        }
    };

    let rules = all_rules(strict);
    let diags = run_rules(&file, &rules);

    let total = file.entries.iter().filter(|e| e.raw_line.contains('=')).count();
    let has_errors = diags.iter().any(|d| d.severity == Severity::Error);
    let has_warnings = diags.iter().any(|d| d.severity == Severity::Warning);

    let exit_code = if has_errors { 2 } else if has_warnings { 1 } else { 0 };

    if json {
        output::print_json_diagnostics(&diags, total, exit_code);
    } else {
        output::print_diagnostics(&diags, total);
    }

    exit_code
}
