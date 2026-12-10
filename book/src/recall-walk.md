# Multi-Start Recall Walks

Incidents rarely isolate to a single corrupted file. A poisoned prompt often edits two or three source modules in the same session, and downstream build pipelines merge those modules into shared artifacts.

## Breadth-first shortest chains

Given one start path, `badbatch recall` performs a breadth-first traversal along reverse `derived-from` edges in the stamp graph.

1. Start files must appear as `file` entries in the stamp. Naming an unknown path or an artifact path directly as a start refuses immediately with exit status `2`.
2. Each reachable artifact records the shortest derivation chain (`start -> ... -> artifact`) measured in hop count.
3. Ties between equal-length chains from the same start resolve lexicographically by parent path at each hop.

## Multiple starts and ownership

Passing multiple `<start>` paths walks all of them in a single pass and prints one unified artifact section without duplicate artifact rows.

```sh
badbatch recall examples/stamp.txt examples/current-state.txt src/report.py src/data.csv
```

When two starts can both reach the same artifact, two strict invariants govern the output.

- One header line `recall <start>` appears per start argument in exact CLI argument order.
- Each reached artifact appears exactly once, carrying the shortest chain belonging to the **earliest** start argument in CLI order that can reach it.

## Canonical output sort order

After collecting the union of impacted artifacts, `badbatch` sorts them for human triage by risk and predictability.

1. `reversible` artifacts first
2. `reversible-with-compensation` artifacts second
3. `irreversible` artifacts last
4. Lexicographic path order within each reversibility class

Because paths from `src/notes.txt` or `src/legacy.py` in `run-0013` have no downstream artifacts, walking from those starts prints only the header line and exits with status `0`.
