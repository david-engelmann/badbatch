# Sixty-Second Quickstart

This walkthrough uses the committed synthetic session (`run-0013`) under `examples/` so every digest and chain is reproducible offline.

## Step 1. Stamp the run record

Run `badbatch stamp` on the raw run record to normalize headers, compute SHA-256 digests of every recorded content block, sort paths canonically, and verify the derivation DAG has zero cycles.

```sh
badbatch stamp examples/run-record.txt > stamp.txt
```

The generated `stamp.txt` lists four source files (`src/data.csv`, `src/legacy.py`, `src/notes.txt`, `src/report.py`) and five derived artifacts across three reversibility classes.

## Step 2. Validate files before walking

Before running a batch incident triage, `badbatch validate` verifies syntax and graph invariants on any input file or fixtures directory.

```sh
badbatch validate record examples/run-record.txt --json
badbatch validate stamp stamp.txt --json
badbatch validate state examples/current-state.txt --json
```

Each valid document exits with status `0` and reports the detected entry counts without running a walk.

## Step 3. Run a blast-radius recall walk

Suppose `src/report.py` contained a poisoned instruction. Pass the stamp, current disk digests, and poisoned start path to `badbatch recall`.

```console
$ badbatch recall stamp.txt examples/current-state.txt src/report.py
recall src/report.py
artifact build/report.html reversible current chain src/report.py -> build/report.html
artifact docs/summary.md reversible-with-compensation missing chain src/report.py -> build/report.html -> docs/summary.md
artifact exports/report.pdf irreversible current chain src/report.py -> build/report.html -> docs/summary.md -> exports/report.pdf
```

Notice how `badbatch` immediately identifies both local state and remediation tier.

- `build/report.html` matches its stamped hash (`current`) and is `reversible`.
- `docs/summary.md` requires compensation in principle (`reversible-with-compensation`), yet it is already `missing` from the workspace.
- `exports/report.pdf` is still `current` and marked `irreversible`, placing it last so downstream quarantine stands out clearly.

## Step 4. Generate a reviewable remediation plan

```console
$ badbatch plan stamp.txt examples/current-state.txt src/report.py
plan src/report.py
artifact build/report.html reversible current chain src/report.py -> build/report.html
compensation rebuild-from-parents
compensation remove-artifact
artifact docs/summary.md reversible-with-compensation missing chain src/report.py -> build/report.html -> docs/summary.md
compensation none required, the artifact is already absent
artifact exports/report.pdf irreversible current chain src/report.py -> build/report.html -> docs/summary.md -> exports/report.pdf
compensation quarantine-artifact
```

Pass `--json` to either `recall` or `plan` to ingest the sorted blast-radius table into incident tickets or CI dashboards.
