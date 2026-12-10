//! Structured JSON output formatting built on the crate's own JSON value model.
//!
//! All emitters stay free of external serialization crates so the library
//! dependency surface keeps its zero-serde invariant.

use crate::plan::PlanEntry;
use crate::pyjson::{Value, dumps_str};
use crate::pytext::{PyStr, py_float_repr};
use crate::stamps::Stamp;
use crate::walk::WalkEntry;

/// Convenience constructor for a JSON string value from a `&str`.
pub fn json_str(text: &str) -> Value {
    Value::Str(PyStr::from_str(text))
}

/// Convenience constructor for a JSON string value from a [`PyStr`].
pub fn json_pystr(text: &PyStr) -> Value {
    Value::Str(text.clone())
}

/// Convenience constructor for a JSON object from `(key, value)` pairs.
pub fn json_object(pairs: Vec<(&str, Value)>) -> Value {
    Value::Object(
        pairs
            .into_iter()
            .map(|(k, v)| (PyStr::from_str(k), v))
            .collect(),
    )
}

/// Serialize a [`Value`] to standard RFC 8259 JSON, compact or pretty-printed.
pub fn to_json_string(value: &Value, pretty: bool) -> String {
    let mut out = String::new();
    write_json(value, pretty, 0, &mut out);
    if pretty {
        out.push('\n');
    }
    out
}

fn write_indent(depth: usize, out: &mut String) {
    for _ in 0..depth {
        out.push_str("  ");
    }
}

fn write_json(value: &Value, pretty: bool, depth: usize, out: &mut String) {
    match value {
        Value::Null => out.push_str("null"),
        Value::Bool(true) => out.push_str("true"),
        Value::Bool(false) => out.push_str("false"),
        Value::Int(text) => out.push_str(text),
        Value::Float(number) => {
            if number.is_finite() {
                let normalized = if *number == 0.0 { 0.0 } else { *number };
                out.push_str(&py_float_repr(normalized));
            } else {
                out.push_str("null");
            }
        }
        Value::Str(text) => dumps_str(text, out),
        Value::Array(items) => {
            if items.is_empty() {
                out.push_str("[]");
                return;
            }
            out.push('[');
            for (index, item) in items.iter().enumerate() {
                if index > 0 {
                    out.push(',');
                }
                if pretty {
                    out.push('\n');
                    write_indent(depth + 1, out);
                }
                write_json(item, pretty, depth + 1, out);
            }
            if pretty {
                out.push('\n');
                write_indent(depth, out);
            }
            out.push(']');
        }
        Value::Object(pairs) => {
            if pairs.is_empty() {
                out.push_str("{}");
                return;
            }
            out.push('{');
            for (index, (key, item)) in pairs.iter().enumerate() {
                if index > 0 {
                    out.push(',');
                }
                if pretty {
                    out.push('\n');
                    write_indent(depth + 1, out);
                }
                dumps_str(key, out);
                out.push(':');
                if pretty {
                    out.push(' ');
                }
                write_json(item, pretty, depth + 1, out);
            }
            if pretty {
                out.push('\n');
                write_indent(depth, out);
            }
            out.push('}');
        }
    }
}

/// Convert a [`Stamp`] into a structured JSON [`Value`].
pub fn stamp_to_value(stamp: &Stamp) -> Value {
    let files = stamp
        .files
        .iter()
        .map(|entry| {
            let digest = match &entry.digest {
                Some(d) => json_pystr(d),
                None => Value::Null,
            };
            json_object(vec![
                ("path", json_pystr(&entry.path)),
                ("action", json_pystr(&entry.action)),
                ("digest", digest),
            ])
        })
        .collect();
    let artifacts = stamp
        .artifacts
        .iter()
        .map(|entry| {
            let parents = entry.parents.iter().map(json_pystr).collect();
            json_object(vec![
                ("path", json_pystr(&entry.path)),
                ("class", json_pystr(&entry.rev_class)),
                ("digest", json_pystr(&entry.digest)),
                ("derived_from", Value::Array(parents)),
            ])
        })
        .collect();
    json_object(vec![
        ("format", json_str("badbatch-stamp/1")),
        ("run", json_pystr(&stamp.run)),
        ("agent", json_pystr(&stamp.agent)),
        ("prompt_hash", json_pystr(&stamp.prompt_hash)),
        ("model", json_pystr(&stamp.model)),
        ("files", Value::Array(files)),
        ("artifacts", Value::Array(artifacts)),
    ])
}

/// Format a [`Stamp`] as pretty-printed JSON.
pub fn format_stamp_json(stamp: &Stamp) -> String {
    to_json_string(&stamp_to_value(stamp), true)
}

/// Convert a recall walk result into a structured JSON [`Value`].
pub fn recall_to_value(starts: &[PyStr], entries: &[WalkEntry]) -> Value {
    let start_values = starts.iter().map(json_pystr).collect();
    let artifact_values = entries
        .iter()
        .map(|entry| {
            let chain = entry.chain.iter().map(json_pystr).collect();
            json_object(vec![
                ("path", json_pystr(&entry.path)),
                ("class", json_pystr(&entry.rev_class)),
                ("proposed", Value::Bool(entry.proposed)),
                ("status", json_pystr(&entry.status)),
                ("chain", Value::Array(chain)),
            ])
        })
        .collect();
    json_object(vec![
        ("format", json_str("badbatch-recall/1")),
        ("starts", Value::Array(start_values)),
        ("artifacts", Value::Array(artifact_values)),
    ])
}

/// Format a recall walk result as pretty-printed JSON.
pub fn format_recall_json(starts: &[PyStr], entries: &[WalkEntry]) -> String {
    to_json_string(&recall_to_value(starts, entries), true)
}

/// Convert an execution plan into a structured JSON [`Value`].
pub fn plan_to_value(starts: &[PyStr], entries: &[PlanEntry]) -> Value {
    let start_values = starts.iter().map(json_pystr).collect();
    let artifact_values = entries
        .iter()
        .map(|entry| {
            let chain = entry.chain.iter().map(json_pystr).collect();
            let compensations = entry
                .compensations
                .iter()
                .map(|comp| {
                    let score = match comp.score {
                        Some(val) => Value::Float(if val == 0.0 { 0.0 } else { val }),
                        None => Value::Null,
                    };
                    json_object(vec![("candidate", json_str(&comp.name)), ("score", score)])
                })
                .collect();
            json_object(vec![
                ("path", json_pystr(&entry.path)),
                ("class", json_pystr(&entry.rev_class)),
                ("proposed", Value::Bool(entry.proposed)),
                ("status", json_pystr(&entry.status)),
                ("chain", Value::Array(chain)),
                ("compensations", Value::Array(compensations)),
            ])
        })
        .collect();
    json_object(vec![
        ("format", json_str("badbatch-plan/1")),
        ("starts", Value::Array(start_values)),
        ("artifacts", Value::Array(artifact_values)),
    ])
}

/// Format an execution plan as pretty-printed JSON.
pub fn format_plan_json(starts: &[PyStr], entries: &[PlanEntry]) -> String {
    to_json_string(&plan_to_value(starts, entries), true)
}
