# Security, Limits, and Supply Chain

Because incident response tools are executed under pressure during potential compromises, `badbatch` minimizes both runtime attack surface and supply-chain exposure.

## Minimal dependency graph

The shipped binary and library depend strictly on four audited Rust crates (`anyhow`, `clap`, `sha2`, `thiserror`) with zero `serde`, zero TLS/HTTP clients, zero async runtimes, and zero procedural parsing frameworks in production builds. Host filesystem loaders in `judgment` and `validate` are further gated behind `cfg(not(target_arch = "wasm32"))`.

## Explicit structural bounds

Unbounded recursion or integer parsing on hostile inputs can crash incident triage pipelines before operators read an error. `badbatch` enforces explicit ceilings tested across its corpus suite.

- JSON container nesting depth caps at `9991` containers (`exit 1` beyond ceiling).
- Integer literal parsing caps at `4300` significant digits (`exit 1` beyond ceiling).
- Surrogate escape code points in strings preserve exact distinguishability instead of lossy replacement.
- Derivation cycle detection uses explicit iterative state markers rather than unbounded recursion.
- `badbatch mcp` bounds every newline JSON-RPC request frame at `1 MiB`.
- Path folding rejects empty segments, `.` or `..` traversal, backslashes, NUL bytes, and drive prefixes uniformly across Unix and Windows targets (`cfg(unix)` preserves raw `OsStrExt` byte semantics).

## Build and artifact attestation

- Release builds publish checksum manifests (`SHA256SUMS.txt`) verified automatically by `install.sh` and `install.ps1`.
- Continuous `cargo-deny` gates verify advisories, licenses (`MIT` / `Apache-2.0` / compatible permissive licenses), banned crates, and trusted crates.io sources (`deny.toml`).
- `CodeQL` scans both Rust code and GitHub Actions workflows, and workflows pin external actions by full Git commit SHA on Node-24 runners.
- Vulnerability disclosure instructions live in [`SECURITY.md`](https://github.com/david-engelmann/badbatch/blob/main/SECURITY.md).
