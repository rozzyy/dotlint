use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EnvEntry {
    pub line_number: usize,
    pub key: String,
    pub value: String,
    pub raw_line: String,
    pub policies: Vec<Policy>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Policy {
    Required,
    Url,
    Port,
    Number,
    Boolean,
    MinLen(usize),
    Pattern(String),
}

#[derive(Debug)]
pub struct EnvFile {
    #[allow(dead_code)]
    pub path: String,
    pub entries: Vec<EnvEntry>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Severity {
    Warning,
    Error,
}

impl fmt::Display for Severity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Severity::Warning => write!(f, "warning"),
            Severity::Error => write!(f, "error"),
        }
    }
}

#[derive(Debug, Clone)]
pub struct Diagnostic {
    pub line: usize,
    pub severity: Severity,
    pub message: String,
    pub rule: &'static str,
}
