# Zero-Server WebAssembly Studio

The [Recall Graph Studio](./playground/) compiles the exact `badbatch` Rust evaluation engine to `wasm32-unknown-unknown` via `wasm-bindgen`, running completely inside your browser tab with zero backend APIs and zero external CDN requests.

## Interactive capabilities

1. **Six built-in synthetic scenarios** covering poisoned single-start chains, multi-start batch overlap ownership, drifted and missing state audits, confidence-threshold refusal on `unclassed` artifacts, score-ranked compensations, and iterative cycle refusal guards.
2. **Clickable derivation DAG** where clicking any stamped source file node toggles it into or out of the active poisoned start set and updates shortest chains live.
3. **Live drift and threshold simulator** where sliding the confidence trust bar above `0.72` on `unclassed-confidence` triggers immediate fail-closed refusal right in the UI.
4. **Live editable inputs** across `Run Record`, `Current State`, and `Fixtures JSON` tabs, paired with tabbed `Recall`, `Plan`, `Stamp`, and `JSON` inspection panes.

## Building locally

Run `wasm-pack` against `playground/` and open the compiled output via any local static server.

```sh
wasm-pack build playground --target web --out-dir target/pkg --no-opt
```

Why keep `playground/` outside the root workspace. Keeping `playground/` isolated with `publish = false` and its own `Cargo.lock` preserves zero WebAssembly or serialization dependencies in the shipped CLI crate while letting both compile the same core provenance algorithms.
