# Documentation

- [BRIEF.md](BRIEF.md) states the provenance problem, why a product-style recall walk matters, how the stages fit together, and measured outputs on the committed session.
- [GUIDE.md](GUIDE.md) walks the committed synthetic examples from a run record to a reviewed compensation plan with captured CLI output.
- [Operator Handbook](../book/src/README.md) provides the twelve-chapter reference compiled with `mdBook` alongside the live [Recall Graph Studio](../playground/web/index.html).
- [media/demo.gif](media/demo.gif) and [assets/hero-dark.svg](assets/hero-dark.svg) are rendered by [`tools/render_assets`](../tools/render_assets/Cargo.toml) directly from real `./target/debug/badbatch` runs and verified for byte determinism in CI.
- [CONTRACT.md](../CONTRACT.md) is the formal specification stating every record rule, sort order, trust bound, and CLI exit code.
- [ROADMAP.md](../ROADMAP.md) documents the boundary between deterministic provenance walks and bounded offline judgment fixtures.
- [examples/README.md](../examples/README.md) indexes the committed synthetic session and quickstart library examples.
- [fixtures/](../fixtures/) and [fixtures-ranking/](../fixtures-ranking/) hold the recorded synthetic judgment fixtures read by `--fixtures`.
- `cargo doc --no-deps --open` builds the full Rust API documentation from the crate docstrings.
