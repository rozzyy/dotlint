use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "dotlint", version, about = "Security-first .env linter with inline policy annotations")]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,

    /// Output format
    #[arg(long, default_value = "terminal", global = true)]
    pub format: OutputFormat,

    /// Disable colored output
    #[arg(long, global = true)]
    pub no_color: bool,
}

#[derive(Clone, clap::ValueEnum)]
pub enum OutputFormat {
    Terminal,
    Json,
}

#[derive(Subcommand)]
pub enum Command {
    /// Validate a .env file (with inline policy support)
    Check {
        /// Path to .env file (use - for stdin)
        path: String,

        /// Treat empty values as warnings
        #[arg(long)]
        strict: bool,
    },

    /// Compare two .env files
    Diff {
        /// First .env file
        left: String,
        /// Second .env file
        right: String,
    },

    /// Check .env against a template
    Sync {
        /// Template file (.env.example)
        source: String,
        /// Target file (.env)
        target: String,
    },

    /// Security scan for secrets, weak credentials & high-entropy values
    Audit {
        /// Path to .env file (use - for stdin)
        path: String,
    },

    /// Generate .env.example by stripping values (safe for commits)
    Strip {
        /// Path to .env file
        path: String,

        /// Output file (default: stdout)
        #[arg(short, long)]
        output: Option<String>,
    },

    /// Export .env to other formats (with secret masking)
    Export {
        /// Path to .env file
        path: String,

        /// Target format
        #[arg(value_enum)]
        target: ExportFormat,
    },
}

#[derive(Clone, clap::ValueEnum)]
pub enum ExportFormat {
    /// Docker Compose environment block
    DockerCompose,
    /// Kubernetes ConfigMap YAML
    K8s,
    /// Shell export statements
    Shell,
}
