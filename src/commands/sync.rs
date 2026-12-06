use crate::output;
use crate::parser;
use std::collections::HashSet;

pub fn run(source_path: &str, target_path: &str) -> i32 {
    let source = match parser::parse_file(source_path) {
        Ok(f) => f,
        Err(e) => {
            eprintln!("error: {e}");
            return 3;
        }
    };
    let target = match parser::parse_file(target_path) {
        Ok(f) => f,
        Err(e) => {
            eprintln!("error: {e}");
            return 3;
        }
    };

    let source_keys: HashSet<&str> = source
        .entries
        .iter()
        .filter(|e| e.raw_line.contains('='))
        .map(|e| e.key.as_str())
        .collect();

    let target_keys: HashSet<&str> = target
        .entries
        .iter()
        .filter(|e| e.raw_line.contains('='))
        .map(|e| e.key.as_str())
        .collect();

    let missing: Vec<String> = source_keys
        .difference(&target_keys)
        .map(|s| s.to_string())
        .collect();

    let extra: Vec<String> = target_keys
        .difference(&source_keys)
        .map(|s| s.to_string())
        .collect();

    output::print_sync(&missing, &extra, source_path, target_path);

    if !missing.is_empty() {
        2
    } else if !extra.is_empty() {
        1
    } else {
        0
    }
}
