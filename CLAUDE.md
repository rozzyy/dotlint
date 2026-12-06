# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project

**envdoctor** — a Rust CLI tool that lints, validates, diffs, and audits .env files. Ships with a Next.js landing page in `landing/`.

## Repository Layout

- `src/` — Rust CLI source. Entry at `main.rs`, CLI definition in `cli.rs`, shared parser in `parser.rs`.
- `src/commands/` — one module per subcommand: `check`, `diff`, `sync`, `audit`.
- `src/rules/` — validation rules as trait implementors: `format`, `typo`, `security`, `url`.
- `src/output/` — formatters: `terminal` (colored) and `json` (structured).
- `src/config.rs` — .envdoctor.toml loader.
- `tests/fixtures/` — sample .env files used by integration tests.
- `landing/` — Next.js 14+ App Router, TypeScript, Tailwind. Single-page marketing site.

## Build & Run (Rust CLI)

```bash
cargo build                    # debug build
cargo build --release          # release build
cargo run -- check .env        # run check command
cargo run -- diff .env .env.prod
cargo run -- sync .env.example .env
cargo run -- audit .env
```

## Test (Rust)

```bash
cargo test                     # all tests
cargo test check               # tests matching "check"
cargo test -- --nocapture      # show println output
```

Tests use fixture files in `tests/fixtures/`. Each command has its own test file at `tests/<command>_test.rs`.

## Lint

```bash
cargo clippy -- -D warnings    # must pass with zero warnings
cargo fmt --check              # formatting check
```

## Landing Page

```bash
cd landing
npm install
npm run dev                    # dev server at localhost:3000
npm run build                  # production build
```

## Architecture Decisions

- **Parser is shared**: all commands use `parser::parse()` which returns `EnvFile`. Never re-parse in a command module.
- **Rules are traits**: each validation rule implements `trait Rule` with `fn check(&self, entry, file) -> Vec<Diagnostic>`. Commands compose rules, they don't inline validation logic.
- **Output is separated**: commands return data structures, formatters render them. A command never prints directly.
- **No unsafe code**. No network calls. The CLI only reads files.
- **Exit codes**: 0 = pass, 1 = warnings, 2 = errors, 3 = file error.

## Style

- No `unwrap()` on user-facing paths — use `miette` for error reporting.
- Prefer `&str` over `String` in function signatures where ownership isn't needed.
- Keep each rule in its own file under `rules/`. One rule = one struct + one `impl Rule`.
