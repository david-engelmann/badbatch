# Examples

These files are one synthetic session. A run record, the stamp printed
from it, a recorded current state, and the recall and plan produced
from src/report.py. Run every command from the repository root after
`cargo build`. The output shown here is captured from a real run.
The [guide](../docs/GUIDE.md) walks the same files at more length.

| File | What it holds |
| --- | --- |
| [run-record.txt](run-record.txt) | The recorded text one synthetic run left behind |
| [stamp.txt](stamp.txt) | The stamp the stamp command prints for that run record |
| [current-state.txt](current-state.txt) | A recorded list of the digests the paths carry now |
| [recall.txt](recall.txt) | The recall walk from src/report.py |
| [plan.txt](plan.txt) | The plan from src/report.py |

The stamp names four files and five artifacts.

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

## Walks that the guide does not already show

A start can be a stamped file that no artifact derives from. The walk
lists no artifacts and exits 0. The same holds for the deleted file
src/legacy.py.

```console
$ ./target/debug/badbatch recall examples/stamp.txt examples/current-state.txt src/notes.txt
recall src/notes.txt
```

```console
$ ./target/debug/badbatch recall examples/stamp.txt examples/current-state.txt src/legacy.py
recall src/legacy.py
```

The plan for src/report.py is also committed as plan.txt. A measured
run prints the same bytes and exits 0.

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
