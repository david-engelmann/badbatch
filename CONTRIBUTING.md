# Contributing to badbatch

Thank you for contributing to `badbatch`. Read [README.md](README.md), [CONTRACT.md](CONTRACT.md), and [AGENTS.md](AGENTS.md) before making changes so every pull request preserves the guarantees and conventions of the repository.

## Toolchain and prerequisites

Install Rust `1.91` or newer. Badbatch is a zero-Python repository, and tests enforce that no `.py` or `pyproject.toml` files exist anywhere in the tree and that no `serde` or `serde_json` dependency enters the shipped crate manifest.

## Contract-first workflow

Every behavioral or surface change follows a strict commit sequence on a dedicated branch targeting `main`.

1. **Contract** states falsifiable obligations in [CONTRACT.md](CONTRACT.md) before feature code is written.
2. **Build** implements the library, CLI, or documentation change that satisfies the stated obligation.
3. **Tests** adds discriminating unit or integration pins that fail when the claimed behavior is broken or negated.

Sign off every commit with a `Signed-off-by` trailer matching your Git author identity.

```sh
git commit -s -m "Build: concise summary of the change"
```

## Running the local gate

Every pull request must pass the full local gate with zero warnings before review.

```sh
cargo test --locked
cargo fmt --all --check
cargo clippy --locked --all-targets -- -D warnings
RUSTDOCFLAGS="-D warnings -D missing_docs" cargo doc --locked --no-deps
cargo deny check advisories bans licenses sources
```

## Copy, typography, and sanitization rules

- **Zero em or en dashes** across all tracked text, code, SVG, and YAML files (`U+2014` and `U+2013` are rejected by the setup suite).
- **Clean prose punctuation** in public Markdown and contract prose, with zero colons and zero semicolons in prose sentences outside fenced code blocks and inline code spans.
- **Strict sanitization** across code, tests, fixtures, examples, and documentation. Never include real traces, session transcripts, personal machine paths, or private operational details. Every fixture and example is synthetic.

## Reporting security vulnerabilities

Do not open public issues or pull requests for suspected security vulnerabilities. Follow the private disclosure instructions in [SECURITY.md](SECURITY.md) instead.
