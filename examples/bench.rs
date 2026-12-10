//! Deterministic microbenchmark harness for badbatch.
//!
//! Measures run-record parsing, stamp building, stamp parsing,
//! single-start and multi-start recall walks, execution plan building,
//! and offline fixture lookup throughput with zero external dependencies.

use std::path::Path;
use std::time::Instant;

use badbatch::judgment::{FixturePlayer, JudgmentSource};
use badbatch::pytext::PyStr;
use badbatch::{
    build_plan_multi, build_stamp, parse_current_state, parse_run_record, parse_stamp,
    recall_walk_multi,
};

fn run_bench_loop<F: FnMut()>(name: &str, iters: u64, mut f: F) {
    for _ in 0..500 {
        f();
    }
    let start = Instant::now();
    for _ in 0..iters {
        f();
    }
    let elapsed = start.elapsed();
    let secs = elapsed.as_secs_f64();
    let ns_per_op = (elapsed.as_nanos() as f64) / (iters as f64);
    let ops_per_sec = (iters as f64) / secs;
    println!("{name}: {iters} iters in {secs:.3}s ({ns_per_op:.0} ns/op, {ops_per_sec:.0} ops/s)");
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let record_raw = std::fs::read_to_string(root.join("examples/run-record.txt"))?;
    let stamp_raw = std::fs::read_to_string(root.join("examples/stamp.txt"))?;
    let state_raw = std::fs::read_to_string(root.join("examples/current-state.txt"))?;

    let record_text = PyStr::from_str(&record_raw);
    let record_src = PyStr::from_str("examples/run-record.txt");
    let stamp_text = PyStr::from_str(&stamp_raw);
    let stamp_src = PyStr::from_str("examples/stamp.txt");
    let state_text = PyStr::from_str(&state_raw);
    let state_src = PyStr::from_str("examples/current-state.txt");

    let record = parse_run_record(&record_text, &record_src)?;
    let stamp = parse_stamp(&stamp_text, &stamp_src)?;
    let state = parse_current_state(&state_text, &state_src)?;
    let single_start = vec![PyStr::from_str("src/report.py")];
    let multi_starts = vec![
        PyStr::from_str("src/report.py"),
        PyStr::from_str("src/data.csv"),
    ];

    let fixtures_dir = root.join("fixtures");
    let player = FixturePlayer::load(fixtures_dir.to_string_lossy().as_bytes())?;
    let unclassed_stamp_raw = stamp_raw.replace(
        "artifact build/report.html reversible",
        "artifact build/report.html unclassed",
    );
    let unclassed_stamp = parse_stamp(&PyStr::from_str(&unclassed_stamp_raw), &stamp_src)?;
    let unclassed_req = badbatch::classification_request(&unclassed_stamp.artifacts[1], "current");

    run_bench_loop("parse_run_record (example session)", 20_000, || {
        let parsed = parse_run_record(&record_text, &record_src).unwrap();
        std::hint::black_box(parsed);
    });
    run_bench_loop("build_stamp (SHA-256 + sort)", 10_000, || {
        let built = build_stamp(&record);
        std::hint::black_box(built);
    });
    run_bench_loop("parse_stamp (9 entries)", 20_000, || {
        let parsed = parse_stamp(&stamp_text, &stamp_src).unwrap();
        std::hint::black_box(parsed);
    });
    run_bench_loop("recall_walk_multi (single start)", 50_000, || {
        let entries = recall_walk_multi(&stamp, &state, &single_start, None).unwrap();
        std::hint::black_box(entries);
    });
    run_bench_loop("recall_walk_multi (2 starts union)", 50_000, || {
        let entries = recall_walk_multi(&stamp, &state, &multi_starts, None).unwrap();
        std::hint::black_box(entries);
    });
    run_bench_loop("build_plan_multi (single start)", 50_000, || {
        let plan = build_plan_multi(&stamp, &state, &single_start, None).unwrap();
        std::hint::black_box(plan);
    });
    run_bench_loop("FixturePlayer::judge (canonical lookup)", 50_000, || {
        let ans = player.judge(&unclassed_req);
        std::hint::black_box(ans);
    });

    Ok(())
}
