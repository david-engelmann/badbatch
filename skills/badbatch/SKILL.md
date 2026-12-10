---
name: badbatch
description: Stamp recorded agent run artifacts with SHA-256 provenance, walk multi-start derivation graphs to list downstream artifacts by reversibility class, and build human-reviewed compensation plans without touching disk or executing recalls. Use when auditing a poisoned prompt or broken model run, validating stamps, or generating recall DAGs.
---

# badbatch

`badbatch` stamps what a run left behind and walks the stamp graph when a recall is needed. It reads recorded run records, stamps, current-state digest lists, and optional offline judgment fixtures, writes nothing to disk, and never executes recall actions itself.

## Requirements

Check that the `badbatch` binary is on `PATH`.

```sh
badbatch --version
```

If missing, install from Crates.io (`cargo install badbatch --locked`) or via `install.sh`.

## Stamp a recorded run

```sh
badbatch stamp examples/run-record.txt
badbatch stamp --json examples/run-record.txt
```

Every touched file receives its action and SHA-256 digest (`none` for `deleted`), and every declared artifact records its reversibility class, digest, and derivation parents.

## Walk downstream artifacts for recall

```sh
badbatch recall examples/stamp.txt examples/current-state.txt src/report.py
badbatch recall --json examples/stamp.txt examples/current-state.txt src/report.py src/data.csv
```

Multi-start walks report the union of downstream artifacts once each, sorted by reversibility class (`reversible`, `reversible-with-compensation`, `irreversible`), with earliest-start shortest-chain ownership and drift status (`current`, `drifted`, or `missing`).

## Build a human-reviewable plan or DAG

```sh
badbatch plan examples/stamp.txt examples/current-state.txt src/report.py
badbatch graph examples/stamp.txt examples/current-state.txt src/report.py --format mermaid
badbatch validate stamp examples/stamp.txt --json
```

## MCP tools

When running through `badbatch mcp`, five strictly read-only tools are exposed over JSON-RPC 2.0 stdio.

- `badbatch_stamp` emits a deterministic `badbatch-stamp/1` summary for a run record.
- `badbatch_recall` runs a multi-start recall walk over stamp and current-state inputs.
- `badbatch_plan` builds a ranked compensation review plan without executing any action.
- `badbatch_validate` validates a `record`, `stamp`, `state`, or `fixtures` payload.
- `badbatch_graph` renders a recall blast-radius DAG as Mermaid, DOT, or JSON.
