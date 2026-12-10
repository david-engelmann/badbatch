# Documentation

- [BRIEF.md](BRIEF.md) is a short talking point that states the problem, why a recall walk matters now, how the tool works, and the results of running the committed example session.
- [GUIDE.md](GUIDE.md) walks the committed examples from a run record to a recall plan, with the real output of every command.
- `cargo doc --no-deps --open` builds the crate documentation from the rustdoc comments on every public item.
- [media/quickstart.svg](media/quickstart.svg) is the terminal capture at the top of the repository README. It was rendered from a real run of `./target/debug/badbatch stamp examples/run-record.txt` and `./target/debug/badbatch recall examples/stamp.txt examples/current-state.txt src/report.py` after `cargo build`. A seat test forbids Python files in the tree, so no renderer script is checked in.
- [CONTRACT.md](../CONTRACT.md) is the specification. It states the run record, stamp, and current state formats and every rule of the walk as obligations that can fail.
- [ROADMAP.md](../ROADMAP.md) records where judgment may enter the tool and where it may not.
- [examples/README.md](../examples/README.md) indexes the synthetic session and additional captured walks.
- [fixtures/](../fixtures/) and [fixtures-ranking/](../fixtures-ranking/) hold the recorded judgment fixtures the `--fixtures` option reads.
