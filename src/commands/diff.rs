use crate::output::{self, DiffEntry, DiffKind};
use crate::parser;
use std::collections::HashMap;

pub fn run(left_path: &str, right_path: &str) -> i32 {
    let left = match parser::parse_file(left_path) {
        Ok(f) => f,
        Err(e) => {
            eprintln!("error: {e}");
            return 3;
        }
    };
    let right = match parser::parse_file(right_path) {
        Ok(f) => f,
        Err(e) => {
            eprintln!("error: {e}");
            return 3;
        }
    };

    let left_map: HashMap<&str, &str> = left
        .entries
        .iter()
        .filter(|e| e.raw_line.contains('='))
        .map(|e| (e.key.as_str(), e.value.as_str()))
        .collect();

    let right_map: HashMap<&str, &str> = right
        .entries
        .iter()
        .filter(|e| e.raw_line.contains('='))
        .map(|e| (e.key.as_str(), e.value.as_str()))
        .collect();

    let mut entries = Vec::new();
    let mut unchanged = 0usize;

    // Keys in left
    for entry in &left.entries {
        if !entry.raw_line.contains('=') {
            continue;
        }
        match right_map.get(entry.key.as_str()) {
            None => entries.push(DiffEntry {
                key: entry.key.clone(),
                kind: DiffKind::Removed,
                left_value: entry.value.clone(),
                right_value: String::new(),
            }),
            Some(&rv) if rv != entry.value => entries.push(DiffEntry {
                key: entry.key.clone(),
                kind: DiffKind::Changed,
                left_value: entry.value.clone(),
                right_value: rv.to_string(),
            }),
            _ => unchanged += 1,
        }
    }

    // Keys only in right
    for entry in &right.entries {
        if !entry.raw_line.contains('=') {
            continue;
        }
        if !left_map.contains_key(entry.key.as_str()) {
            entries.push(DiffEntry {
                key: entry.key.clone(),
                kind: DiffKind::Added,
                left_value: String::new(),
                right_value: entry.value.clone(),
            });
        }
    }

    if entries.is_empty() {
        println!("No differences found.");
        return 0;
    }

    output::print_diff(left_path, right_path, &entries, unchanged);

    1
}
