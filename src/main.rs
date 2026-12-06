mod cli;
mod commands;
mod output;
mod parser;
mod rules;
mod types;

use clap::Parser;
use cli::{Cli, Command, OutputFormat};

fn main() {
    let args = Cli::parse();

    if args.no_color {
        colored::control::set_override(false);
    }

    let json = matches!(args.format, OutputFormat::Json);

    let exit_code = match args.command {
        Command::Check { path, strict } => commands::check::run(&path, strict, json),
        Command::Diff { left, right } => commands::diff::run(&left, &right),
        Command::Sync { source, target } => commands::sync::run(&source, &target),
        Command::Audit { path } => commands::audit::run(&path, json),
        Command::Strip { path, output } => commands::strip::run(&path, output.as_deref()),
        Command::Export { path, target } => commands::export::run(&path, &target),
    };

    std::process::exit(exit_code);
}
