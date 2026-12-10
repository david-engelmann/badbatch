//! Dry-run validation helpers for run records, stamps, current states, and fixtures.

use crate::format_json::{json_object, json_pystr, json_str, to_json_string};
#[cfg(not(target_arch = "wasm32"))]
use crate::judgment::{JUDGMENT_POINT, RANKING_POINT, load_fixture_file};
#[cfg(not(target_arch = "wasm32"))]
use crate::paths::{os_str_to_bytes, os_string_from_bytes, py_path_folded};
use crate::pyjson::Value;
use crate::pytext::PyStr;
use crate::records::{UNCLASSED, parse_run_record};
use crate::stamps::parse_stamp;
use crate::walk::parse_current_state;

/// The four input document kinds that `validate` checks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ValidateKind {
    /// A recorded run record.
    Record,
    /// A stamped graph document.
    Stamp,
    /// A recorded current-state digest list.
    State,
    /// A recorded judgment fixture directory.
    Fixtures,
}

impl ValidateKind {
    /// Wire name for this validation kind.
    pub fn as_str(self) -> &'static str {
        match self {
            ValidateKind::Record => "record",
            ValidateKind::Stamp => "stamp",
            ValidateKind::State => "state",
            ValidateKind::Fixtures => "fixtures",
        }
    }
}

/// The structured result of validating one recorded input.
#[derive(Clone, Debug, PartialEq)]
pub struct ValidationReport {
    /// Document kind (`record`, `stamp`, `state`, or `fixtures`).
    pub kind: &'static str,
    /// Source name or path.
    pub source: String,
    /// Whether validation succeeded.
    pub valid: bool,
    /// Summary fields populated when valid.
    pub summary: Vec<(&'static str, Value)>,
    /// Failure reason when invalid.
    pub error: Option<String>,
}

impl ValidationReport {
    /// Convert this report to a JSON [`Value`].
    pub fn to_value(&self) -> Value {
        let mut pairs = vec![
            ("format", json_str("badbatch-validate/1")),
            ("kind", json_str(self.kind)),
            ("source", json_str(&self.source)),
            ("valid", Value::Bool(self.valid)),
        ];
        if self.valid {
            let summary_obj = json_object(self.summary.clone());
            pairs.push(("summary", summary_obj));
        } else {
            pairs.push((
                "error",
                match &self.error {
                    Some(msg) => json_str(msg),
                    None => Value::Null,
                },
            ));
        }
        json_object(pairs)
    }

    /// Format this report as human-readable text.
    pub fn format_text(&self) -> String {
        if !self.valid {
            let msg = self.error.as_deref().unwrap_or("validation failed");
            return format!("invalid {} {}\nerror: {}\n", self.kind, self.source, msg);
        }
        let mut lines = vec![format!("valid {} {}", self.kind, self.source)];
        for (key, value) in &self.summary {
            let rendered = match value {
                Value::Int(text) => text.clone(),
                Value::Str(text) => text.to_display(),
                Value::Bool(flag) => flag.to_string(),
                _ => to_json_string(value, false),
            };
            lines.push(format!("{key} {rendered}"));
        }
        lines.push(String::new());
        lines.join("\n")
    }

    /// Format this report as pretty-printed JSON.
    pub fn format_json(&self) -> String {
        to_json_string(&self.to_value(), true)
    }
}

/// Validate a run record text in memory.
pub fn validate_record_text(text: &PyStr, source: &PyStr) -> ValidationReport {
    match parse_run_record(text, source) {
        Ok(record) => {
            let unclassed = record
                .artifacts
                .iter()
                .filter(|art| art.rev_class == UNCLASSED)
                .count();
            ValidationReport {
                kind: ValidateKind::Record.as_str(),
                source: source.to_display(),
                valid: true,
                summary: vec![
                    ("run", json_pystr(&record.run)),
                    ("agent", json_pystr(&record.agent)),
                    ("prompt_hash", json_pystr(&record.prompt_hash)),
                    ("model", json_pystr(&record.model)),
                    ("files", Value::Int(record.files.len().to_string())),
                    ("artifacts", Value::Int(record.artifacts.len().to_string())),
                    ("unclassed_artifacts", Value::Int(unclassed.to_string())),
                ],
                error: None,
            }
        }
        Err(err) => ValidationReport {
            kind: ValidateKind::Record.as_str(),
            source: source.to_display(),
            valid: false,
            summary: Vec::new(),
            error: Some(err.message().to_string()),
        },
    }
}

/// Validate a stamp document text in memory.
pub fn validate_stamp_text(text: &PyStr, source: &PyStr) -> ValidationReport {
    match parse_stamp(text, source) {
        Ok(stamp) => {
            let unclassed = stamp
                .artifacts
                .iter()
                .filter(|art| art.rev_class == UNCLASSED)
                .count();
            ValidationReport {
                kind: ValidateKind::Stamp.as_str(),
                source: source.to_display(),
                valid: true,
                summary: vec![
                    ("run", json_pystr(&stamp.run)),
                    ("agent", json_pystr(&stamp.agent)),
                    ("prompt_hash", json_pystr(&stamp.prompt_hash)),
                    ("model", json_pystr(&stamp.model)),
                    ("files", Value::Int(stamp.files.len().to_string())),
                    ("artifacts", Value::Int(stamp.artifacts.len().to_string())),
                    ("unclassed_artifacts", Value::Int(unclassed.to_string())),
                ],
                error: None,
            }
        }
        Err(err) => ValidationReport {
            kind: ValidateKind::Stamp.as_str(),
            source: source.to_display(),
            valid: false,
            summary: Vec::new(),
            error: Some(err.message().to_string()),
        },
    }
}

/// Validate a current-state document text in memory.
pub fn validate_state_text(text: &PyStr, source: &PyStr) -> ValidationReport {
    match parse_current_state(text, source) {
        Ok(state) => ValidationReport {
            kind: ValidateKind::State.as_str(),
            source: source.to_display(),
            valid: true,
            summary: vec![("paths", Value::Int(state.len().to_string()))],
            error: None,
        },
        Err(err) => ValidationReport {
            kind: ValidateKind::State.as_str(),
            source: source.to_display(),
            valid: false,
            summary: Vec::new(),
            error: Some(err.message().to_string()),
        },
    }
}

/// Validate a directory of recorded judgment fixtures.
#[cfg(not(target_arch = "wasm32"))]
pub fn validate_fixtures_dir(directory_bytes: &[u8]) -> ValidationReport {
    let source = PyStr::from_surrogateescape(directory_bytes).to_display();
    let folded = py_path_folded(directory_bytes);
    let dir_os = os_string_from_bytes(&folded);
    let directory = std::path::Path::new(&dir_os);
    if !directory.is_dir() {
        return ValidationReport {
            kind: ValidateKind::Fixtures.as_str(),
            source: source.clone(),
            valid: false,
            summary: Vec::new(),
            error: Some(format!("fixtures directory cannot be read, {source}")),
        };
    }
    let mut names: Vec<Vec<u8>> = Vec::new();
    if let Ok(entries) = std::fs::read_dir(directory) {
        for entry in entries.flatten() {
            let name_bytes = os_str_to_bytes(&entry.file_name());
            if name_bytes.ends_with(b".json") {
                names.push(name_bytes);
            }
        }
    }
    names.sort_by(|left, right| {
        PyStr::from_surrogateescape(left).cmp(&PyStr::from_surrogateescape(right))
    });
    let mut classification_count = 0usize;
    let mut ranking_count = 0usize;
    let mut seen_keys = std::collections::HashSet::new();
    for name_bytes in &names {
        let mut joined = directory_bytes.to_vec();
        if !joined.is_empty() {
            joined.push(b'/');
        }
        joined.extend_from_slice(name_bytes);
        let name = PyStr::from_surrogateescape(name_bytes);
        let pair = match load_fixture_file(&joined, &name) {
            Ok(pair) => pair,
            Err(err) => {
                return ValidationReport {
                    kind: ValidateKind::Fixtures.as_str(),
                    source,
                    valid: false,
                    summary: Vec::new(),
                    error: Some(err.message().to_string()),
                };
            }
        };
        let point = pair
            .get("judgment_point")
            .and_then(|val| val.as_str())
            .map(PyStr::to_display)
            .unwrap_or_default();
        if point == JUDGMENT_POINT {
            classification_count += 1;
        } else if point == RANKING_POINT {
            ranking_count += 1;
        }
        let key =
            crate::judgment::request_key(pair.get("request").expect("validated request"), &point);
        if !seen_keys.insert(key) {
            return ValidationReport {
                kind: ValidateKind::Fixtures.as_str(),
                source,
                valid: false,
                summary: Vec::new(),
                error: Some(format!(
                    "fixture {name} records a request another fixture already records"
                )),
            };
        }
    }
    ValidationReport {
        kind: ValidateKind::Fixtures.as_str(),
        source,
        valid: true,
        summary: vec![
            ("fixtures", Value::Int(names.len().to_string())),
            (
                "classification_fixtures",
                Value::Int(classification_count.to_string()),
            ),
            ("ranking_fixtures", Value::Int(ranking_count.to_string())),
        ],
        error: None,
    }
}
