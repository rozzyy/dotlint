use crate::types::{Diagnostic, Severity};
use colored::Colorize;

pub fn mask_value(value: &str, force_mask: bool) -> String {
    if force_mask || value.len() > 8 {
        if value.len() <= 4 {
            return "*".repeat(value.len());
        }
        format!("{}...", &value[..4])
    } else {
        value.to_string()
    }
}

pub fn print_diagnostics(diags: &[Diagnostic], total_vars: usize) {
    println!("{} {} variables loaded", "✓".green(), total_vars);
    for d in diags {
        let icon = match d.severity {
            Severity::Error => "✗".red().to_string(),
            Severity::Warning => "⚠".yellow().to_string(),
        };
        println!("{icon} LINE {}: {}", d.line, d.message);
    }
    let errors = diags.iter().filter(|d| d.severity == Severity::Error).count();
    let warnings = diags.iter().filter(|d| d.severity == Severity::Warning).count();
    println!();
    if errors == 0 && warnings == 0 {
        println!("{}", "Result: all checks passed".green());
    } else {
        println!(
            "Result: {} error{}, {} warning{}",
            errors,
            if errors == 1 { "" } else { "s" },
            warnings,
            if warnings == 1 { "" } else { "s" },
        );
    }
}

pub fn print_audit(diags: &[Diagnostic]) {
    println!("{}", "🔒 Security Audit".bold());
    if diags.is_empty() {
        println!("{}", "No security issues found.".green());
        return;
    }
    for d in diags {
        let icon = match d.severity {
            Severity::Error => "✗".red().to_string(),
            Severity::Warning => "⚠".yellow().to_string(),
        };
        println!("{icon} LINE {}: {}", d.line, d.message);
    }
    let secrets = diags.iter().filter(|d| d.rule == "secret").count();
    let weak = diags.iter().filter(|d| d.rule == "weak-password").count();
    println!();
    let risk = if secrets > 0 { "HIGH" } else { "MEDIUM" };
    let risk_colored = if secrets > 0 {
        risk.red().bold().to_string()
    } else {
        risk.yellow().bold().to_string()
    };
    let mut parts = Vec::new();
    if secrets > 0 {
        parts.push(format!("{secrets} secret{} detected", if secrets == 1 { "" } else { "s" }));
    }
    if weak > 0 {
        parts.push(format!("{weak} weak credential{}", if weak == 1 { "" } else { "s" }));
    }
    println!("Risk: {risk_colored} — {}", parts.join(", "));
}

pub struct DiffEntry {
    pub key: String,
    pub kind: DiffKind,
    pub left_value: String,
    pub right_value: String,
}

pub enum DiffKind {
    Added,
    Removed,
    Changed,
}

pub fn print_diff(left_name: &str, right_name: &str, entries: &[DiffEntry], unchanged: usize) {
    let col_width = 30;
    println!(
        "  {:<width$} {}",
        left_name,
        right_name,
        width = col_width
    );
    println!("{}", "─".repeat(col_width * 2 + 2));
    for e in entries {
        match e.kind {
            DiffKind::Added => {
                println!(
                    "{} {:<width$} {}",
                    "+".green(),
                    e.key,
                    mask_value(&e.right_value, false),
                    width = col_width
                );
            }
            DiffKind::Removed => {
                println!(
                    "{} {:<width$} {}",
                    "-".red(),
                    format!("{}={}", e.key, mask_value(&e.left_value, false)),
                    "(missing)".dimmed(),
                    width = col_width
                );
            }
            DiffKind::Changed => {
                println!(
                    "{} {:<width$} {} → {}",
                    "~".yellow(),
                    e.key,
                    mask_value(&e.left_value, false),
                    mask_value(&e.right_value, false),
                    width = col_width
                );
            }
        }
    }
    let added = entries.iter().filter(|e| matches!(e.kind, DiffKind::Added)).count();
    let removed = entries.iter().filter(|e| matches!(e.kind, DiffKind::Removed)).count();
    let changed = entries.iter().filter(|e| matches!(e.kind, DiffKind::Changed)).count();
    println!();
    println!(
        "Summary: {} added, {} removed, {} changed, {} unchanged",
        added, removed, changed, unchanged
    );
}

pub fn print_sync(missing: &[String], extra: &[String], source: &str, target: &str) {
    if !missing.is_empty() {
        println!("Missing in {} (defined in {}):", target, source);
        for k in missing {
            println!("  {} {}", "✗".red(), k);
        }
    }
    if !extra.is_empty() {
        if !missing.is_empty() {
            println!();
        }
        println!("Extra in {} (not in {}):", target, source);
        for k in extra {
            println!("  {} {}", "⚠".yellow(), k);
        }
    }
    if missing.is_empty() && extra.is_empty() {
        println!("{}", "All keys in sync.".green());
        return;
    }
    println!();
    println!("Missing: {} | Extra: {}", missing.len(), extra.len());
}

pub fn print_json_diagnostics(diags: &[Diagnostic], total_vars: usize, exit_code: i32) {
    let items: Vec<serde_json_mini::Value> = diags
        .iter()
        .map(|d| {
            serde_json_mini::Value::Object(vec![
                ("line".into(), serde_json_mini::Value::Number(d.line as f64)),
                ("severity".into(), serde_json_mini::Value::Str(d.severity.to_string())),
                ("message".into(), serde_json_mini::Value::Str(d.message.clone())),
                ("rule".into(), serde_json_mini::Value::Str(d.rule.to_string())),
            ])
        })
        .collect();

    let obj = serde_json_mini::Value::Object(vec![
        ("total_variables".into(), serde_json_mini::Value::Number(total_vars as f64)),
        ("exit_code".into(), serde_json_mini::Value::Number(exit_code as f64)),
        ("diagnostics".into(), serde_json_mini::Value::Array(items)),
    ]);
    println!("{}", serde_json_mini::to_string(&obj));
}

// ponytail: minimal JSON output without serde. Good enough for jq.
mod serde_json_mini {
    pub enum Value {
        Str(String),
        Number(f64),
        Array(Vec<Value>),
        Object(Vec<(String, Value)>),
    }

    pub fn to_string(v: &Value) -> String {
        match v {
            Value::Str(s) => format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\"")),
            Value::Number(n) => {
                if *n == (*n as i64) as f64 {
                    format!("{}", *n as i64)
                } else {
                    format!("{n}")
                }
            }
            Value::Array(items) => {
                let inner: Vec<String> = items.iter().map(to_string).collect();
                format!("[{}]", inner.join(","))
            }
            Value::Object(fields) => {
                let inner: Vec<String> = fields
                    .iter()
                    .map(|(k, v)| format!("\"{}\":{}", k, to_string(v)))
                    .collect();
                format!("{{{}}}", inner.join(","))
            }
        }
    }
}
