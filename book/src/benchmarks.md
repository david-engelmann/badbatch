# Benchmarks and Throughput

`badbatch` runs in microseconds on realistic agent sessions because the graph walk uses flat index vectors, iterative DFS/BFS loops, and canonical string comparisons without external serialization or runtime reflection.

## Measured release throughput

Captured via `cargo run --locked --release --example bench` on Apple Silicon (`arm64` macOS, single-threaded execution over synthetic session `run-0013`).

| Benchmark operation | Latency (`ns/op`) | Throughput (`ops/s`) |
| --- | --- | --- |
| `parse_run_record` (example session) | `52,647 ns/op` | `18,994 ops/s` |
| `build_stamp` (SHA-256 + sort) | `13,886 ns/op` | `72,014 ops/s` |
| `parse_stamp` (9 entries) | `51,984 ns/op` | `19,237 ops/s` |
| `recall_walk_multi` (single start) | `15,058 ns/op` | `66,409 ops/s` |
| `recall_walk_multi` (2 starts union) | `16,120 ns/op` | `62,035 ops/s` |
| `build_plan_multi` (single start) | `12,530 ns/op` | `79,809 ops/s` |
| `FixturePlayer::judge` (canonical lookup) | `2,774 ns/op` | `360,511 ops/s` |

## Run on your machine

Execute the committed benchmark harness directly in release mode to measure performance on your host CPU.

```sh
cargo run --locked --release --example bench
```

Notice that `examples/bench.rs` runs strictly in memory on synthetic records after initial setup, avoiding disk I/O jitter while exercising the exact parsers, hashers, walkers, and fixture lookup index used in production.
