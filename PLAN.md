# Development Plan — envdoctor

## Phase 1: Rust CLI Foundation (Core)

### Step 1.1 — Project Setup
- `cargo init --name envdoctor`
- Add dependencies to Cargo.toml (clap, colored, regex, strsim, serde, toml, miette)
- Create module structure (cli.rs, parser.rs, commands/, rules/, output/)
- Write CLAUDE.md for future dev sessions

### Step 1.2 — Parser
- Implement .env line parser: handle key=value, key="value", key='value', comments (#), blank lines
- Return structured `EnvFile { path, entries: Vec<EnvEntry> }` where `EnvEntry` has line_number, key, value, raw_line
- Handle edge cases: multi-line values (quoted), inline comments, export prefix
- Parser must be reusable across all commands

### Step 1.3 — `check` Command
- Two rule levels:
  - `trait EntryRule { fn check(&self, entry: &EnvEntry, ctx: &EnvFile) -> Vec<Diagnostic>; }` — per-entry rules (EmptyValue, InvalidFormat, InvalidChars, UrlFormat, PortFormat)
  - `trait FileRule { fn check(&self, file: &EnvFile) -> Vec<Diagnostic>; }` — whole-file rules (DuplicateKey, Typo needs full key list)
- Rules: DuplicateKey (FileRule), EmptyValue, InvalidFormat, InvalidChars, UrlFormat, PortFormat (EntryRule)
- Aggregate diagnostics, sort by line number, format output
- Exit code based on severity

### Step 1.4 — `diff` Command
- Parse two .env files
- Categorize keys: added, removed, changed, unchanged
- Key-based comparison via HashMaps (not text diffing — `similar` crate removed)
- Summary line at bottom

### Step 1.5 — `sync` Command
- Parse source (.env.example) and target (.env)
- Report missing keys in target
- Report extra keys in target
- Clean tabular output

### Step 1.6 — `audit` Command
- Security patterns: AWS keys (AKIA...), GitHub tokens (ghp_), private keys (BEGIN.*PRIVATE), JWTs (eyJ), generic long base64 strings
- Compile regex patterns once with OnceLock (not per-entry)
- Password strength heuristic (length < 8, common words)
- Risk score: HIGH (secrets found), MEDIUM (weak creds), LOW (clean)
- Colored output with security emojis

### Step 1.7 — CLI Wiring
- Clap derive for all subcommands + global flags: --format (terminal|json), --config, --no-color
- Global: --quiet (exit code only), --verbose (show all including passed checks)
- Wire commands to parser + rules + output

### Step 1.8 — Typo Detection
- Build dictionary of common .env key names (DATABASE_URL, API_KEY, SECRET_KEY, etc.)
- Levenshtein distance via `strsim` crate for typo suggestions
- Implement as FileRule (needs full key list to avoid false positives against existing keys)
- Integrate into `check` command as warnings

### Step 1.9 — Value Masking & File Size Guard
- Mask values >8 chars in all output (show first 4 + `...`)
- `--unmask` global flag to disable (except audit secrets — always masked)
- Reject files >10MB with exit code 3
- Support `-` as filename for stdin input

## Phase 2: Config & Polish

### Step 2.1 — Config File (.envdoctor.toml)
- Serde deserialize for config struct
- Look for config in: CLI flag > .envdoctor.toml in cwd > home dir
- Merge config with CLI flags (CLI wins)

### Step 2.2 — JSON Output
- --format json for CI/CD integration
- Structured JSON with diagnostics array, summary, exit code
- Must be parseable by jq

### Step 2.3 — Terminal Output Polish
- Consistent formatting across all commands
- Box-drawing characters for tables
- Proper alignment for wide/narrow terminals
- No-color mode for piping

## Phase 3: Landing Page

### Step 3.1 — Next.js Setup
- `npx create-next-app@latest landing` with App Router, TypeScript, Tailwind
- Add fonts: JetBrains Mono (mono), Inter (sans)
- Configure dark theme as default

### Step 3.2 — Hero Section
- Big headline: "Stop pushing broken .env files"
- Subtext: "A fast, opinionated .env linter built in Rust. Catch mistakes before they break production."
- CTA buttons: "Install" (anchor to install section), "GitHub" (external)
- Animated terminal below hero showing `envdoctor check` output typing in

### Step 3.3 — Features Section
- 4 cards in grid: Check, Diff, Sync, Audit
- Each card: icon, title, 1-line description, mini terminal preview
- Hover effect: subtle glow matching gradient

### Step 3.4 — Terminal Demo Component
- Animated terminal that cycles through commands
- Typewriter effect for input, instant render for output
- Tabs or auto-rotate: Check → Diff → Sync → Audit
- Realistic terminal chrome (dots, title bar)

### Step 3.5 — Install Section
- Tab switcher: cargo | brew | binary
- Copy-to-clipboard button
- Badge row: crates.io version, downloads, license

### Step 3.6 — Responsive & Meta
- Mobile: stack everything, terminal demo full-width
- OG image: dark card with terminal screenshot
- Favicon: green doctor cross icon

## Phase 4: Portfolio Integration
- Take screenshots for Upwork portfolio
- Record terminal demo as GIF/asciinema
- Write portfolio description: problem → solution → result
- Upload to Upwork via MCP

---

## Review Checkpoints

### After Phase 1 (Code Review)
- [ ] All commands produce correct output for fixture files
- [ ] Parser handles all .env edge cases
- [ ] No panics on malformed input — graceful error handling
- [ ] Exit codes are correct
- [ ] `cargo clippy` passes with no warnings
- [ ] No unsafe code

### After Phase 2 (Performance Review)
- [ ] Startup time < 10ms (measure with hyperfine)
- [ ] 1000-line .env file processes in < 50ms
- [ ] Memory: Vec in memory is fine for .env (<1KB typical); verify no unbounded allocation on large input
- [ ] File size guard: >10MB rejected before parsing
- [ ] Regex patterns compiled once (OnceLock), not per-entry
- [ ] Binary size < 3MB after strip (removed `similar` and `tabled` crates)

### After Phase 3 (Security Review)
- [ ] CLI: only reads files, never writes (except stdout/stderr)
- [ ] CLI: no network calls, fully offline
- [ ] CLI: no arbitrary code execution from .env content
- [ ] CLI: values masked in output — secrets never printed in full
- [ ] CLI: config `secret_patterns` uses Rust regex crate (RE2-safe, no catastrophic backtracking)
- [ ] Landing: no tracking scripts, no external requests except fonts
- [ ] Landing: no form submission, no data collection

### After Phase 4 (Spec Review)
- [ ] All SPEC.md commands implemented as described
- [ ] Output matches SPEC.md examples
- [ ] Config file works as documented
- [ ] Landing page matches visual direction in SPEC.md

## Estimated Time
| Phase | Effort |
|-------|--------|
| Phase 1: CLI Core | 4-6 hours |
| Phase 2: Config & Polish | 1-2 hours |
| Phase 3: Landing Page | 3-4 hours |
| Phase 4: Portfolio | 1 hour |
| **Total** | **~10-13 hours** |
