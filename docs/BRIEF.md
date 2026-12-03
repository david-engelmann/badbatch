# Why a poisoned file needs a product recall

This brief is a short talking point for the tool. Every command below
was run from the repository root after `cargo build`. The output is
the real output of that command.

## The problem

A run leaves files and artifacts behind. Later one of those files
turns out to be bad, a poisoned prompt or a broken model version. The
question is not only what that file contains now. The question is
which artifacts were derived from it, whether those artifacts still
match a recorded state, and what a reviewer could do about each one.

## Why it matters now

Agent runs write trees of derived artifacts. A report can depend on a
chart, which depends on a data file. Recalling the downstream set by
hand is slow and easy to get wrong. The stamp, the walk, and the plan
are mechanical, they change nothing on disk, and they read only
recorded inputs.

## How it works

The stamp command reads a run record, the text one run left about its
own work, and prints a stamp that names every file and artifact with
its digest and its parents. The recall command walks that stamp from
one or more starts and lists every downstream artifact once, with its
reversibility class, its status against a recorded current state, and
the chain of derivation that reaches it. The plan command prints the
same walk with candidate compensations for a human reviewer. The
walk and the plan report only. Carrying out a recall is a separate
reviewed act that this tool never performs.

## What a measured run shows

The counts below come from running the committed example session only.

The stamp for the committed run record names four files and five
artifacts, and the command exits 0. The full stamp is in
[examples/README.md](../examples/README.md) and in the repository
README.

A walk from src/report.py lists three artifacts. One of them,
docs/summary.md, is missing from the recorded current state. The
command exits 0.

```console
$ ./target/debug/badbatch recall examples/stamp.txt examples/current-state.txt src/report.py
recall src/report.py
artifact build/report.html reversible current chain src/report.py -> build/report.html
artifact docs/summary.md reversible-with-compensation missing chain src/report.py -> build/report.html -> docs/summary.md
artifact exports/report.pdf irreversible current chain src/report.py -> build/report.html -> docs/summary.md -> exports/report.pdf
```

A walk from src/data.csv lists two artifacts. build/chart.png is
drifted, and dist/bundle.zip is current. The command exits 0.

```console
$ ./target/debug/badbatch recall examples/stamp.txt examples/current-state.txt src/data.csv
recall src/data.csv
artifact build/chart.png reversible drifted chain src/data.csv -> build/chart.png
artifact dist/bundle.zip irreversible current chain src/data.csv -> dist/bundle.zip
```

A walk from both starts lists all five artifacts once and exits 0.

```console
$ ./target/debug/badbatch recall examples/stamp.txt examples/current-state.txt src/report.py src/data.csv
recall src/report.py
recall src/data.csv
artifact build/chart.png reversible drifted chain src/data.csv -> build/chart.png
artifact build/report.html reversible current chain src/report.py -> build/report.html
artifact docs/summary.md reversible-with-compensation missing chain src/report.py -> build/report.html -> docs/summary.md
artifact dist/bundle.zip irreversible current chain src/data.csv -> dist/bundle.zip
artifact exports/report.pdf irreversible current chain src/report.py -> build/report.html -> docs/summary.md -> exports/report.pdf
```

A walk from src/notes.txt, a stamped file that no artifact derives
from, lists no artifacts and exits 0. The same holds for the deleted
file src/legacy.py. Those two runs are captured in
[examples/README.md](../examples/README.md).

A start that is not a file entry in the stamp is refused and exits 2.

```console
$ ./target/debug/badbatch recall examples/stamp.txt examples/current-state.txt src/missing.py
error: the recall cannot start from src/missing.py, which is not a file entry in the stamp
```

The [guide](GUIDE.md) walks the same session from the run record to a
plan. The [examples index](../examples/README.md) lists the files and
the additional captured walks.
