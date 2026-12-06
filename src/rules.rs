use crate::types::{Diagnostic, EnvEntry, EnvFile, Severity};
use regex::Regex;
use std::collections::HashMap;
use std::sync::OnceLock;
use strsim::levenshtein;

pub trait Rule {
    fn check_entry(&self, _entry: &EnvEntry, _file: &EnvFile) -> Vec<Diagnostic> {
        vec![]
    }
    fn check_file(&self, _file: &EnvFile) -> Vec<Diagnostic> {
        vec![]
    }
}

pub fn all_rules(strict: bool) -> Vec<Box<dyn Rule>> {
    vec![
        Box::new(InvalidFormat),
        Box::new(InvalidChars),
        Box::new(EmptyValue { strict }),
        Box::new(UrlFormat),
        Box::new(PortFormat),
        Box::new(DuplicateKey),
        Box::new(TypoDetector),
    ]
}

pub fn audit_rules() -> Vec<Box<dyn Rule>> {
    vec![Box::new(SecretDetector), Box::new(WeakPassword)]
}

pub fn run_rules(file: &EnvFile, rules: &[Box<dyn Rule>]) -> Vec<Diagnostic> {
    let mut diags = Vec::new();
    for rule in rules {
        diags.extend(rule.check_file(file));
        for entry in &file.entries {
            diags.extend(rule.check_entry(entry, file));
        }
    }
    diags.sort_by_key(|d| d.line);
    diags
}

struct InvalidFormat;
impl Rule for InvalidFormat {
    fn check_entry(&self, entry: &EnvEntry, _file: &EnvFile) -> Vec<Diagnostic> {
        if !entry.raw_line.trim().starts_with('#') && !entry.raw_line.contains('=') {
            return vec![Diagnostic {
                line: entry.line_number,
                severity: Severity::Error,
                message: "Invalid format — missing '='".into(),
                rule: "invalid-format",
            }];
        }
        vec![]
    }
}

struct InvalidChars;
impl Rule for InvalidChars {
    fn check_entry(&self, entry: &EnvEntry, _file: &EnvFile) -> Vec<Diagnostic> {
        if entry.raw_line.contains('=') {
            let key = &entry.key;
            if !key.is_empty() && !key.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
                return vec![Diagnostic {
                    line: entry.line_number,
                    severity: Severity::Error,
                    message: format!("Key `{key}` contains invalid characters (only A-Z, 0-9, _ allowed)"),
                    rule: "invalid-chars",
                }];
            }
        }
        vec![]
    }
}

struct EmptyValue {
    strict: bool,
}
impl Rule for EmptyValue {
    fn check_entry(&self, entry: &EnvEntry, _file: &EnvFile) -> Vec<Diagnostic> {
        if self.strict && entry.raw_line.contains('=') && entry.value.is_empty() {
            return vec![Diagnostic {
                line: entry.line_number,
                severity: Severity::Warning,
                message: format!("{} has empty value", entry.key),
                rule: "empty-value",
            }];
        }
        vec![]
    }
}

struct UrlFormat;
impl Rule for UrlFormat {
    fn check_entry(&self, entry: &EnvEntry, _file: &EnvFile) -> Vec<Diagnostic> {
        if entry.key.ends_with("_URL") && !entry.value.is_empty() {
            let v = &entry.value;
            if !v.starts_with("http://")
                && !v.starts_with("https://")
                && !v.starts_with("postgres://")
                && !v.starts_with("postgresql://")
                && !v.starts_with("mysql://")
                && !v.starts_with("redis://")
                && !v.starts_with("mongodb://")
                && !v.starts_with("amqp://")
                && !v.starts_with("sqlite://")
            {
                return vec![Diagnostic {
                    line: entry.line_number,
                    severity: Severity::Warning,
                    message: format!("{} doesn't look like a valid URL", entry.key),
                    rule: "url-format",
                }];
            }
        }
        vec![]
    }
}

struct PortFormat;
impl Rule for PortFormat {
    fn check_entry(&self, entry: &EnvEntry, _file: &EnvFile) -> Vec<Diagnostic> {
        if entry.key.ends_with("_PORT") && !entry.value.is_empty() {
            match entry.value.parse::<u16>() {
                Ok(0) | Err(_) => {
                    return vec![Diagnostic {
                        line: entry.line_number,
                        severity: Severity::Warning,
                        message: format!("{} should be a valid port number (1-65535)", entry.key),
                        rule: "port-format",
                    }];
                }
                _ => {}
            }
        }
        vec![]
    }
}

struct DuplicateKey;
impl Rule for DuplicateKey {
    fn check_file(&self, file: &EnvFile) -> Vec<Diagnostic> {
        let mut seen: HashMap<&str, usize> = HashMap::new();
        let mut diags = Vec::new();
        for entry in &file.entries {
            if !entry.raw_line.contains('=') {
                continue;
            }
            if let Some(&first_line) = seen.get(entry.key.as_str()) {
                diags.push(Diagnostic {
                    line: entry.line_number,
                    severity: Severity::Error,
                    message: format!(
                        "Duplicate key {} (first seen line {})",
                        entry.key, first_line
                    ),
                    rule: "duplicate-key",
                });
            } else {
                seen.insert(&entry.key, entry.line_number);
            }
        }
        diags
    }
}

const COMMON_KEYS: &[&str] = &[
    "DATABASE_URL", "DB_HOST", "DB_PORT", "DB_NAME", "DB_USER", "DB_PASSWORD",
    "API_KEY", "API_SECRET", "SECRET_KEY", "JWT_SECRET",
    "AWS_ACCESS_KEY_ID", "AWS_SECRET_ACCESS_KEY",
    "REDIS_URL", "REDIS_HOST", "REDIS_PORT",
    "SMTP_HOST", "SMTP_PORT", "SMTP_USER", "SMTP_PASSWORD",
    "PORT", "HOST", "NODE_ENV", "APP_ENV", "DEBUG", "LOG_LEVEL",
    "SENTRY_DSN", "STRIPE_KEY", "STRIPE_SECRET",
    "GOOGLE_CLIENT_ID", "GOOGLE_CLIENT_SECRET", "GITHUB_TOKEN",
    "PRIVATE_KEY", "PUBLIC_KEY", "SESSION_SECRET", "COOKIE_SECRET", "ENCRYPTION_KEY",
    "BASE_URL", "FRONTEND_URL", "BACKEND_URL", "CORS_ORIGIN", "ALLOWED_HOSTS",
    "S3_BUCKET", "S3_REGION", "CLOUDFRONT_URL",
    "SENDGRID_API_KEY", "TWILIO_SID", "TWILIO_TOKEN", "OPENAI_API_KEY",
];

struct TypoDetector;
impl Rule for TypoDetector {
    fn check_file(&self, file: &EnvFile) -> Vec<Diagnostic> {
        let existing: Vec<&str> = file
            .entries
            .iter()
            .filter(|e| e.raw_line.contains('='))
            .map(|e| e.key.as_str())
            .collect();
        let mut diags = Vec::new();
        for entry in &file.entries {
            if !entry.raw_line.contains('=') {
                continue;
            }
            if COMMON_KEYS.contains(&entry.key.as_str()) {
                continue;
            }
            for &common in COMMON_KEYS {
                let dist = levenshtein(&entry.key, common);
                if dist == 1 || dist == 2 {
                    if existing.contains(&common) {
                        continue;
                    }
                    diags.push(Diagnostic {
                        line: entry.line_number,
                        severity: Severity::Warning,
                        message: format!("{} looks like a typo for {common}", entry.key),
                        rule: "typo",
                    });
                    break;
                }
            }
        }
        diags
    }
}

fn secret_patterns() -> &'static [(Regex, &'static str)] {
    static PATTERNS: OnceLock<Vec<(Regex, &'static str)>> = OnceLock::new();
    PATTERNS.get_or_init(|| {
        vec![
            (Regex::new(r"^AKIA[0-9A-Z]{16}$").unwrap(), "an AWS access key"),
            (Regex::new(r"^ghp_[a-zA-Z0-9]{36}$").unwrap(), "a GitHub personal access token"),
            (Regex::new(r"^gho_[a-zA-Z0-9]{36}$").unwrap(), "a GitHub OAuth token"),
            (Regex::new(r"^sk-[a-zA-Z0-9]{20,}$").unwrap(), "an API secret key"),
            (Regex::new(r"^sk_live_[a-zA-Z0-9]+$").unwrap(), "a Stripe live key"),
            (Regex::new(r"(?i)^-----BEGIN.*PRIVATE KEY").unwrap(), "a PEM-formatted private key"),
            (Regex::new(r"^eyJ[a-zA-Z0-9_-]{10,}\.[a-zA-Z0-9_-]{10,}").unwrap(), "a JWT token"),
            (Regex::new(r"^xox[bprs]-[a-zA-Z0-9-]+$").unwrap(), "a Slack token"),
        ]
    })
}

struct SecretDetector;
impl Rule for SecretDetector {
    fn check_entry(&self, entry: &EnvEntry, _file: &EnvFile) -> Vec<Diagnostic> {
        if entry.value.is_empty() || !entry.raw_line.contains('=') {
            return vec![];
        }
        for (pattern, desc) in secret_patterns() {
            if pattern.is_match(&entry.value) {
                return vec![Diagnostic {
                    line: entry.line_number,
                    severity: Severity::Error,
                    message: format!("{} contains what looks like {desc}", entry.key),
                    rule: "secret",
                }];
            }
        }
        vec![]
    }
}

struct WeakPassword;
impl Rule for WeakPassword {
    fn check_entry(&self, entry: &EnvEntry, _file: &EnvFile) -> Vec<Diagnostic> {
        let key_lower = entry.key.to_lowercase();
        if !key_lower.contains("password") && !key_lower.contains("passwd") && !key_lower.contains("secret") {
            return vec![];
        }
        if entry.value.is_empty() || !entry.raw_line.contains('=') {
            return vec![];
        }
        if entry.value.len() < 8 {
            return vec![Diagnostic {
                line: entry.line_number,
                severity: Severity::Warning,
                message: format!("{} value is less than 8 characters", entry.key),
                rule: "weak-password",
            }];
        }
        vec![]
    }
}
