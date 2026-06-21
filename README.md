# repoman

A fast, offline-first repository maturity analyzer. Point it at any codebase and get a scored report across README quality, license, tests, CI/CD, security hygiene, documentation, and project structure — with optional AI-enhanced analysis via Claude or OpenAI.

## Install

```bash
cargo install --path .
```

Or build manually:

```bash
cargo build --release
./target/release/repoman <path>
```

## Usage

```bash
# Analyze current directory
repoman .

# Analyze a specific repo
repoman /path/to/repo

# Verbose mode (shows details per check)
repoman . --verbose

# JSON output (for piping / tooling)
repoman . --format json

# Markdown report
repoman . --format markdown

# AI-enhanced analysis via Claude
repoman . --ai claude --api-key $ANTHROPIC_API_KEY

# AI-enhanced analysis via OpenAI
repoman . --ai openai --api-key $OPENAI_API_KEY

# Set API key via environment variable
REPOMAN_API_KEY=sk-... repoman . --ai claude
```

## Checks

| Category | What it looks for |
|---|---|
| README | Exists, has content, installation + usage sections |
| License | Exists, recognized SPDX type |
| Testing | Test files, runner config, coverage tooling |
| Build System | Package manifest, Makefile/Justfile, dev env setup |
| CI/CD | GitHub Actions, GitLab CI, Jenkins, etc.; runs tests; Docker |
| Security | `.gitignore`, `SECURITY.md`, Dependabot/Renovate |
| Documentation | CHANGELOG, CONTRIBUTING, Code of Conduct, docs/ |
| Structure | Source directory layout, language conventions |

### Maturity levels

| Score | Level |
|---|---|
| 80–100% | Production-Ready |
| 60–79% | Established |
| 40–59% | Maturing |
| 20–39% | Developing |
| 0–19% | Nascent |

### Language support

Rust, Python, Go, JavaScript, TypeScript, Java, Kotlin, Scala, C#, C/C++, Ruby, PHP, Swift, Dart, Elixir, Haskell, Lua, Shell, and more.

## AI analysis

Pass `--ai claude` or `--ai openai` with an API key to get a qualitative expert review layered on top of the automated checks. The AI receives the full check results and a README preview, and returns a prioritized list of improvement recommendations.

```
repoman . --ai claude --api-key sk-ant-...
```

To override the model:

```
repoman . --ai claude --api-key sk-ant-... --model claude-opus-4-8
repoman . --ai openai --api-key sk-...    --model gpt-4o-mini
```

## License

MIT
