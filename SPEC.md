# envdoctor — .env File Linter, Validator & Diff Tool

## Vision
A fast, opinionated CLI tool that catches .env mistakes before they break your app.
Built in Rust for speed and zero dependencies. Ships as a single binary.

## Target User
Full-stack developers, DevOps engineers, teams with multiple environments.

## Core Commands

### `envdoctor check`
Validate a .env file against rules:
- Detect duplicate keys
- Detect empty values (with `--strict`)
- Detect unquoted values with spaces
- Detect keys with invalid characters
- Detect lines that aren't key=value format
- Warn on common typos (e.g. `DATABSE_URL`)
- Validate URL format for keys ending in `_URL`
- Validate numeric values for keys ending in `_PORT`

```
$ envdoctor check .env
✓ 24 variables loaded
⚠ LINE 7: DB_HOST has empty value
✗ LINE 12: Duplicate key DATABASE_URL (first seen line 3)
✗ LINE 15: Invalid format — missing '='
⚠ LINE 18: DATABSE_URL looks like a typo for DATABASE_URL

Result: 2 errors, 2 warnings
```

### `envdoctor diff`
Compare two .env files side-by-side:
- Show added/removed/changed keys
- Highlight value differences
- Detect keys present in one but missing in the other

```
$ envdoctor diff .env .env.production
  .env                          .env.production
─────────────────────────────────────────────────
+ API_KEY                       sk-prod-xxx...
- DEBUG=true                    (missing)
~ DATABASE_URL                  localhost → rds.amazonaws.com
~ PORT                          3000 → 8080

Summary: 1 added, 1 removed, 2 changed, 21 unchanged
```

### `envdoctor sync`
Check .env against .env.example — find missing keys:

```
$ envdoctor sync .env.example .env
Missing in .env (defined in .env.example):
  ✗ REDIS_URL
  ✗ SMTP_HOST
  ✗ SMTP_PORT

Extra in .env (not in .env.example):
  ⚠ LEGACY_API_KEY
  ⚠ TEMP_DEBUG

Missing: 3 | Extra: 2
```

### `envdoctor audit`
Security scan:
- Detect potential secrets/tokens exposed (regex patterns)
- Warn on weak-looking passwords
- Flag keys that typically shouldn't be committed (AWS_SECRET_*, PRIVATE_KEY, etc.)

```
$ envdoctor audit .env
🔒 Security Audit
✗ LINE 5: AWS_SECRET_ACCESS_KEY contains what looks like an AWS secret
✗ LINE 9: PRIVATE_KEY contains a PEM-formatted key
⚠ LINE 14: DB_PASSWORD value is less than 8 characters

Risk: HIGH — 2 secrets detected, 1 weak credential
```

### Value Masking
All commands mask values longer than 8 characters in output by default: show first 4 + `...` (e.g., `sk-pr...`).
`--unmask` flag disables masking. `audit` command ALWAYS masks detected secrets regardless of flag.
JSON output follows the same masking rules.

### stdin Support
All commands accept `-` as filename to read from stdin:
```
cat .env | envdoctor check -
```

## Non-Goals (v1)
- No .env file generation/scaffolding
- No encryption/decryption
- No watch mode
- No integration with specific frameworks
- No multi-line value support (values must be on one line; quoted newlines like `\n` are treated as literal text)

## Technical Decisions

### Language: Rust
- Single static binary, no runtime needed
- Fast startup (~5ms) — suitable for pre-commit hooks
- Cross-compile to macOS (arm64, x64), Linux (x64, arm64), Windows (x64)

### Key Crates
| Crate | Purpose |
|-------|---------|
| `clap` | CLI argument parsing with derive |
| `colored` | Terminal colors and formatting |
| `regex` | Pattern matching for audit rules (RE2-safe, no catastrophic backtracking) |
| `strsim` | Levenshtein distance for typo detection |
| `serde` + `toml` | Config file (.envdoctor.toml) |
| `miette` | Pretty error diagnostics |

### Config File (.envdoctor.toml)
Optional project-level config:
```toml
[check]
strict = true
ignore_empty = ["OPTIONAL_*"]  # glob patterns, not regex

[audit]
secret_patterns = ["sk-", "ghp_", "AKIA"]
ignore_keys = ["EXAMPLE_SECRET"]

[sync]
source = ".env.example"
target = ".env"
```

### Exit Codes
| Code | Meaning |
|------|---------|
| 0 | All checks passed |
| 1 | Warnings only |
| 2 | Errors found |
| 3 | File not found, unreadable, or exceeds 10MB size limit |

## Project Structure
```
envdoctor/
├── Cargo.toml
├── src/
│   ├── main.rs              # Entry point, CLI setup
│   ├── cli.rs               # Clap argument definitions
│   ├── parser.rs            # .env file parser
│   ├── commands/
│   │   ├── mod.rs
│   │   ├── check.rs         # Validation logic
│   │   ├── diff.rs          # File comparison
│   │   ├── sync.rs          # Template sync check
│   │   └── audit.rs         # Security scanning
│   ├── rules/
│   │   ├── mod.rs
│   │   ├── format.rs        # Format validation rules
│   │   ├── typo.rs          # Common typo detection
│   │   ├── security.rs      # Secret pattern matching
│   │   └── url.rs           # URL/port validation
│   ├── output/
│   │   ├── mod.rs
│   │   ├── terminal.rs      # Colored terminal output
│   │   ├── json.rs          # JSON output (--format json)
│   │   └── mask.rs          # Value masking logic
│   └── config.rs            # .envdoctor.toml loader
├── tests/
│   ├── fixtures/            # Sample .env files for testing
│   │   ├── valid.env
│   │   ├── duplicates.env
│   │   ├── secrets.env
│   │   ├── malformed.env
│   │   └── example.env
│   ├── check_test.rs
│   ├── diff_test.rs
│   ├── sync_test.rs
│   └── audit_test.rs
└── landing/                 # Next.js landing page
    ├── package.json
    ├── next.config.js
    ├── tailwind.config.js
    ├── app/
    │   ├── layout.tsx
    │   ├── page.tsx          # Single-page landing
    │   └── globals.css
    ├── components/
    │   ├── Hero.tsx           # Hero with terminal demo
    │   ├── Features.tsx       # 4 feature cards
    │   ├── TerminalDemo.tsx   # Animated terminal output
    │   ├── Install.tsx        # Install instructions
    │   └── Footer.tsx
    └── public/
        ├── og-image.png
        └── favicon.ico
```

## Landing Page Sections
1. **Hero** — headline + animated terminal showing `envdoctor check` output
2. **Features** — 4 cards: Check, Diff, Sync, Audit with icons
3. **Terminal Demo** — interactive/animated terminal cycling through commands
4. **Install** — `cargo install envdoctor` / `brew install envdoctor` / download binary
5. **Footer** — GitHub link, crates.io badge, "Built with Rust" badge

## Landing Page Visual Direction
- Dark theme (bg: #0a0a0a) with green/cyan terminal accents
- Monospace font for terminal sections (JetBrains Mono / Fira Code)
- Gradient: emerald (#10b981) → cyan (#06b6d4) for highlights
- Minimal — no illustrations, the terminal IS the visual
- Responsive: mobile-first, terminal demo stacks vertically

## Portfolio Screenshot Plan
1. Terminal output of `envdoctor check` (colorful, clear)
2. Landing page hero section (dark, modern, gradient)
3. Terminal `diff` output side-by-side
4. Mobile view of landing page

## Review Checklist (Spec)
- [x] Commands are distinct and non-overlapping
- [x] Output format is consistent across commands
- [x] Exit codes are well-defined
- [x] Config is optional — works without it
- [x] No unnecessary features for v1
- [x] Security: tool only reads files, never writes or sends data
- [x] Performance: parser is O(n) line-by-line; full Vec in memory is fine (.env files are <1KB typical)
- [x] File size limit: reject files >10MB to prevent accidental misuse on large files
- [x] Value masking: secrets never appear in full in output unless --unmask
- [x] No external network calls — fully offline tool
