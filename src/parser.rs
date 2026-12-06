use crate::types::{EnvEntry, EnvFile, Policy};
use std::io::{self, BufRead, Read};
use std::path::Path;

const MAX_FILE_SIZE: u64 = 10 * 1024 * 1024; // 10MB

pub fn parse_file(path: &str) -> Result<EnvFile, String> {
    if path == "-" {
        let mut buf = String::new();
        io::stdin()
            .read_to_string(&mut buf)
            .map_err(|e| format!("Failed to read stdin: {e}"))?;
        return Ok(parse_string("<stdin>", &buf));
    }

    let p = Path::new(path);
    if !p.exists() {
        return Err(format!("File not found: {path}"));
    }

    let meta = p.metadata().map_err(|e| format!("Cannot read {path}: {e}"))?;
    if meta.len() > MAX_FILE_SIZE {
        return Err(format!("{path} exceeds 10MB limit ({} bytes)", meta.len()));
    }

    let file = std::fs::File::open(p).map_err(|e| format!("Cannot open {path}: {e}"))?;
    let reader = io::BufReader::new(file);
    let lines: Vec<String> = reader
        .lines()
        .collect::<Result<_, _>>()
        .map_err(|e| format!("Read error: {e}"))?;

    Ok(parse_lines(path, &lines))
}

fn parse_string(name: &str, content: &str) -> EnvFile {
    let lines: Vec<String> = content.lines().map(|s| s.to_string()).collect();
    parse_lines(name, &lines)
}

fn parse_lines(name: &str, lines: &[String]) -> EnvFile {
    let mut entries = Vec::new();
    let mut pending_policies: Vec<Policy> = Vec::new();

    for (i, raw) in lines.iter().enumerate() {
        let trimmed = raw.trim();

        if trimmed.is_empty() {
            pending_policies.clear();
            continue;
        }

        if trimmed.starts_with('#') {
            if let Some(policies) = parse_policy_comment(trimmed) {
                pending_policies.extend(policies);
            } else {
                pending_policies.clear();
            }
            continue;
        }

        if let Some(mut entry) = parse_line(i + 1, raw) {
            entry.policies = std::mem::take(&mut pending_policies);
            entries.push(entry);
        } else {
            pending_policies.clear();
        }
    }

    EnvFile {
        path: name.to_string(),
        entries,
    }
}

fn parse_policy_comment(comment: &str) -> Option<Vec<Policy>> {
    let trimmed = comment.trim_start_matches('#').trim();
    if !trimmed.starts_with("dotlint:") {
        return None;
    }
    let spec = &trimmed["dotlint:".len()..];
    let mut policies = Vec::new();
    for part in spec.split(',') {
        let part = part.trim();
        if part.eq_ignore_ascii_case("required") {
            policies.push(Policy::Required);
        } else if part.eq_ignore_ascii_case("url") {
            policies.push(Policy::Url);
        } else if part.eq_ignore_ascii_case("port") {
            policies.push(Policy::Port);
        } else if part.eq_ignore_ascii_case("number") {
            policies.push(Policy::Number);
        } else if part.eq_ignore_ascii_case("boolean") {
            policies.push(Policy::Boolean);
        } else if part.eq_ignore_ascii_case("secret") {
            policies.push(Policy::Required);
        } else if let Some(n) = part.strip_prefix("min=") {
            if let Ok(n) = n.parse() {
                policies.push(Policy::MinLen(n));
            }
        } else if let Some(pat) = part.strip_prefix("pattern=") {
            policies.push(Policy::Pattern(pat.to_string()));
        }
    }
    if policies.is_empty() { None } else { Some(policies) }
}

fn parse_line(line_number: usize, raw: &str) -> Option<EnvEntry> {
    let trimmed = raw.trim();

    if trimmed.is_empty() || trimmed.starts_with('#') {
        return None;
    }

    let line = trimmed.strip_prefix("export ").unwrap_or(trimmed);

    let eq_pos = match line.find('=') {
        Some(pos) => pos,
        None => {
            return Some(EnvEntry {
                line_number,
                key: line.to_string(),
                value: String::new(),
                raw_line: raw.to_string(),
                policies: vec![],
            });
        }
    };

    let key = line[..eq_pos].trim().to_string();
    let raw_value = &line[eq_pos + 1..];
    let value = unquote(raw_value);

    Some(EnvEntry {
        line_number,
        key,
        value,
        raw_line: raw.to_string(),
        policies: vec![],
    })
}

fn unquote(s: &str) -> String {
    let trimmed = s.trim();
    if trimmed.len() >= 2
        && ((trimmed.starts_with('"') && trimmed.ends_with('"'))
            || (trimmed.starts_with('\'') && trimmed.ends_with('\'')))
    {
        return trimmed[1..trimmed.len() - 1].to_string();
    }
    if let Some(pos) = trimmed.find(" #") {
        return trimmed[..pos].trim().to_string();
    }
    trimmed.to_string()
}

/// Read raw lines from a file (preserving comments, blanks, structure)
pub fn read_raw_lines(path: &str) -> Result<Vec<String>, String> {
    let p = Path::new(path);
    if !p.exists() {
        return Err(format!("File not found: {path}"));
    }
    let content = std::fs::read_to_string(p).map_err(|e| format!("Cannot read {path}: {e}"))?;
    Ok(content.lines().map(|s| s.to_string()).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn basic_key_value() {
        let e = parse_line(1, "FOO=bar").unwrap();
        assert_eq!(e.key, "FOO");
        assert_eq!(e.value, "bar");
    }

    #[test]
    fn quoted_value() {
        let e = parse_line(1, r#"FOO="hello world""#).unwrap();
        assert_eq!(e.value, "hello world");
    }

    #[test]
    fn single_quoted() {
        let e = parse_line(1, "FOO='hello'").unwrap();
        assert_eq!(e.value, "hello");
    }

    #[test]
    fn export_prefix() {
        let e = parse_line(1, "export DB_HOST=localhost").unwrap();
        assert_eq!(e.key, "DB_HOST");
        assert_eq!(e.value, "localhost");
    }

    #[test]
    fn inline_comment() {
        let e = parse_line(1, "PORT=3000 # dev port").unwrap();
        assert_eq!(e.value, "3000");
    }

    #[test]
    fn empty_value() {
        let e = parse_line(1, "EMPTY=").unwrap();
        assert_eq!(e.key, "EMPTY");
        assert_eq!(e.value, "");
    }

    #[test]
    fn comment_line() {
        assert!(parse_line(1, "# this is a comment").is_none());
    }

    #[test]
    fn blank_line() {
        assert!(parse_line(1, "").is_none());
        assert!(parse_line(1, "   ").is_none());
    }

    #[test]
    fn no_equals() {
        let e = parse_line(1, "MALFORMED_LINE").unwrap();
        assert_eq!(e.key, "MALFORMED_LINE");
        assert_eq!(e.value, "");
    }

    #[test]
    fn policy_required() {
        let p = parse_policy_comment("# dotlint:required").unwrap();
        assert_eq!(p, vec![Policy::Required]);
    }

    #[test]
    fn policy_multiple() {
        let p = parse_policy_comment("# dotlint:required,url,min=3").unwrap();
        assert_eq!(p, vec![Policy::Required, Policy::Url, Policy::MinLen(3)]);
    }

    #[test]
    fn policy_not_a_policy() {
        assert!(parse_policy_comment("# just a comment").is_none());
    }

    #[test]
    fn policy_attached_to_entry() {
        let lines = vec![
            "# dotlint:required,url".to_string(),
            "DATABASE_URL=postgres://localhost/db".to_string(),
        ];
        let file = parse_lines("test", &lines);
        assert_eq!(file.entries.len(), 1);
        assert_eq!(file.entries[0].policies, vec![Policy::Required, Policy::Url]);
    }
}
