# Changelog

All notable changes to `badbatch` are documented in this file.

## [0.2.0] - 2026-12-09

### Added
- Native Windows (`x86_64-pc-windows-msvc`), macOS (`aarch64` and `x86_64`), and Linux (`x86_64` and `aarch64`) cross-platform portability with `--version` and `-V` support.
- Structured JSON output via `--json` on `stamp`, `recall`, and `plan`, built on the crate's zero-serde JSON model.
- Dry-run `validate` subcommand for `record`, `stamp`, `state`, and `fixtures` inputs (`--json` or plain summary).
- Blast-radius `graph` subcommand emitting Mermaid, Graphviz DOT, and JSON derivation DAGs with chosen shortest-chain highlighting.
- Zero-dependency shell completion scripts via `badbatch completions` for `bash`, `zsh`, `fish`, and `powershell`.
- Runnable `examples/quickstart.rs` walkthrough and `examples/bench.rs` throughput harness.
- Supply-chain and distribution surfaces including `deny.toml`, SHA-256 verifying `install.sh` and `install.ps1`, Homebrew formula and renderer, zero-compile `action.yml`, and SHA-pinned release automation.
