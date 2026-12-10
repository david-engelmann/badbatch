# Guide

This guide walks the committed examples from a run record to a recall
plan. Every command runs from the repository root after `cargo build`,
and every output block below is the real output of the command above it.

## The files

| File | What it holds |
| --- | --- |
| [examples/run-record.txt](../examples/run-record.txt) | The recorded text one synthetic run left behind, with its header, the files it touched, and the artifacts it produced |
| [examples/stamp.txt](../examples/stamp.txt) | The stamp the stamp command prints for that run record |
| [examples/current-state.txt](../examples/current-state.txt) | A recorded list of the digests the paths carry now |
| [examples/recall.txt](../examples/recall.txt) | The recall walk from src/report.py |
| [examples/plan.txt](../examples/plan.txt) | The plan from src/report.py |

## 1. Stamp the run

The stamp command reads the run record and prints one line per file and
one line per artifact, each with the digest of its recorded content. The
README quickstart shows the full stamp, and examples/stamp.txt holds it.

```console
$ ./target/debug/badbatch stamp examples/run-record.txt > /tmp/stamp.txt
$ diff /tmp/stamp.txt examples/stamp.txt && echo same
same
```

## 2. Walk from one bad file

Suppose src/data.csv turns out to be bad. The recall command walks the
stamp graph from it and lists every artifact downstream, compared with
the current state.

```console
$ ./target/debug/badbatch recall examples/stamp.txt examples/current-state.txt src/data.csv
recall src/data.csv
artifact build/chart.png reversible drifted chain src/data.csv -> build/chart.png
artifact dist/bundle.zip irreversible current chain src/data.csv -> dist/bundle.zip
```

The chart is drifted because the digest in the current state differs
from the digest the stamp recorded. The bundle still carries the
stamped digest, so it is current.

## 3. Walk from more than one start

Several starts walk at once, and each artifact appears once in the
union, sorted by class from reversible to irreversible.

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

The summary is missing because the current state lists no digest for it.

## 4. Print a plan for a reviewer

The plan command runs the same walk and lists, under each artifact, the
candidate compensations its class and status allow.

```console
$ ./target/debug/badbatch plan examples/stamp.txt examples/current-state.txt src/data.csv
plan src/data.csv
artifact build/chart.png reversible drifted chain src/data.csv -> build/chart.png
compensation quarantine-artifact
compensation remove-artifact
artifact dist/bundle.zip irreversible current chain src/data.csv -> dist/bundle.zip
compensation quarantine-artifact
```

The plan executes nothing. Carrying out a recall is a separate reviewed
act that badbatch never performs.

## 5. A start the stamp does not know

A start must be a file entry in the stamp. Anything else is refused with
one error line on the standard error and exit status 2.

```console
$ ./target/debug/badbatch recall examples/stamp.txt examples/current-state.txt src/missing.py
error: the recall cannot start from src/missing.py, which is not a file entry in the stamp
```

## Going further

The `--fixtures <directory>` option on recall and plan consults recorded
judgment fixtures, and the README Usage section describes what it may
change. The [contract](../CONTRACT.md) states every format and rule as an
obligation that can fail.
