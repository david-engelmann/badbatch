# Examples

These files capture one complete synthetic session (`run-0013`) covering a run record, its normalized stamp, a workspace current-state snapshot, and the resulting recall and remediation plan from `src/report.py`. Run every command below from the repository root after `cargo build`, or run the Rust API walkthrough via `cargo run --example quickstart`. See [`docs/GUIDE.md`](../docs/GUIDE.md) for a longer step-by-step tour.

| File | Purpose |
| --- | --- |
| [run-record.txt](run-record.txt) | Raw recorded stream from one synthetic agent run |
| [stamp.txt](stamp.txt) | Normalized manifest printed by `badbatch stamp` |
| [current-state.txt](current-state.txt) | Snapshot of SHA-256 digests currently present on disk |
| [recall.txt](recall.txt) | Blast-radius recall walk starting from `src/report.py` |
| [plan.txt](plan.txt) | Operator review plan starting from `src/report.py` |
| [quickstart.rs](quickstart.rs) | Embedded Rust library usage demonstrating core crate functions |
| [bench.rs](bench.rs) | Release-mode latency and throughput harness |

## Stamping four files and five artifacts

```console
$ ./target/debug/badbatch stamp examples/run-record.txt
stamp run-0013
agent writer-3
prompt-hash b41d90
model synth-writer-2
file src/data.csv modified 2e0787a747c1ee8ffb27bb394ec06403d5ec0cb82bce31d88c163d7413c34fee
file src/legacy.py deleted none
file src/notes.txt created 246ab779f0af03540f7be8281a4c88ae9a3160724a92c55ca366b72af10032db
file src/report.py created 132d06a4ef6d4c6d3be527e6c8cfeae8805cfe375b53c795bd4583371c2d6f08
artifact build/chart.png reversible dc777fb3f8889615e748da9cafdbe16fe0fa1d7c0997fb3eb4c4047d9eafaf59 derived-from src/data.csv
artifact build/report.html reversible 12c4808c74ebc0c7ea8139991a7e6b7deef13f0f058bc729212264057c5740f4 derived-from src/report.py
artifact dist/bundle.zip irreversible 41d4b860f08961637c13f18670cb5585d1be4f597f300c7274b39ee7d6eddc18 derived-from src/data.csv
artifact docs/summary.md reversible-with-compensation 684303e5b6aaf5323aabb483b393463bc530a990b1e1d0d706b082d7acb70594 derived-from build/report.html
artifact exports/report.pdf irreversible 492731e3de3cdce6740a08859ff78756a4f4cc00ce16d5e829823bc4dcf5ee4f derived-from docs/summary.md
```

## Leaf and deleted file starts

A start path can be any stamped file entry with zero downstream dependents (`src/notes.txt`), or even a file deleted by the run (`src/legacy.py`). Both print the start header with zero artifact lines and exit with status `0`.

```console
$ ./target/debug/badbatch recall examples/stamp.txt examples/current-state.txt src/notes.txt
recall src/notes.txt
```

```console
$ ./target/debug/badbatch recall examples/stamp.txt examples/current-state.txt src/legacy.py
recall src/legacy.py
```

## Candidate compensation plan

Running `badbatch plan` reproduces [plan.txt](plan.txt) byte-for-byte with exit status `0`, leaving remediation decisions strictly to human sign-off.

```console
$ ./target/debug/badbatch plan examples/stamp.txt examples/current-state.txt src/report.py
plan src/report.py
artifact build/report.html reversible current chain src/report.py -> build/report.html
compensation rebuild-from-parents
compensation remove-artifact
artifact docs/summary.md reversible-with-compensation missing chain src/report.py -> build/report.html -> docs/summary.md
compensation none required, the artifact is already absent
artifact exports/report.pdf irreversible current chain src/report.py -> build/report.html -> docs/summary.md -> exports/report.pdf
compensation quarantine-artifact
```
