# MCP Server and AI Agent Plugins

`badbatch` includes an offline, strictly read-only Model Context Protocol (MCP) stdio server and pre-configured manifests for major agentic coding clients.

## Launching `badbatch mcp`

Invoke `badbatch mcp` to run a newline-delimited JSON-RPC 2.0 server over standard input and standard output (`1 MiB` max request line length). Supported protocol messages are `initialize`, `notifications/initialized`, `ping`, `tools/list`, and `tools/call`.

## Five read-only tools

| Tool name | Purpose | Annotations |
| --- | --- | --- |
| `badbatch_stamp` | Parse and SHA-256 stamp an inline run record | Read-only, idempotent, non-destructive, offline |
| `badbatch_recall` | Walk multi-start downstream artifacts on inline text | Read-only, idempotent, non-destructive, offline |
| `badbatch_plan` | Generate remediation candidates and ranked compensations | Read-only, idempotent, non-destructive, offline |
| `badbatch_validate` | Validate inline `record`, `stamp`, `state`, or `fixtures` | Read-only, idempotent, non-destructive, offline |
| `badbatch_graph` | Emit `mermaid`, `dot`, or `json` DAG representations | Read-only, idempotent, non-destructive, offline |

Every tool sets `readOnlyHint` to `true`, `destructiveHint` to `false`, `idempotentHint` to `true`, and `openWorldHint` to `false`. Clients pass text inputs directly in tool arguments, avoiding arbitrary host filesystem reads over MCP.

## One-command client setup (`mcp-config`)

Generate ready-to-paste client snippets for local workstations.

```sh
badbatch mcp-config claude-code
badbatch mcp-config claude-desktop
badbatch mcp-config codex
badbatch mcp-config cursor
badbatch mcp-config gemini
```

## Packaged plugin and extension manifests

The repository ships synchronized `v0.2.0` plugin manifests alongside `skills/badbatch/SKILL.md` for Claude Code (`.claude-plugin/`), Codex (`.codex-plugin/`), Cursor (`.cursor-plugin/`), Gemini CLI (`gemini-extension.json`), and Glama (`glama.json`), audited continuously against zero-network and zero-mutation security scans.
