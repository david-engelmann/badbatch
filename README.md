# badbatch

Walks a batch of stamped artifacts and lists everything downstream of the bad one, so a poisoned prompt or a broken model version can be recalled like a product recall.

Badbatch is a command line tool that works from recorded files. The stamp command reads one run record, the recorded text one run left behind about its own work, and prints the stamp for it, naming the agent, the prompt hash, and the model with the digest of every file and artifact the run produced. The recall command walks the stamp graph from one or more stamped files and lists every downstream artifact once, with its reversibility class, its status against a recorded current state, and the chain of derivation that reaches it. The plan command prints the same walk as a plan for a human reviewer, with the candidate compensations each artifact carries. The walk and the plan report only and change nothing, and executing a recall is a separate reviewed act that this tool never performs. Flighttape records the run itself, and badbatch stamps what the run left behind.

[![CI](https://github.com/david-engelmann/badbatch/actions/workflows/ci.yml/badge.svg)](https://github.com/david-engelmann/badbatch/actions/workflows/ci.yml) [![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](LICENSE)

```console
$ ./target/debug/badbatch recall examples/stamp.txt examples/current-state.txt src/report.py
recall src/report.py
artifact build/report.html reversible current chain src/report.py -> build/report.html
artifact docs/summary.md reversible-with-compensation missing chain src/report.py -> build/report.html -> docs/summary.md
artifact exports/report.pdf irreversible current chain src/report.py -> build/report.html -> docs/summary.md -> exports/report.pdf
```

## Install

Badbatch is a Rust crate that builds from source with cargo.

```sh
git clone https://github.com/david-engelmann/badbatch.git
cd badbatch
cargo build
```

The binary lands at target/debug/badbatch, and the test suite runs with `cargo test`. The build needs a Unix environment such as Linux, macOS, or WSL on Windows.

## Quickstart

From the repository root, with the committed examples.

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

## What it covers and what it does not

| Badbatch does | Badbatch does not |
| --- | --- |
| Stamp each file a recorded run touched with its action and content digest, or none for a deleted file, and each artifact with its class, digest, and parents | Watch a live run or record it as it happens |
| Walk the stamp graph and list every downstream artifact once, with its chain | Guess at links the stamp does not record |
| Sort each artifact into reversible, reversible with compensation, or irreversible | Change, delete, or restore any file |
| Compare each artifact with a recorded current state as current, drifted, or missing | Read the working tree on its own |
| Print candidate compensations for a human reviewer | Execute or approve a recall |

## What it covers and what it does not

| Badbatch does | Badbatch does not |
| --- | --- |
| Stamp the files and artifacts a recorded run left behind | Record the run itself |
| Walk the stamp graph from one or more starts and list every downstream artifact once | Change any file or carry out a recall |
| Report each artifact's reversibility class and its status against a recorded current state | Repair a drifted artifact or restore a missing one |
| Print a plan of candidate compensations for a human reviewer | Approve or apply a compensation |
| Consult recorded judgment fixtures when asked | Call a model or fetch anything from the network |

## Related tools

| Tool | What it covers |
| --- | --- |
| [flighttape](https://github.com/david-engelmann/flighttape) | Records the agent run itself as one tape of events, tool calls, diffs, spend, timings, and outcome |
| [secondtake](https://github.com/david-engelmann/secondtake) | Compares runs from before and after a setup change and proposes keep, tune, or revert |
| [paperproof](https://github.com/david-engelmann/paperproof) | Checks an agent's work report against the evidence it cites |
| [recognitio](https://github.com/david-engelmann/recognitio) | Pulls a pull request or commit range into one verified review packet |

## Documentation

The [docs index](docs/README.md) lists the guide, the contract, the roadmap, and the example files. The [guide](docs/GUIDE.md) walks the examples from a run record to a recall plan.

## Usage

### stamp

`badbatch stamp <run-record>` reads one run record and prints its stamp, as the quickstart shows. One line stands per file the run touched, naming the path, the action, and the digest of its recorded content, with the word none in place of a digest for a deleted file, and one line stands per artifact, naming the path, its reversibility class, its digest, and the paths it derives from. A record that breaks the format is refused with one error line naming the source and the defect, and no partial stamp is printed.

### recall

`badbatch recall <stamp> <current-state> <start>...` walks the stamp graph from one or more stamped files at once and prints the union of the artifacts any start reaches, each artifact once, as the block at the top of this page shows for one start. Every artifact line names the artifact, its class, its status against the current state, current or drifted or missing, and its chain, and the chain an artifact carries is the chain the single start walk from the earliest start in argument order that reaches it would print. The walk reports the status it finds and never repairs a drifted artifact and never restores a missing one. With `--fixtures <directory>` the walk also consults recorded judgment fixtures, and a trusted answer may propose a class for an artifact the stamp leaves unclassed, printed as the class word followed by the word proposed and never recorded as the class. Where no trusted answer proposes a class for an unclassed artifact the walk would list, the recall refuses with one error line naming the source and the artifact, and plan refuses the same way, since both run the one walk.

### plan

`badbatch plan <stamp> <current-state> <start>...` runs the same walk and prints a plan for a human reviewer, one header line per start, with the artifact lines of the recall and under each of them the candidate compensations the artifact carries by its class and its status.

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

With `--fixtures <directory>` a trusted recorded ranking may order the candidates an artifact carries, printing the score after the candidate name, and the candidates no trusted score covers keep their canonical order after them. The plan executes nothing and approves nothing, and a ranking is never written back into any file.

Every command reads only the files it is handed and writes nothing to any file. Documents print to the standard output and error lines to the standard error. A file that cannot be read or an input that is malformed refuses with one error line and exit status 2, and a malformed invocation exits with status 2. A line that cannot be printed because its stream is already gone answers with status 120 instead, and a document of 8192 bytes or more that cannot finish printing answers with status 2 when its error line can be printed, and an input past a reader ceiling refuses with status 1, as BB-37 states.

## Status

The tool is complete at the surface its contract describes, with no stubbed or held back part, and the full CI gate runs on every change. Round 10 landed in PR 22, completing the two help pins with the root table assertion and the recursive short derivation. Round 11 landed in PR 24, firing the help short behind every command in the committed corpus. Round 12 landed in PR 26, pinning the argument scanner's branches by direct unit tests. Round 13 landed in PR 29, completing the corpus harness so it asserts the staged directory stands byte-identical after every case, and pinning the two intra-branch shapes Round 12 named. Round 14 landed in PR 31, firing the current state reader's refusal families and the multi-start discipline behind the recall and plan commands in the committed corpus. Round 15 landed in PR 33, firing the judgment fixture player's load and validation families behind the recall command in thirty-six committed corpus cases. Round 16 landed in PR 36, firing the run record reader's refusal families behind the stamp command in twenty three committed corpus cases. Round 17 landed in PR 38, firing the plan surface's unstaged shapes behind the plan command in eight committed corpus cases. Round 18 landed in PR 40, firing the recall walk's chain selection and ownership rules behind the recall command in seven committed corpus cases. Round 19 landed in PR 42, firing the stamp builder's derivation lists and content digests behind the stamp command in six committed corpus cases. Round 20 landed in PR 44, firing the compensation ranking behind the plan command in six committed corpus cases. Round 21 landed in PR 46, firing the recorded current state reader behind the recall and plan commands in six committed corpus cases. Round 22 landed in PR 48, firing the run record reader edges behind the stamp command in six committed corpus cases. Round 23 landed in PR 50, firing the run order compounds behind the recall and plan commands in seven committed corpus cases. Round 24 landed in PR 52, firing the stamp builder behind the stamp command in six committed corpus cases. Round 25 landed in PR 54, firing the recall walk chain shapes behind the recall command in six committed corpus cases. Round 26 landed in PR 56, firing the plan candidate precedence behind the plan command in six committed corpus cases. Round 27 landed in PR 58, firing the record graph checks together behind the stamp command in six committed corpus cases. Round 28 landed in PR 60, firing the record entry judgment order behind the stamp command in six committed corpus cases. Round 29 landed in PR 62, firing the record graph order behind the stamp command in six committed corpus cases. Round 30 landed in PR 64, firing the header and content block order behind the stamp command in six committed corpus cases. Round 31 landed in PR 66, firing the stamp reader walk order behind the recall command in seven committed corpus cases. Round 32 landed in PR 70, pinning the state reader per line judgment order behind the recall and plan commands in six committed corpus cases. Round 33 landed in PR 74, pinning the stamp reader header walk behind the recall and plan commands in six committed corpus cases. Round 34 landed in PR 78, pinning the stamp reader path judgments and shared seen set behind the recall command in six committed corpus cases. Round 35 landed in PR 82, pinning the fixture player validation order behind the recall and plan commands in eight committed corpus cases. Round 36 landed in PR 85, pinning the classification requests the walk builds in six committed corpus cases. Round 37 landed in PR 89, pinning the plan score print in six committed corpus cases. Round 38 landed in PR 94, pinning the folded path forms in six committed corpus cases. Round 39 landed in PR 97, pinning the carriage return in six committed corpus cases. Round 40 landed in PR 101. Round 41 landed in PR 105. Round 42 landed in PR 109. Round 43 landed in PR 113. Round 44 landed in PR 117. Round 45 landed in PR 121. Round 46 landed in PR 124. Round 47 landed in PR 128. Round 59 landed in PR 174. Round 60 landed in PR 178. Round 61 landed in PR 179. Round 62 landed in PR 181. Round 63 landed in PR 184. Round 64 landed in PR 187. Round 65 landed in PR 190. Round 66 landed in PR 193. Round 67 landed in PR 196. Round 68 landed in PR 199. Round 69 landed in PR 202. Round 70 landed in PR 205. Round 71 landed in PR 208. Round 72 landed in PR 211. Round 73 landed in PR 214. Round 74 landed in PR 217. Round 75 landed in PR 220. Round 76 landed in PR 225. Round 77 landed in PR 230. Round 78 landed in PR 234. Round 79 landed in PR 236. Round 80 landed in PR 239. Round 81 landed in PR 242. Round 82 landed in PR 245. Closed rounds 82 of 100.

## License

MIT. See [LICENSE](LICENSE).
