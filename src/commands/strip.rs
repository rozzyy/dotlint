use crate::parser;

pub fn run(path: &str, output: Option<&str>) -> i32 {
    let lines = match parser::read_raw_lines(path) {
        Ok(l) => l,
        Err(e) => {
            eprintln!("error: {e}");
            return 3;
        }
    };

    let mut result = Vec::new();
    for line in &lines {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            result.push(line.clone());
            continue;
        }

        let work = trimmed.strip_prefix("export ").unwrap_or(trimmed);
        if let Some(eq_pos) = work.find('=') {
            let key = &work[..eq_pos];
            if trimmed.starts_with("export ") {
                result.push(format!("export {key}="));
            } else {
                result.push(format!("{key}="));
            }
        } else {
            result.push(line.clone());
        }
    }

    let content = result.join("\n");

    if let Some(out_path) = output {
        if let Err(e) = std::fs::write(out_path, &content) {
            eprintln!("error: cannot write {out_path}: {e}");
            return 3;
        }
        eprintln!("Wrote {out_path} ({} keys stripped)", lines.len());
    } else {
        print!("{content}");
    }

    0
}
