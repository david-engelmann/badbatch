//! WebAssembly Recall Graph Studio bindings and deterministic simulation harness for `badbatch`.

use std::collections::HashMap;

use badbatch::format_json::{
    json_object, json_pystr, json_str, plan_to_value, recall_to_value, stamp_to_value,
    to_json_string,
};
use badbatch::graph::{build_recall_graph, graph_to_value, render_mermaid};
use badbatch::judgment::{CONFIDENCE_THRESHOLD, FixturePlayer, JudgmentSource};
use badbatch::plan::{build_plan_multi, format_plan_multi};
use badbatch::pyjson::{Value, loads};
use badbatch::pytext::PyStr;
use badbatch::records::parse_run_record;
use badbatch::stamps::{build_stamp, format_stamp};
use badbatch::walk::{format_recall_multi, parse_current_state, recall_walk_multi};
use wasm_bindgen::prelude::*;

struct Preset {
    id: &'static str,
    title: &'static str,
    summary: &'static str,
    run_record: &'static str,
    current_state: &'static str,
    starts: &'static [&'static str],
    fixtures: &'static str,
}

const CANONICAL_RECORD: &str = "\
# Synthetic run record for Recall Graph Studio
run run-0013
agent writer-3
prompt-hash b41d90
model synth-writer-2

file src/report.py created
content
rows = load_rows()
report = build_report(rows)
print(report)
end

file src/data.csv modified
content
name,score
alpha,10
beta,20
end

file src/notes.txt created
content
draft notes for the report
end

file src/legacy.py deleted

artifact build/report.html derived-from src/report.py class reversible
content
<html><body>report</body></html>
end

artifact build/chart.png derived-from src/data.csv class reversible
content
PNG-SYNTHETIC-CHART
end

artifact docs/summary.md derived-from build/report.html class reversible-with-compensation
content
summary of the report
end

artifact exports/report.pdf derived-from docs/summary.md class irreversible
content
PDF-SYNTHETIC-REPORT
end

artifact dist/bundle.zip derived-from src/data.csv class irreversible
content
ZIP-SYNTHETIC-BUNDLE
end
";

const CANONICAL_STATE: &str = "\
file src/data.csv 2e0787a747c1ee8ffb27bb394ec06403d5ec0cb82bce31d88c163d7413c34fee
file src/notes.txt 246ab779f0af03540f7be8281a4c88ae9a3160724a92c55ca366b72af10032db
file src/report.py 132d06a4ef6d4c6d3be527e6c8cfeae8805cfe375b53c795bd4583371c2d6f08
file build/chart.png 10044d663a55194f831d6ec322b99bfe0ab6db053af58d3bc5db366bd76eff4f
file build/report.html 12c4808c74ebc0c7ea8139991a7e6b7deef13f0f058bc729212264057c5740f4
file dist/bundle.zip 41d4b860f08961637c13f18670cb5585d1be4f597f300c7274b39ee7d6eddc18
file exports/report.pdf 492731e3de3cdce6740a08859ff78756a4f4cc00ce16d5e829823bc4dcf5ee4f
";

const MULTI_START_RECORD: &str = "\
run run-0042
agent synthesis-2
prompt-hash a9c41f
model synth-planner-4

file src/alpha.py created
content
alpha = 1
end

file src/beta.py created
content
beta = 2
end

artifact out/shared.html derived-from src/alpha.py, src/beta.py class reversible
content
shared html output
end

artifact out/deep.md derived-from out/shared.html class reversible-with-compensation
content
summary from shared html
end

artifact out/ledger.csv derived-from src/beta.py, out/deep.md class irreversible
content
final ledger row
end
";

const MULTI_START_STATE: &str = "\
file src/alpha.py 89a4ab92e5f2e0b68036f8e61f8a6885627cc239a356d27a1ca40b29f626b2cc
file src/beta.py e48129f5a94536388805a3c673265cc0518fc5b4a7a8448f4511690e5ef0d1a1
file out/shared.html 848595cc77ac4972911fd82323eb894d608ad03ecb0906b232b37f6033a8b58b
file out/deep.md 304dce17c71bdc57c58b7bb83ae38a525668f76941d49d5628b7119013553e04
file out/ledger.csv cdea8205a1a8ff329252e550382a11a4c4dfeda91cc8d2f9fc464df7d13ff607
";

const UNCLASSED_RECORD: &str = "\
run run-0077
agent classifier-1
prompt-hash c0ffee
model synth-judge-1

file src/report.py created
content
print('hello')
end

artifact build/report.html derived-from src/report.py class unclassed
content
<html>report</html>
end

artifact docs/summary.md derived-from build/report.html class reversible-with-compensation
content
summary body
end
";

const UNCLASSED_STATE: &str = "\
file build/report.html 224f1d44070761b167ab1d338a429921d0c63f4c0bd177c2fed6ff800e29d3b0
file docs/summary.md 3c1ee8599caac980cb956a348c90187fd9275d2d260a905aa52c5f7f13c7a8db
";

const UNCLASSED_FIXTURES: &str = r#"[
  {
    "synthetic": true,
    "judgment_point": "classification",
    "request": {
      "artifact": "build/report.html",
      "digest": "224f1d44070761b167ab1d338a429921d0c63f4c0bd177c2fed6ff800e29d3b0",
      "parents": ["src/report.py"],
      "status": "current"
    },
    "response": {
      "kind": "choice",
      "choice": "reversible",
      "confidence": 0.72,
      "probabilities": {
        "reversible": 0.72,
        "reversible-with-compensation": 0.20,
        "irreversible": 0.08
      }
    }
  }
]"#;

const RANKED_RECORD: &str = "\
run run-0091
agent planner-2
prompt-hash d4a772
model synth-ranker-2

file src/base.py created
content
base = 1
end

artifact out/alpha.json derived-from src/base.py class reversible-with-compensation
content
alpha artifact
end

artifact out/beta.json derived-from out/alpha.json class irreversible
content
beta artifact
end
";

const RANKED_STATE: &str = "\
file out/alpha.json 6c85b3bd841507f0068026dfb8f71a522355a0b4cf127441fa2c83682f65bac5
";

const RANKED_FIXTURES: &str = r#"[
  {
    "synthetic": true,
    "judgment_point": "compensation-ranking",
    "request": {
      "artifact": "out/alpha.json",
      "candidate": "rebuild-from-parents",
      "chain": "src/base.py -> out/alpha.json",
      "class": "reversible-with-compensation",
      "status": "current"
    },
    "response": { "kind": "score", "score": 0.92, "confidence": 0.88 }
  },
  {
    "synthetic": true,
    "judgment_point": "compensation-ranking",
    "request": {
      "artifact": "out/alpha.json",
      "candidate": "remove-artifact",
      "chain": "src/base.py -> out/alpha.json",
      "class": "reversible-with-compensation",
      "status": "current"
    },
    "response": { "kind": "score", "score": 0.45, "confidence": 0.85 }
  },
  {
    "synthetic": true,
    "judgment_point": "compensation-ranking",
    "request": {
      "artifact": "out/alpha.json",
      "candidate": "quarantine-artifact",
      "chain": "src/base.py -> out/alpha.json",
      "class": "reversible-with-compensation",
      "status": "current"
    },
    "response": { "kind": "score", "score": 0.68, "confidence": 0.82 }
  }
]"#;

const CYCLE_RECORD: &str = "\
run run-0099
agent fault-probe
prompt-hash dead00
model synth-writer-2

file src/seed.py created
content
seed = 1
end

artifact out/a.txt derived-from out/b.txt class reversible
content
a
end

artifact out/b.txt derived-from out/a.txt class reversible
content
b
end
";

fn presets() -> Vec<Preset> {
    vec![
        Preset {
            id: "poisoned-report",
            title: "Poisoned Report Chain",
            summary: "Canonical 5-artifact run with reversible, compensation-required, missing, and irreversible outputs.",
            run_record: CANONICAL_RECORD,
            current_state: CANONICAL_STATE,
            starts: &["src/report.py"],
            fixtures: "[]",
        },
        Preset {
            id: "multi-start-batch",
            title: "Multi-Start Batch Overlap",
            summary: "Two poisoned files reaching a shared artifact. The earliest start owns the printed chain.",
            run_record: MULTI_START_RECORD,
            current_state: MULTI_START_STATE,
            starts: &["src/alpha.py", "src/beta.py"],
            fixtures: "[]",
        },
        Preset {
            id: "drifted-state-audit",
            title: "Drifted & Missing Audit",
            summary: "Shows drifted build/chart.png (mismatched digest) and missing docs/summary.md blocking rebuild.",
            run_record: CANONICAL_RECORD,
            current_state: CANONICAL_STATE,
            starts: &["src/data.csv"],
            fixtures: "[]",
        },
        Preset {
            id: "unclassed-confidence",
            title: "Unclassed + Confidence Bar",
            summary: "Fixture proposes reversible at confidence 0.72. Slide the threshold past 0.72 to trigger fail-closed refusal.",
            run_record: UNCLASSED_RECORD,
            current_state: UNCLASSED_STATE,
            starts: &["src/report.py"],
            fixtures: UNCLASSED_FIXTURES,
        },
        Preset {
            id: "ranked-compensations",
            title: "Ranked Compensation Plan",
            summary: "Offline ranking scores reorder candidates from highest restoration fidelity to lowest.",
            run_record: RANKED_RECORD,
            current_state: RANKED_STATE,
            starts: &["src/base.py"],
            fixtures: RANKED_FIXTURES,
        },
        Preset {
            id: "cycle-refusal-guard",
            title: "Cycle Refusal Guard",
            summary: "Iterative cycle check refuses a self-referential derivation graph before emitting any partial stamp.",
            run_record: CYCLE_RECORD,
            current_state: "",
            starts: &["src/seed.py"],
            fixtures: "[]",
        },
    ]
}

struct ThresholdSimulator<'a> {
    inner: &'a FixturePlayer,
    threshold: f64,
}

impl<'a> ThresholdSimulator<'a> {
    fn adjust(&self, resp: Option<Value>) -> Option<Value> {
        let resp = resp?;
        if (self.threshold - CONFIDENCE_THRESHOLD).abs() < 1e-9 {
            return Some(resp);
        }
        let Some(conf) = resp.get("confidence").and_then(Value::as_f64) else {
            return Some(resp);
        };
        if conf < self.threshold {
            return None;
        }
        if conf < CONFIDENCE_THRESHOLD {
            // In interactive threshold simulation below 0.60, promote confidence to 0.60
            // so the core engine trusts the answer under the simulated lower threshold.
            if let Value::Object(pairs) = resp {
                let updated = pairs
                    .into_iter()
                    .map(|(k, v)| {
                        if k == "confidence" {
                            (k, Value::Float(CONFIDENCE_THRESHOLD))
                        } else {
                            (k, v)
                        }
                    })
                    .collect();
                return Some(Value::Object(updated));
            }
        }
        Some(resp)
    }
}

impl<'a> JudgmentSource for ThresholdSimulator<'a> {
    fn judge(&self, request: &Value) -> Option<Value> {
        self.adjust(self.inner.judge(request))
    }

    fn judge_ranking(&self, request: &Value) -> Option<Value> {
        self.adjust(self.inner.judge_ranking(request))
    }
}

fn parse_starts(starts_json: &str) -> Result<Vec<PyStr>, String> {
    let val =
        loads(&PyStr::from_str(starts_json)).map_err(|_| "invalid starts JSON".to_string())?;
    let Value::Array(items) = val else {
        return Err("starts must be a JSON array".to_string());
    };
    let mut out = Vec::new();
    for item in items {
        let Some(s) = item.as_str() else {
            return Err("every start entry must be a string".to_string());
        };
        if !out.contains(s) {
            out.push(s.clone());
        }
    }
    Ok(out)
}

fn parse_fixtures(fixtures_json: &str) -> Result<(Option<FixturePlayer>, usize), String> {
    let trimmed = fixtures_json.trim();
    if trimmed.is_empty() || trimmed == "[]" {
        return Ok((None, 0));
    }
    let val =
        loads(&PyStr::from_str(trimmed)).map_err(|_| "fixtures must be valid JSON".to_string())?;
    let Value::Array(items) = val else {
        return Err("fixtures must be a JSON array".to_string());
    };
    if items.is_empty() {
        return Ok((None, 0));
    }
    let mut owned: Vec<(String, String)> = Vec::with_capacity(items.len());
    for (idx, item) in items.iter().enumerate() {
        let text = match item {
            Value::Str(s) => s.to_display(),
            Value::Object(_) => to_json_string(item, false),
            _ => return Err("each fixture entry must be a JSON object or string".to_string()),
        };
        owned.push((format!("fixture-{idx}.json"), text));
    }
    let borrowed: Vec<(&str, &str)> = owned
        .iter()
        .map(|(n, t)| (n.as_str(), t.as_str()))
        .collect();
    let count = borrowed.len();
    let player = FixturePlayer::from_json_pairs(&borrowed).map_err(|e| e.message().to_string())?;
    Ok((Some(player), count))
}

/// Return the crate version string.
#[wasm_bindgen]
pub fn version() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}

/// Return a JSON array of built-in studio preset summaries.
#[wasm_bindgen]
pub fn list_presets() -> String {
    let items = presets()
        .into_iter()
        .map(|p| {
            json_object(vec![
                ("id", json_str(p.id)),
                ("title", json_str(p.title)),
                ("summary", json_str(p.summary)),
            ])
        })
        .collect();
    to_json_string(&Value::Array(items), false)
}

/// Load full inputs for one preset ID.
#[wasm_bindgen]
pub fn load_preset(id: &str) -> String {
    let Some(p) = presets().into_iter().find(|p| p.id == id) else {
        return to_json_string(
            &json_object(vec![("error", json_str("unknown preset"))]),
            false,
        );
    };
    let starts = Value::Array(p.starts.iter().map(|s| json_str(s)).collect());
    to_json_string(
        &json_object(vec![
            ("id", json_str(p.id)),
            ("title", json_str(p.title)),
            ("summary", json_str(p.summary)),
            ("run_record", json_str(p.run_record)),
            ("current_state", json_str(p.current_state)),
            ("starts", starts),
            ("fixtures", json_str(p.fixtures)),
        ]),
        false,
    )
}

/// Evaluate a complete run-record + current-state + starts + fixtures scenario in WASM.
#[wasm_bindgen]
pub fn evaluate_scenario(
    run_record: &str,
    current_state: &str,
    starts_json: &str,
    fixtures_json: &str,
    threshold_override: f64,
) -> String {
    let threshold = if threshold_override.is_finite() {
        threshold_override.clamp(0.0, 1.0)
    } else {
        CONFIDENCE_THRESHOLD
    };

    let record = match parse_run_record(
        &PyStr::from_str(run_record),
        &PyStr::from_str("run-record.txt"),
    ) {
        Ok(r) => r,
        Err(err) => {
            return to_json_string(
                &json_object(vec![
                    ("ok", Value::Bool(false)),
                    ("stage", json_str("stamp")),
                    ("error", json_str(err.message())),
                ]),
                false,
            );
        }
    };
    let stamp = build_stamp(&record);
    let stamp_text = format_stamp(&stamp);
    let stamp_json = stamp_to_value(&stamp);

    let state = match parse_current_state(
        &PyStr::from_str(current_state),
        &PyStr::from_str("current-state.txt"),
    ) {
        Ok(s) => s,
        Err(err) => {
            return to_json_string(
                &json_object(vec![
                    ("ok", Value::Bool(false)),
                    ("stage", json_str("state")),
                    ("error", json_str(err.message())),
                    ("stamp_text", json_str(&stamp_text)),
                    ("stamp", stamp_json),
                ]),
                false,
            );
        }
    };

    let starts = match parse_starts(starts_json) {
        Ok(mut s) => {
            if s.is_empty() && !stamp.files.is_empty() {
                s.push(stamp.files[0].path.clone());
            }
            s
        }
        Err(msg) => {
            return to_json_string(
                &json_object(vec![
                    ("ok", Value::Bool(false)),
                    ("stage", json_str("starts")),
                    ("error", json_str(&msg)),
                    ("stamp_text", json_str(&stamp_text)),
                    ("stamp", stamp_json),
                ]),
                false,
            );
        }
    };

    for s in &starts {
        if !stamp.files.iter().any(|f| &f.path == s) {
            return to_json_string(
                &json_object(vec![
                    ("ok", Value::Bool(false)),
                    ("stage", json_str("starts")),
                    ("error", json_str(badbatch::start_refusal(s).message())),
                    ("stamp_text", json_str(&stamp_text)),
                    ("stamp", stamp_json),
                ]),
                false,
            );
        }
    }

    let (player, fixture_count) = match parse_fixtures(fixtures_json) {
        Ok(p) => p,
        Err(msg) => {
            return to_json_string(
                &json_object(vec![
                    ("ok", Value::Bool(false)),
                    ("stage", json_str("fixtures")),
                    ("error", json_str(&msg)),
                    ("stamp_text", json_str(&stamp_text)),
                    ("stamp", stamp_json),
                ]),
                false,
            );
        }
    };

    let sim = player.as_ref().map(|p| ThresholdSimulator {
        inner: p,
        threshold,
    });
    let source_ref = sim.as_ref().map(|s| s as &dyn JudgmentSource);

    let entries = match recall_walk_multi(&stamp, &state, &starts, source_ref) {
        Ok(e) => e,
        Err(err) => {
            let empty_graph = build_base_graph(&stamp, &state, &starts);
            return to_json_string(
                &json_object(vec![
                    ("ok", Value::Bool(false)),
                    ("stage", json_str("recall")),
                    ("error", json_str(err.message())),
                    ("stamp_text", json_str(&stamp_text)),
                    ("stamp", stamp_json),
                    ("graph", graph_to_value(&empty_graph)),
                    ("mermaid", json_str(&render_mermaid(&empty_graph))),
                ]),
                false,
            );
        }
    };

    let plan = match build_plan_multi(&stamp, &state, &starts, source_ref) {
        Ok(p) => p,
        Err(err) => {
            return to_json_string(
                &json_object(vec![
                    ("ok", Value::Bool(false)),
                    ("stage", json_str("plan")),
                    ("error", json_str(err.message())),
                    ("stamp_text", json_str(&stamp_text)),
                    ("stamp", stamp_json),
                ]),
                false,
            );
        }
    };

    let graph =
        build_recall_graph(&stamp, &state, &starts, source_ref).expect("recall already succeeded");
    let recall_text = format_recall_multi(&starts, &entries);
    let plan_text = format_plan_multi(&starts, &plan);
    let mermaid = render_mermaid(&graph);

    let file_digests: Vec<Value> = stamp
        .files
        .iter()
        .map(|f| {
            let cur = state.get(&f.path).map(PyStr::to_display);
            json_object(vec![
                ("path", json_pystr(&f.path)),
                ("action", json_pystr(&f.action)),
                ("digest", f.digest.as_ref().map_or(Value::Null, json_pystr)),
                (
                    "current_digest",
                    cur.as_deref().map_or(Value::Null, json_str),
                ),
            ])
        })
        .collect();

    to_json_string(
        &json_object(vec![
            ("ok", Value::Bool(true)),
            ("contract_threshold", Value::Float(CONFIDENCE_THRESHOLD)),
            ("simulated_threshold", Value::Float(threshold)),
            ("fixture_count", Value::Int(fixture_count.to_string())),
            ("stamp_text", json_str(&stamp_text)),
            ("recall_text", json_str(&recall_text)),
            ("plan_text", json_str(&plan_text)),
            ("mermaid", json_str(&mermaid)),
            ("stamp", stamp_json),
            ("recall", recall_to_value(&starts, &entries)),
            ("plan", plan_to_value(&starts, &plan)),
            ("graph", graph_to_value(&graph)),
            ("file_digests", Value::Array(file_digests)),
        ]),
        false,
    )
}

fn build_base_graph(
    stamp: &badbatch::stamps::Stamp,
    _state: &HashMap<PyStr, PyStr>,
    starts: &[PyStr],
) -> badbatch::graph::RecallGraph {
    let mut nodes = Vec::new();
    let mut id_by_path = HashMap::new();
    for f in &stamp.files {
        let p = f.path.to_display();
        let id = format!("n{}", nodes.len());
        let is_start = starts.contains(&f.path);
        id_by_path.insert(p.clone(), id.clone());
        nodes.push(badbatch::graph::GraphNode {
            id,
            path: p.clone(),
            kind: "file",
            rev_class: f.action.to_display(),
            proposed: false,
            status: if is_start {
                "start".to_string()
            } else {
                "file".to_string()
            },
            reached: is_start,
            is_start,
            owner_start: if is_start { Some(p) } else { None },
            chain: Vec::new(),
        });
    }
    for a in &stamp.artifacts {
        let p = a.path.to_display();
        let id = format!("n{}", nodes.len());
        id_by_path.insert(p.clone(), id.clone());
        nodes.push(badbatch::graph::GraphNode {
            id,
            path: p,
            kind: "artifact",
            rev_class: a.rev_class.to_display(),
            proposed: false,
            status: "refused".to_string(),
            reached: false,
            is_start: false,
            owner_start: None,
            chain: Vec::new(),
        });
    }
    let mut edges = Vec::new();
    for a in &stamp.artifacts {
        let to = a.path.to_display();
        let to_id = id_by_path[&to].clone();
        for parent in &a.parents {
            let from = parent.to_display();
            if let Some(from_id) = id_by_path.get(&from) {
                edges.push(badbatch::graph::GraphEdge {
                    from_id: from_id.clone(),
                    to_id: to_id.clone(),
                    from,
                    to: to.clone(),
                    on_chosen_chain: false,
                });
            }
        }
    }
    badbatch::graph::RecallGraph {
        starts: starts.iter().map(PyStr::to_display).collect(),
        nodes,
        edges,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn eval_preset(id: &str, threshold: f64) -> Value {
        let preset_json = load_preset(id);
        let p = loads(&PyStr::from_str(&preset_json)).unwrap();
        let record = p.get("run_record").unwrap().as_str().unwrap().to_display();
        let state = p
            .get("current_state")
            .unwrap()
            .as_str()
            .unwrap()
            .to_display();
        let starts = to_json_string(p.get("starts").unwrap(), false);
        let fixtures = p.get("fixtures").unwrap().as_str().unwrap().to_display();
        let raw = evaluate_scenario(&record, &state, &starts, &fixtures, threshold);
        loads(&PyStr::from_str(&raw)).unwrap()
    }

    #[test]
    fn all_six_presets_evaluate_as_expected() {
        let list_raw = list_presets();
        let Value::Array(list) = loads(&PyStr::from_str(&list_raw)).unwrap() else {
            panic!("expected preset array");
        };
        assert_eq!(list.len(), 6);

        let r1 = eval_preset("poisoned-report", 0.6);
        assert_eq!(r1.get("ok"), Some(&Value::Bool(true)), "r1={r1:?}");
        let Value::Array(arts) = r1.get("recall").unwrap().get("artifacts").unwrap() else {
            panic!("artifacts");
        };
        assert_eq!(arts.len(), 3);

        let r2 = eval_preset("multi-start-batch", 0.6);
        assert_eq!(r2.get("ok"), Some(&Value::Bool(true)), "r2={r2:?}");

        let r3 = eval_preset("drifted-state-audit", 0.6);
        assert_eq!(r3.get("ok"), Some(&Value::Bool(true)), "r3={r3:?}");
        assert!(
            r3.get("recall_text")
                .unwrap()
                .as_str()
                .unwrap()
                .to_display()
                .contains("drifted")
        );

        let r4_ok = eval_preset("unclassed-confidence", 0.6);
        assert_eq!(r4_ok.get("ok"), Some(&Value::Bool(true)), "r4_ok={r4_ok:?}");
        let r4_refused = eval_preset("unclassed-confidence", 0.85);
        assert_eq!(
            r4_refused.get("ok"),
            Some(&Value::Bool(false)),
            "r4_refused={r4_refused:?}"
        );
        assert_eq!(
            r4_refused
                .get("stage")
                .and_then(Value::as_str)
                .map(PyStr::to_display)
                .as_deref(),
            Some("recall")
        );

        let r5 = eval_preset("ranked-compensations", 0.6);
        assert_eq!(r5.get("ok"), Some(&Value::Bool(true)), "r5={r5:?}");
        assert!(
            r5.get("plan_text")
                .unwrap()
                .as_str()
                .unwrap()
                .to_display()
                .contains("score 0.92")
        );

        let r6 = eval_preset("cycle-refusal-guard", 0.6);
        assert_eq!(r6.get("ok"), Some(&Value::Bool(false)));
        assert_eq!(
            r6.get("stage")
                .and_then(Value::as_str)
                .map(PyStr::to_display)
                .as_deref(),
            Some("stamp")
        );
    }
}
