# CLI, JSON Output, and DAG Export

`badbatch` exposes eight subcommands built over one strict CLI parser and canonical JSON serializer with zero `serde` or `serde_json` runtime dependencies.

## Structured JSON mode (`--json`)

The core workflow subcommands (`stamp`, `recall`, `plan`, and `validate`) accept `--json` to emit deterministic single-document JSON ready for scripts, CI gates, and incident tooling.

```sh
badbatch stamp examples/run-record.txt --json
badbatch recall examples/stamp.txt examples/current-state.txt src/report.py --json
badbatch plan examples/stamp.txt examples/current-state.txt src/report.py --json
badbatch validate fixtures fixtures/ --json
```

Notice that `--f` remains an unambiguous short prefix of `--fixtures` on both `recall` and `plan`, preserving compatibility across scripted invocations.

## Visualizing blast radii (`graph`)

`badbatch graph` runs the multi-start recall walk and renders the provenance derivation graph with color-coded classes, reachability states, and chosen shortest chains.

```sh
badbatch graph --format mermaid examples/stamp.txt examples/current-state.txt src/report.py src/data.csv
badbatch graph --format dot examples/stamp.txt examples/current-state.txt src/report.py
badbatch graph --format json examples/stamp.txt examples/current-state.txt src/report.py
```

Supported `--format` values are `mermaid`, `dot`, and `json`.

## Validating inputs independently (`validate`)

`badbatch validate <kind> <path>` validates one document or fixtures directory without printing a full manifest or running a walk. Supported `<kind>` tokens are `record`, `stamp`, `state`, and `fixtures`.

## Exit code contract

| Exit code | Meaning |
| --- | --- |
| `0` | Command succeeded cleanly |
| `1` | Parser hit recursion (`9991` containers) or integer digit (`4300` digits) limits |
| `2` | Invalid arguments, unreadable file, malformed input, unclassed refusal, or cycle |
| `120` | Output stream closed before writing complete line or flush failed |

Every error writes one clean diagnostic line to standard error and writes nothing to partial files.
