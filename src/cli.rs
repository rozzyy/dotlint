use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "envdoctor", version, about = "A fast, opinionated .env file linter")]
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
    /// Validate a .env file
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

    /// Security scan for secrets and weak credentials
    Audit {
        /// Path to .env file (use - for stdin)
        path: String,
    },
}
