# Documentation

- [GUIDE.md](GUIDE.md) walks the committed examples from a run record to a recall plan, with the real output of every command.
- `cargo doc --no-deps --open` builds the crate documentation from the rustdoc comments on every public item.
- [media/quickstart.svg](media/quickstart.svg) is the terminal capture at the top of the repository README. [media/render_quickstart.py](media/render_quickstart.py) renders it from a real run of the committed examples, so rerunning the script after `cargo build` keeps the image true to the binary.
- [CONTRACT.md](../CONTRACT.md) is the specification. It states the run record, stamp, and current state formats and every rule of the walk as obligations that can fail.
- [ROADMAP.md](../ROADMAP.md) records where judgment may enter the tool and where it may not.
- [examples/](../examples/) holds the synthetic run record, its stamp, a current state, and the recall and plan they produce.
- [fixtures/](../fixtures/) and [fixtures-ranking/](../fixtures-ranking/) hold the recorded judgment fixtures the `--fixtures` option reads.
