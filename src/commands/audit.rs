use crate::output;
use crate::parser;
use crate::rules::{audit_rules, run_rules};

pub fn run(path: &str, json: bool) -> i32 {
    let file = match parser::parse_file(path) {
        Ok(f) => f,
        Err(e) => {
            eprintln!("error: {e}");
            return 3;
        }
    };

    let rules = audit_rules();
    let diags = run_rules(&file, &rules);

    let has_errors = diags.iter().any(|d| d.severity == crate::types::Severity::Error);
    let has_warnings = diags.iter().any(|d| d.severity == crate::types::Severity::Warning);

    let exit_code = if has_errors { 2 } else if has_warnings { 1 } else { 0 };

    if json {
        let total = file.entries.iter().filter(|e| e.raw_line.contains('=')).count();
        output::print_json_diagnostics(&diags, total, exit_code);
    } else {
        output::print_audit(&diags);
    }

    exit_code
}
