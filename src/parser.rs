use crate::types::{EnvEntry, EnvFile};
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
    let mut entries = Vec::new();

    for (i, line) in reader.lines().enumerate() {
        let raw = line.map_err(|e| format!("Read error at line {}: {e}", i + 1))?;
        if let Some(entry) = parse_line(i + 1, &raw) {
            entries.push(entry);
        }
    }

    Ok(EnvFile {
        path: path.to_string(),
        entries,
    })
}

fn parse_string(name: &str, content: &str) -> EnvFile {
    let mut entries = Vec::new();
    for (i, raw) in content.lines().enumerate() {
        if let Some(entry) = parse_line(i + 1, raw) {
            entries.push(entry);
        }
    }
    EnvFile {
        path: name.to_string(),
        entries,
    }
}

fn parse_line(line_number: usize, raw: &str) -> Option<EnvEntry> {
    let trimmed = raw.trim();

    if trimmed.is_empty() || trimmed.starts_with('#') {
        return None;
    }

    // Strip optional `export ` prefix
    let line = trimmed.strip_prefix("export ").unwrap_or(trimmed);

    let eq_pos = match line.find('=') {
        Some(pos) => pos,
        None => {
            // Line without '=' — still return as entry so check can flag it
            return Some(EnvEntry {
                line_number,
                key: line.to_string(),
                value: String::new(),
                raw_line: raw.to_string(),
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
}
