# badbatch Operator Handbook

Walks a batch of stamped artifacts and lists everything downstream of the bad one, so a poisoned prompt or a broken model version can be recalled like a product recall.

Open the interactive [Recall Graph Studio](./playground/) running directly in client WebAssembly to inspect graphs, toggle poisoned start files, and simulate confidence thresholds without installing anything locally.

## Why operators use `badbatch`

Agentic engineering runs modify source files and emit multi-stage artifacts such as HTML reports, documentation summaries, PDF deliverables, and deployment archives. When a prompt injection or flawed model run poisons an upstream file, manual incident response misses transitive dependents or applies destructive cleanups to files that already drifted or disappeared.

`badbatch` answers three concrete questions strictly from recorded provenance data and current workspace checksums.

1. Which artifacts descend from one or more compromised files or runs, sorted from easiest to hardest remediation.
2. Which downstream paths remain identical to their stamped SHA-256 digests (`current`), which have changed on disk (`drifted`), and which are already gone (`missing`).
3. Which remediation actions belong under review for each impacted output (`rebuild-from-parents`, `remove-artifact`, `quarantine-artifact`, or `none required`).

## Strict boundaries

- Read-only analysis on recorded files and workspace checksum manifests.
- Zero filesystem mutations, zero network sockets, and zero live model calls.
- Deterministic output across CLI text, `--json`, Mermaid/DOT graphs, MCP tools, and WebAssembly.
- Bounded offline judgment seam (`--fixtures`) with fail-closed validation and a `0.60` confidence floor.

## Where to start

- New to the CLI. Begin with [Installation and Verification](install.md) and [Sixty-Second Quickstart](quickstart.md).
- Integrating into CI or editor agents. Read [CLI, JSON Output, and DAG Export](cli-and-graph.md) and [MCP Server and AI Agent Plugins](mcp-and-plugins.md).
- Auditing guarantees and parsers. Jump to [Security, Limits, and Supply Chain](security.md) and [Crate Architecture and Contract](architecture.md).
