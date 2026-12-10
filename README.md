<div align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/media/badbatch-lockup-dark.svg" />
    <source media="(prefers-color-scheme: light)" srcset="docs/media/badbatch-lockup-light.svg" />
    <img src="docs/media/badbatch-lockup-dark.svg" alt="badbatch v0.2.0" width="540" />
  </picture>
  <p>
    <a href="https://github.com/david-engelmann/badbatch/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/david-engelmann/badbatch/ci.yml?branch=main&amp;label=CI&amp;style=flat-square" alt="CI" /></a>
    <a href="https://github.com/david-engelmann/badbatch/actions/workflows/portability.yml"><img src="https://img.shields.io/github/actions/workflow/status/david-engelmann/badbatch/portability.yml?branch=main&amp;label=Portability&amp;style=flat-square" alt="Portability" /></a>
    <a href="https://github.com/david-engelmann/badbatch/releases/tag/v0.2.0"><img src="https://img.shields.io/badge/release-v0.2.0-38bdf8?style=flat-square" alt="Release v0.2.0" /></a>
    <a href="https://crates.io/crates/badbatch"><img src="https://img.shields.io/crates/v/badbatch?style=flat-square&amp;color=14b8a6" alt="crates.io" /></a>
    <a href="https://david-engelmann.github.io/badbatch/playground/"><img src="https://img.shields.io/badge/WASM-Recall%20Studio-f59e0b?style=flat-square" alt="WASM Recall Studio" /></a>
    <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-64748b?style=flat-square" alt="MIT License" /></a>
  </p>
</div>

Walks a batch of stamped artifacts and lists everything downstream of the bad one, so a poisoned prompt or a broken model version can be recalled like a product recall.

<div align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/assets/hero-dark.svg" />
    <source media="(prefers-color-scheme: light)" srcset="docs/assets/hero-light.svg" />
    <img src="docs/assets/hero-dark.svg" alt="badbatch derivation DAG and CLI recall output" width="100%" />
  </picture>
</div>

Try the zero-server [Recall Graph Studio](https://david-engelmann.github.io/badbatch/playground/) running directly in WebAssembly, or read the [Operator Handbook](https://david-engelmann.github.io/badbatch/).

## Live terminal walkthrough

<div align="center">
  <img src="docs/media/demo.gif" alt="badbatch v0.2.0 validate, stamp, recall, plan, and graph terminal session" width="960" />
</div>

Every artifact line prints its reversibility class, its verification status against the current workspace digests (`current`, `drifted`, or `missing`), and the shortest derivation chain from the earliest poisoned start file. `badbatch` reads only recorded inputs, writes nothing to disk, and makes zero live model calls.

## Why `badbatch` exists

Agentic coding workflows generate deep derivation trees. One modified script can build an HTML report, feed a markdown executive summary, and ship an exported PDF bundle in seconds. When a prompt injection or buggy model version contaminates a file, teams need three deterministic answers before touching production storage.

1. Which artifacts were stamped from the bad run or bad files, and what SHA-256 digests did they have.
2. Which downstream files still match those stamped digests, which have drifted locally, and which are already absent.
3. Which remediation step belongs first (`reversible` rebuild or removal, `reversible-with-compensation` workflow undo, or `irreversible` quarantine).

<div align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/media/runrecord-stack-dark.svg" />
    <source media="(prefers-color-scheme: light)" srcset="docs/media/runrecord-stack-light.svg" />
    <img src="docs/media/runrecord-stack-dark.svg" alt="Boundary between run recording, badbatch analysis, and human remediation" width="100%" />
  </picture>
</div>

## Install `v0.2.0`

Prebuilt archives carry `SHA256SUMS.txt` verification on every release tag.

### Shell installer (Linux and macOS)

```sh
curl -fsSL https://raw.githubusercontent.com/david-engelmann/badbatch/v0.2.0/install.sh | sh
```

### PowerShell installer (Windows)

```powershell
irm https://raw.githubusercontent.com/david-engelmann/badbatch/v0.2.0/install.ps1 | iex
```

### Homebrew, Cargo, and `cargo-binstall`

```sh
# Homebrew formula in this repository
brew install david-engelmann/badbatch/badbatch

# Prebuilt binary via cargo-binstall
cargo binstall badbatch

# Build from crates.io (Rust 1.91+)
cargo install badbatch --locked
```

### GitHub Actions composite step

```yaml
- uses: david-engelmann/badbatch@v0.2.0
  with:
    stamp: artifacts/stamp.txt
    state: artifacts/current-state.txt
    starts: src/report.py
    format: plan
    json: "true"
```

## Quickstart in sixty seconds

Start from the committed synthetic run record under [`examples/`](examples/README.md). First stamp the run, then walk downstream from `src/report.py`, then inspect the candidate compensation plan.

```console
$ badbatch stamp examples/run-record.txt > stamp.txt
$ badbatch recall stamp.txt examples/current-state.txt src/report.py
recall src/report.py
artifact build/report.html reversible current chain src/report.py -> build/report.html
artifact docs/summary.md reversible-with-compensation missing chain src/report.py -> build/report.html -> docs/summary.md
artifact exports/report.pdf irreversible current chain src/report.py -> build/report.html -> docs/summary.md -> exports/report.pdf
```

Print a human-reviewable remediation plan with optional `--json` for CI pipelines, or export a Mermaid flowchart with `badbatch graph`.

```console
$ badbatch plan stamp.txt examples/current-state.txt src/report.py
plan src/report.py
artifact build/report.html reversible current chain src/report.py -> build/report.html
compensation rebuild-from-parents
compensation remove-artifact
artifact docs/summary.md reversible-with-compensation missing chain src/report.py -> build/report.html -> docs/summary.md
compensation none required, the artifact is already absent
artifact exports/report.pdf irreversible current chain src/report.py -> build/report.html -> docs/summary.md -> exports/report.pdf
compensation quarantine-artifact
```

<div align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/media/how-it-works-dark.svg" />
    <source media="(prefers-color-scheme: light)" srcset="docs/media/how-it-works-light.svg" />
    <img src="docs/media/how-it-works-dark.svg" alt="Four deterministic stages in badbatch" width="100%" />
  </picture>
</div>

## Interactive Recall Graph Studio (WASM)

Open the browser [Recall Graph Studio](https://david-engelmann.github.io/badbatch/playground/) to click start files directly on the derivation graph, toggle drifted digests, compare multi-start ownership rules, and test the live `0.60` confidence threshold bar across six built-in scenarios. Everything runs offline inside client WebAssembly compiled from the exact `badbatch` Rust crate.

## Bounded offline judgment seam

`badbatch` keeps deterministic provenance apart from probabilistic judgment. The core walk handles every explicitly classed artifact without touching external fixtures. Only when an artifact is marked `unclassed`, or when compensation candidates need non-canonical ordering, does `badbatch` consult recorded JSON files via `--fixtures <directory>`.

<div align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/media/judgment-seam-dark.svg" />
    <source media="(prefers-color-scheme: light)" srcset="docs/media/judgment-seam-light.svg" />
    <img src="docs/media/judgment-seam-dark.svg" alt="Fail-closed offline fixture contract" width="100%" />
  </picture>
</div>

Every recorded fixture is validated strictly for canonical keys and finite probabilities. Answers below confidence `0.60`, abstentions, missing entries, or unclassed nodes without a trusted fixture fail closed before emitting any partial recall list.

## CLI subcommands and library API

Every subcommand prints strictly to stdout on success, emits single-line errors to stderr with exit status `2` (or `1` when reader recursion or integer limits trip), and never modifies input files.

| Subcommand | Purpose | Key flags |
| --- | --- | --- |
| `stamp <run-record>` | Normalize run record and compute SHA-256 digests | `--json` |
| `recall <stamp> <state> <start>...` | List impacted artifacts sorted by reversibility class | `--fixtures <dir>`, `--json` |
| `plan <stamp> <state> <start>...` | Attach ranked compensations for operator review | `--fixtures <dir>`, `--json` |
| `validate <kind> <path>` | Check syntax for `record`, `stamp`, `state`, or `fixtures` | `--json` |
| `graph <stamp> <state> <start>...` | Export `mermaid`, `dot`, or `json` blast-radius DAGs | `--format <fmt>`, `--fixtures <dir>` |
| `completions <shell>` | Generate shell completions without external crates | `bash`, `zsh`, `fish`, `powershell` |
| `mcp` | Serve 5 strictly read-only MCP tools over stdio JSON-RPC 2.0 | Standard input/output |
| `mcp-config <client>` | Print client config for Claude, Codex, Cursor, and Gemini | `claude-code`, `codex`, `cursor`, `gemini` |

Add `badbatch` as a Rust library (`cargo add badbatch`) when embedding provenance verification in orchestration services. See [`examples/quickstart.rs`](examples/quickstart.rs) and [`CONTRACT.md`](CONTRACT.md) for the library API and exit-code contract.

## AI agent integrations and MCP server

`badbatch` ships a local read-only [Model Context Protocol](https://modelcontextprotocol.io/) server (`badbatch mcp`) over newline-delimited JSON-RPC 2.0 plus manifest bundles for Claude Code (`.claude-plugin/`), OpenAI Codex (`.codex-plugin/`), Cursor (`.cursor-plugin/`), Gemini CLI (`gemini-extension.json`), and Glama (`glama.json`).

All five MCP tools (`badbatch_stamp`, `badbatch_recall`, `badbatch_plan`, `badbatch_validate`, and `badbatch_graph`) carry `readOnlyHint` set to `true`, `destructiveHint` set to `false`, `idempotentHint` set to `true`, and `openWorldHint` set to `false`. Generate copy-ready configuration in one command.

```sh
badbatch mcp-config claude-code
badbatch mcp-config codex
badbatch mcp-config cursor
badbatch mcp-config gemini
```

## Benchmarks

Measured with `cargo run --release --example bench` on Apple Silicon (macOS `arm64`, single-threaded release build over the synthetic `run-0013` session).

| Operation | Latency (`ns/op`) | Throughput (`ops/s`) |
| --- | --- | --- |
| `parse_run_record` (example session) | `52,647 ns/op` | `18,994 ops/s` |
| `build_stamp` (SHA-256 + sort) | `13,886 ns/op` | `72,014 ops/s` |
| `parse_stamp` (9 entries) | `51,984 ns/op` | `19,237 ops/s` |
| `recall_walk_multi` (single start) | `15,058 ns/op` | `66,409 ops/s` |
| `recall_walk_multi` (2 starts union) | `16,120 ns/op` | `62,035 ops/s` |
| `build_plan_multi` (single start) | `12,530 ns/op` | `79,809 ops/s` |
| `FixturePlayer::judge` (canonical lookup) | `2,774 ns/op` | `360,511 ops/s` |

Reproduce on your hardware at any time.

```sh
cargo run --locked --release --example bench
```

## Security and supply chain

- Minimal shipped dependency graph (`anyhow`, `clap`, `sha2`, `thiserror`) with zero `serde` or HTTP runtime crates in the shipped binary.
- Hard structural bounds matching the specification (`9991` JSON nesting containers, `4300` integer digits, `1 MiB` MCP line cap, iterative cycle detection resistant to stack exhaustion).
- Continuous `cargo-deny` advisory, license, and source checks, `CodeQL` analysis across Rust and workflows, and pinned Node-24 GitHub Action commit SHAs.
- Responsible vulnerability reporting guidelines stand documented in [`SECURITY.md`](SECURITY.md).

## Documentation

| Resource | Coverage |
| --- | --- |
| [Operator Handbook](https://david-engelmann.github.io/badbatch/) | Twelve chapters covering formats, recall walks, execution plans, WASM, MCP, and architecture |
| [Recall Graph Studio](https://david-engelmann.github.io/badbatch/playground/) | Zero-server interactive WebAssembly visualizer and threshold simulator |
| [`CONTRACT.md`](CONTRACT.md) | Formal specification of syntax rules, sort ordering, judgment envelopes, and exit codes |
| [`docs/GUIDE.md`](docs/GUIDE.md) | End-to-end walkthrough on committed synthetic fixtures |
| [`docs/BRIEF.md`](docs/BRIEF.md) | Concise architecture note and measured session outcomes |
| [`ROADMAP.md`](ROADMAP.md) | Bounded judgment-point boundaries and project scope |
| [`CHANGELOG.md`](CHANGELOG.md) | Release history from initial crate release to `v0.2.0` |

## License

MIT. See [`LICENSE`](LICENSE).
