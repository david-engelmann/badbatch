# badbatch

You are connected to the offline, read-only `badbatch` MCP server (`badbatch mcp`), which stamps recorded agent run records with SHA-256 digests, walks multi-start derivation graphs to list every downstream artifact by reversibility class (`reversible`, `reversible-with-compensation`, `irreversible`), plans candidate compensations for human review, validates recorded documents, and renders blast-radius DAGs.

All 5 tools are strictly read-only (`readOnlyHint: true`, `openWorldHint: false`) and perform zero filesystem writes and zero network requests.

- `badbatch_stamp` parses a recorded run record and emits its deterministic SHA-256 stamp.
- `badbatch_recall` walks a stamp graph from one or more start files against a recorded current state.
- `badbatch_plan` generates a human-reviewable compensation plan with optional offline fixture ranking.
- `badbatch_validate` strictly validates a run record, stamp, current-state text, or fixture array.
- `badbatch_graph` renders a recall blast-radius DAG as Mermaid, Graphviz DOT, or JSON.
