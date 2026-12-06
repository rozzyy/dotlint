# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project

**dotlint** — a security-first Rust CLI tool that lints, audits, diffs, and exports .env files with inline policy annotations. Ships with a Next.js landing page in `landing/`.

## Repository Layout

- `src/` — Rust CLI source. Entry at `main.rs`, CLI definition in `cli.rs`, shared parser in `parser.rs`.
- `src/commands/` — one module per subcommand: `check`, `diff`, `sync`, `audit`, `strip`, `export`.
- `src/rules.rs` — all validation rules: one `Rule` trait with `check_entry`/`check_file` default methods, all impls in one file. Includes PolicyChecker, EntropyDetector, GitignoreCheck.
- `src/output.rs` — terminal + JSON formatters + value masking, all in one file.
- `tests/fixtures/` — sample .env files used by integration tests (including `policy.env` for inline annotations).
- `landing/` — Next.js 14+ App Router, TypeScript, Tailwind. Single-page marketing site.

## Build & Run (Rust CLI)

```bash
cargo build                    # debug build
cargo build --release          # release build
cargo run -- check .env        # run check command (with inline policy support)
cargo run -- audit .env        # security scan (secrets + entropy + gitignore)
cargo run -- strip .env        # generate .env.example (stdout)
cargo run -- strip .env -o .env.example  # write to file
cargo run -- export .env k8s   # export as Kubernetes ConfigMap
cargo run -- export .env docker-compose  # export as Docker Compose
cargo run -- export .env shell # export as shell exports
cargo run -- diff .env .env.prod
cargo run -- sync .env.example .env
```

## Inline Policy Annotations

Add `# dotlint:<policies>` comment above a key to enforce validation:
```
# dotlint:required,url
DATABASE_URL=postgres://localhost/db

# dotlint:required,min=8
SESSION_SECRET=mysecret

# dotlint:boolean
DEBUG=true
```
Supported: `required`, `url`, `port`, `number`, `boolean`, `secret`, `min=N`, `pattern=REGEX`.

## Test (Rust)

```bash
cargo test                     # all tests (13 currently)
cargo test policy              # tests matching "policy"
cargo test -- --nocapture      # show println output
```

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

- **Parser tracks policy annotations**: comment lines with `# dotlint:` prefix are parsed into `Policy` enums attached to the next entry.
- **One Rule trait, two methods**: `check_entry` (per-entry) and `check_file` (whole-file). Each rule overrides one. All rules in `rules.rs`.
- **Security features**: SecretDetector (8 regex patterns), EntropyDetector (Shannon entropy >4.5), WeakPassword, GitignoreCheck.
- **Export auto-masks secrets**: runs audit rules first, masks values flagged as secrets or high-entropy.
- **No unsafe code**. No network calls. The CLI only reads files. Rejects files >10MB.
- **Exit codes**: 0 = pass, 1 = warnings, 2 = errors, 3 = file error.

## Style

- Compile regex patterns once with `OnceLock`, not per-entry.
- No `unwrap()` on user-facing paths — use `miette` for error reporting.
- Prefer `&str` over `String` in function signatures where ownership isn't needed.
