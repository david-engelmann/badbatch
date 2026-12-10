# Run Records, Stamps, and Current State

`badbatch` keeps all provenance documents in plain, diffable, line-oriented UTF-8 text formats with explicit escaping rules and strict validation.

## Line splitting and comments

Inputs split strictly on LF (`\n`). Outside explicit `content` blocks, empty lines and lines starting with `#` are skipped as comments. Word splitting and whitespace trimming follow the documented Unicode separator table rather than locale heuristics.

Every path is normalized through one folding rule that rejects empty segments, `.`, `..`, backslashes, NUL bytes, and Windows-style drive prefixes.

## Run record format

A run record captures four header fields followed by `file` blocks and `artifact` blocks. Upstream recorders such as `flighttape` emit this stream during execution.

- Header lines define `run`, `agent`, `prompt-hash`, and `model` in any order, each appearing at most once and holding a single token.
- File entries take `file <path> created`, `file <path> modified`, or `file <path> deleted`. Created and modified files require a raw `content` block closed by a line containing strictly `end`. Deleted files take no content block.
- Artifact entries take `artifact <path> derived-from <parents> class <class>`, where `<parents>` is one or more comma-separated paths appearing elsewhere in the same run record, and `<class>` is one of `reversible`, `reversible-with-compensation`, `irreversible`, or `unclassed`, followed by a `content` block.

Every `artifact` parent edge must resolve to a path declared in the run record, and the derivation graph must be acyclic.

## Stamp format (`badbatch-stamp/1`)

`badbatch stamp` writes a deterministic manifest sorted by path across files and artifacts.

- Header line begins with `stamp <run-id>`, followed by `agent`, `prompt-hash`, and `model`.
- Each file line emits `file <path> <action> <sha256-or-none>`.
- Each artifact line emits `artifact <path> <class> <sha256> derived-from <sorted-comma-parents>`.

Because `badbatch stamp` hashes verbatim bytes from each content block and sorts file and artifact lines lexicographically, two runs over equivalent inputs produce identical bytes.

## Current state format

A current-state manifest records what sits on disk now so `recall` and `plan` never walk arbitrary directories or assume local state without explicit snapshots.

- Every line reads `file <path> <64-hex-lowercase-sha256>`.
- Duplicate paths in one current-state file are refused before walking starts.

When comparing a stamped artifact digest against `current-state`, an identical digest reports `current`, a differing digest reports `drifted`, and an absent path reports `missing`.
