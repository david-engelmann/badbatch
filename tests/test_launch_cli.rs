//! Launch CLI tests for Wave 1 (BB-455 to BB-458): --version, --json,
//! validate, graph, and completions.

mod common;

use std::path::Path;

use common::{run_cli, test_dir, write};

fn example_root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

#[test]
fn version_flags_print_exact_version_and_exit_zero() {
    let dir = test_dir("launch-version");
    for flag in ["--version", "-V"] {
        let out = run_cli(&[flag], &dir);
        assert_eq!(out.code, 0, "flag {flag}: {}", out.stderr_text());
        assert_eq!(out.stdout_text(), "badbatch 0.2.0\n");
        assert_eq!(out.stderr_text(), "");
    }
}

#[test]
fn stamp_json_emits_structured_envelope_with_digests_and_parents() {
    let dir = test_dir("launch-stamp-json");
    let record = example_root().join("examples/run-record.txt");
    let out = run_cli(&["stamp", "--json", record.to_str().unwrap()], &dir);
    assert_eq!(out.code, 0, "{}", out.stderr_text());
    let val: serde_json::Value = serde_json::from_str(&out.stdout_text()).expect("valid json");
    assert_eq!(val["format"], "badbatch-stamp/1");
    assert_eq!(val["run"], "run-0013");
    assert_eq!(val["agent"], "writer-3");
    assert_eq!(val["prompt_hash"], "b41d90");
    assert_eq!(val["model"], "synth-writer-2");
    assert_eq!(val["files"].as_array().unwrap().len(), 4);
    assert_eq!(val["artifacts"].as_array().unwrap().len(), 5);
    assert_eq!(val["files"][1]["path"], "src/legacy.py");
    assert_eq!(val["files"][1]["action"], "deleted");
    assert!(val["files"][1]["digest"].is_null());
}

#[test]
fn recall_and_plan_json_support_fixtures_and_keep_f_prefix_for_fixtures() {
    let dir = test_dir("launch-recall-plan-json");
    let fixture_digest = "224f1d44070761b167ab1d338a429921d0c63f4c0bd177c2fed6ff800e29d3b0";
    let stamp_raw = std::fs::read_to_string(example_root().join("examples/stamp.txt"))
        .unwrap()
        .replace(
            "artifact build/report.html reversible 12c4808c74ebc0c7ea8139991a7e6b7deef13f0f058bc729212264057c5740f4",
            &format!("artifact build/report.html unclassed {fixture_digest}"),
        );
    let state_raw = std::fs::read_to_string(example_root().join("examples/current-state.txt"))
        .unwrap()
        .replace(
            "12c4808c74ebc0c7ea8139991a7e6b7deef13f0f058bc729212264057c5740f4",
            fixture_digest,
        );
    let stamp = write(&dir, "stamp.txt", &stamp_raw);
    let state = write(&dir, "current-state.txt", &state_raw);
    let fixtures = example_root().join("fixtures");

    let recall_out = run_cli(
        &[
            "recall",
            "--json",
            "--f",
            fixtures.to_str().unwrap(),
            stamp.to_str().unwrap(),
            state.to_str().unwrap(),
            "src/report.py",
        ],
        &dir,
    );
    assert_eq!(recall_out.code, 0, "{}", recall_out.stderr_text());
    let rval: serde_json::Value =
        serde_json::from_str(&recall_out.stdout_text()).expect("recall json");
    assert_eq!(rval["format"], "badbatch-recall/1");
    assert_eq!(rval["starts"], serde_json::json!(["src/report.py"]));
    let arts = rval["artifacts"].as_array().unwrap();
    assert_eq!(arts.len(), 3);
    assert_eq!(arts[0]["path"], "build/report.html");
    assert_eq!(arts[0]["class"], "reversible");
    assert_eq!(arts[0]["proposed"], true);
    assert_eq!(arts[0]["status"], "current");

    let plan_out = run_cli(
        &[
            "plan",
            stamp.to_str().unwrap(),
            state.to_str().unwrap(),
            "src/report.py",
            "--fixtures",
            fixtures.to_str().unwrap(),
            "--json",
        ],
        &dir,
    );
    assert_eq!(plan_out.code, 0, "{}", plan_out.stderr_text());
    let pval: serde_json::Value = serde_json::from_str(&plan_out.stdout_text()).expect("plan json");
    assert_eq!(pval["format"], "badbatch-plan/1");
    assert_eq!(
        pval["artifacts"][0]["compensations"][0]["candidate"],
        "rebuild-from-parents"
    );
    assert_eq!(pval["artifacts"][1]["compensations"], serde_json::json!([]));
}

#[test]
fn validate_accepts_valid_inputs_and_refuses_malformed_ones() {
    let dir = test_dir("launch-validate");
    for (kind, rel) in [
        ("record", "examples/run-record.txt"),
        ("stamp", "examples/stamp.txt"),
        ("state", "examples/current-state.txt"),
        ("fixtures", "fixtures"),
    ] {
        let path = example_root().join(rel);
        let text_out = run_cli(&["validate", kind, path.to_str().unwrap()], &dir);
        assert_eq!(text_out.code, 0, "{kind}: {}", text_out.stderr_text());
        assert!(
            text_out
                .stdout_text()
                .starts_with(&format!("valid {kind} ")),
            "{}",
            text_out.stdout_text()
        );
        let json_out = run_cli(&["validate", kind, path.to_str().unwrap(), "--json"], &dir);
        assert_eq!(json_out.code, 0, "{kind}: {}", json_out.stderr_text());
        let val: serde_json::Value =
            serde_json::from_str(&json_out.stdout_text()).expect("validate json");
        assert_eq!(val["format"], "badbatch-validate/1");
        assert_eq!(val["kind"], kind);
        assert_eq!(val["valid"], true);
    }

    let bad_record = write(&dir, "bad.txt", "run run-0001\nagent broken\n");
    let bad_out = run_cli(&["validate", "record", bad_record.to_str().unwrap()], &dir);
    assert_eq!(bad_out.code, 2);
    assert!(bad_out.stderr_text().starts_with("error: "));
    assert_eq!(bad_out.stdout_text(), "");

    let bad_json = run_cli(
        &["validate", "record", bad_record.to_str().unwrap(), "--json"],
        &dir,
    );
    assert_eq!(bad_json.code, 2);
    let bval: serde_json::Value = serde_json::from_str(&bad_json.stdout_text()).expect("bad json");
    assert_eq!(bval["valid"], false);
    assert!(bval["error"].as_str().unwrap().contains("malformed"));
}

#[test]
fn graph_emits_mermaid_dot_and_json_and_refuses_unknown_start() {
    let dir = test_dir("launch-graph");
    let stamp = example_root().join("examples/stamp.txt");
    let state = example_root().join("examples/current-state.txt");

    let mmd = run_cli(
        &[
            "graph",
            stamp.to_str().unwrap(),
            state.to_str().unwrap(),
            "src/report.py",
            "--format",
            "mermaid",
        ],
        &dir,
    );
    assert_eq!(mmd.code, 0, "{}", mmd.stderr_text());
    assert!(mmd.stdout_text().starts_with("flowchart LR\n"));
    assert!(mmd.stdout_text().contains("build/report.html"));
    assert!(mmd.stdout_text().contains("==>"));

    let dot = run_cli(
        &[
            "graph",
            stamp.to_str().unwrap(),
            state.to_str().unwrap(),
            "src/report.py",
            "--format",
            "dot",
        ],
        &dir,
    );
    assert_eq!(dot.code, 0, "{}", dot.stderr_text());
    assert!(dot.stdout_text().starts_with("digraph badbatch_recall {\n"));

    let jout = run_cli(
        &[
            "graph",
            stamp.to_str().unwrap(),
            state.to_str().unwrap(),
            "src/report.py",
            "src/data.csv",
            "--format",
            "json",
        ],
        &dir,
    );
    assert_eq!(jout.code, 0, "{}", jout.stderr_text());
    let gval: serde_json::Value = serde_json::from_str(&jout.stdout_text()).expect("graph json");
    assert_eq!(gval["format"], "badbatch-graph/1");
    assert_eq!(
        gval["starts"],
        serde_json::json!(["src/report.py", "src/data.csv"])
    );
    assert_eq!(gval["nodes"].as_array().unwrap().len(), 9);
    assert_eq!(gval["edges"].as_array().unwrap().len(), 5);

    let bad = run_cli(
        &[
            "graph",
            stamp.to_str().unwrap(),
            state.to_str().unwrap(),
            "src/missing.py",
        ],
        &dir,
    );
    assert_eq!(bad.code, 2);
    assert!(bad.stderr_text().contains("not a file entry in the stamp"));
}

#[test]
fn completions_emits_supported_shells_and_refuses_unknown_shell() {
    let dir = test_dir("launch-completions");
    for (shell, marker) in [
        ("bash", "complete -F _badbatch badbatch"),
        ("zsh", "#compdef badbatch"),
        ("fish", "complete -c badbatch"),
        ("powershell", "Register-ArgumentCompleter"),
    ] {
        let out = run_cli(&["completions", shell], &dir);
        assert_eq!(out.code, 0, "{shell}: {}", out.stderr_text());
        assert!(out.stdout_text().contains(marker), "{}", out.stdout_text());
    }
    let bad = run_cli(&["completions", "tcsh"], &dir);
    assert_eq!(bad.code, 2);
    assert!(bad.stderr_text().contains("unknown shell tcsh"));
}
