# Crate Architecture and Contract

Every public module in `badbatch` maps directly to a bounded stage in the provenance pipeline, governed end-to-end by [`CONTRACT.md`](https://github.com/david-engelmann/badbatch/blob/main/CONTRACT.md).

## Module inventory

| Module | Responsibility |
| --- | --- |
| `src/pytext.rs` and `src/paths.rs` | LF line splitting, Unicode separator trimming, path folding, and Unix/Windows `OsStr` byte bridges |
| `src/pyjson.rs` | Deterministic canonical JSON reader and serializer enforcing surrogate, depth, and digit bounds |
| `src/records.rs` | Run-record parser and iterative cycle refusal over `derived-from` graphs |
| `src/stamps.rs` | SHA-256 stamp construction, sorting, formatting, and round-trip parsing (`badbatch-stamp/1`) |
| `src/walk.rs` | Current-state parser and multi-start BFS recall walk with shortest-chain ownership |
| `src/judgment.rs` | Strict fixture validation, `FixturePlayer` file and in-memory loading, and confidence gate (`0.60`) |
| `src/plan.rs` | Compensation candidate generation and offline ranking sort |
| `src/format_json.rs` | Canonical `--json` encoders built atop `pyjson` |
| `src/validate.rs`, `src/graph.rs`, `src/completions.rs` | Input validation CLI, Mermaid/DOT/JSON DAG rendering, and shell completion emitters |
| `src/mcp.rs` and `src/main.rs` | Local read-only JSON-RPC stdio server and CLI entry handling `clap`, help invariants, and exit codes |

## Program boundary with `flighttape`

`badbatch` intentionally stops at stamping, walking, validating, and planning what an execution run left behind. Live run capture belongs to upstream recorders (`flighttape`), and executing destructive cleanups belongs to downstream operators and CI workflows after reviewing `badbatch plan`.

## Verification depth

The repository runs unit suites, end-to-end process tests, help-contract assertions, deterministic asset checks (`tools/render_assets --check`), WASM browser targets, cross-platform macOS and Windows CI legs, and a committed corpus suite pinning over three thousand parser, walk, plan, judgment, and CLI invocation edge cases against clean `git archive` extractions.
