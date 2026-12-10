//! Quickstart example demonstrating stamping, multi-start recall, and compensation planning.

use std::path::Path;

use badbatch::pytext::PyStr;
use badbatch::{
    FixturePlayer, build_plan_multi, build_stamp, parse_current_state, parse_run_record,
    recall_walk_multi,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let record_text = std::fs::read_to_string(root.join("examples/run-record.txt"))?;
    let state_text = std::fs::read_to_string(root.join("examples/current-state.txt"))?;

    let record = parse_run_record(
        &PyStr::from_str(&record_text),
        &PyStr::from_str("examples/run-record.txt"),
    )?;
    let stamp = build_stamp(&record);
    println!(
        "1. stamped {} ({} files, {} artifacts)",
        stamp.run,
        stamp.files.len(),
        stamp.artifacts.len()
    );

    let state = parse_current_state(
        &PyStr::from_str(&state_text),
        &PyStr::from_str("examples/current-state.txt"),
    )?;
    let starts = vec![PyStr::from_str("src/report.py")];
    let walk = recall_walk_multi(&stamp, &state, &starts, None)?;
    println!(
        "2. recall from src/report.py -> {} downstream artifacts",
        walk.len()
    );
    for entry in &walk {
        let chain: Vec<String> = entry.chain.iter().map(PyStr::to_display).collect();
        println!(
            "   - {} [{} | {}] chain {}",
            entry.path,
            entry.rev_class,
            entry.status,
            chain.join(" -> ")
        );
    }

    let plan = build_plan_multi(&stamp, &state, &starts, None)?;
    println!("3. review plan -> {} artifact plans ready", plan.len());

    let fixtures_dir = root.join("fixtures");
    let player = FixturePlayer::load(fixtures_dir.to_string_lossy().as_bytes())?;
    let report = badbatch::validate_fixtures_dir(fixtures_dir.to_string_lossy().as_bytes());
    println!(
        "4. offline fixture player verified ({})",
        if report.valid { "valid" } else { "invalid" }
    );
    let _ = player;

    Ok(())
}
