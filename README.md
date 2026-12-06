# dotlint

**Security-first .env linter built in Rust.**

Lint, audit secrets, enforce inline policies, and export `.env` files safely. Zero config. Single binary.

## Install

```bash
# From source
cargo install dotlint

# Or download binary from GitHub Releases
curl -fsSL https://github.com/rozzyy/dotlint/releases/latest/download/dotlint-$(uname -s)-$(uname -m) -o dotlint
chmod +x dotlint
```

## Commands

### `check` — Lint with inline policy support

```bash
dotlint check .env --strict
```

Add policy annotations directly in your `.env`:

```env
# dotlint:required,url
DATABASE_URL=postgres://localhost/db

# dotlint:required,min=8
SESSION_SECRET=mysecret

# dotlint:boolean
DEBUG=true

# dotlint:port
APP_PORT=3000
```

**7 policy types:** `required`, `url`, `port`, `number`, `boolean`, `min=N`, `pattern=REGEX`

### `audit` — Security scanning

```bash
dotlint audit .env
```

- 8 regex patterns (AWS, GitHub, Stripe, PEM, JWT, Slack tokens)
- Shannon entropy analysis for unknown secret formats
- `.gitignore` safety check
- Weak password detection

### `strip` — Generate safe `.env.example`

```bash
dotlint strip .env                    # stdout
dotlint strip .env -o .env.example    # write to file
```

Strips values, preserves keys, comments, and file structure. Safe to commit.

### `export` — Convert to other formats

```bash
dotlint export .env docker-compose    # Docker Compose environment block
dotlint export .env k8s               # Kubernetes ConfigMap YAML
dotlint export .env shell             # Shell export statements
```

Secrets detected by audit are **automatically masked** in export output.

### `diff` — Compare two `.env` files

```bash
dotlint diff .env .env.production
```

### `sync` — Template validation

```bash
dotlint sync .env.example .env
```

## Exit Codes

| Code | Meaning |
|------|---------|
| 0 | All checks passed |
| 1 | Warnings only |
| 2 | Errors found |
| 3 | File error |

## CI Integration

```yaml
# GitHub Actions
- run: dotlint check .env --strict --format json
- run: dotlint audit .env --format json
```

JSON output with `--format json` for machine parsing.

## License

MIT
