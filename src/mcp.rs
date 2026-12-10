//! Zero-serde JSON-RPC 2.0 Model Context Protocol (MCP) stdio server
//! for `badbatch mcp`.
//!
//! Reads one JSON-RPC message per line from stdin (bounded at 1 MiB) and
//! writes compact RFC 8259 JSON responses on stdout using the crate's
//! own `pyjson` parser and formatter. All five tools are strictly read-only
//! and perform zero filesystem writes and zero network requests.

use std::io::{BufRead, Read, Write};

use crate::format_json::{
    json_object, json_str, plan_to_value, recall_to_value, stamp_to_value, to_json_string,
};
use crate::graph::{build_recall_graph, graph_to_value, render_dot, render_mermaid};
use crate::judgment::{FixturePlayer, JudgmentSource};
use crate::plan::build_plan_multi;
use crate::pyjson::{LoadsError, Value, loads};
use crate::pytext::PyStr;
use crate::records::parse_run_record;
use crate::stamps::{build_stamp, parse_stamp};
use crate::validate::{validate_record_text, validate_stamp_text, validate_state_text};
use crate::walk::{parse_current_state, recall_walk_multi};

/// Maximum bytes accepted for one JSON-RPC input line (1 MiB).
pub const MAX_MCP_LINE_BYTES: usize = 1024 * 1024;

const PARSE_ERROR: i64 = -32700;
const INVALID_REQUEST: i64 = -32600;
const METHOD_NOT_FOUND: i64 = -32601;
const INVALID_PARAMS: i64 = -32602;

const SUPPORTED_VERSIONS: [&str; 3] = ["2025-11-25", "2025-06-18", "2024-11-05"];
const DEFAULT_PROTOCOL_VERSION: &str = "2025-11-25";

fn error_response(id: Value, code: i64, message: &str) -> Value {
    json_object(vec![
        ("jsonrpc", json_str("2.0")),
        ("id", id),
        (
            "error",
            json_object(vec![
                ("code", Value::Int(code.to_string())),
                ("message", json_str(message)),
            ]),
        ),
    ])
}

fn ok_response(id: Value, result: Value) -> Value {
    json_object(vec![
        ("jsonrpc", json_str("2.0")),
        ("id", id),
        ("result", result),
    ])
}

fn valid_id(id: &Value) -> bool {
    match id {
        Value::Str(_) | Value::Int(_) => true,
        Value::Float(n) => n.is_finite(),
        _ => false,
    }
}

fn tool_result(structured: Value, is_error: bool) -> Value {
    let text = to_json_string(&structured, false);
    json_object(vec![
        (
            "content",
            Value::Array(vec![json_object(vec![
                ("type", json_str("text")),
                ("text", json_str(&text)),
            ])]),
        ),
        ("structuredContent", structured),
        ("isError", Value::Bool(is_error)),
    ])
}

fn tool_error(message: &str) -> Value {
    json_object(vec![
        (
            "content",
            Value::Array(vec![json_object(vec![
                ("type", json_str("text")),
                ("text", json_str(message)),
            ])]),
        ),
        ("isError", Value::Bool(true)),
    ])
}

fn tool_definitions() -> Value {
    let schema_obj = |props: Vec<(&str, Value)>, required: Vec<&str>| -> Value {
        json_object(vec![
            ("type", json_str("object")),
            ("properties", json_object(props)),
            (
                "required",
                Value::Array(required.into_iter().map(json_str).collect()),
            ),
            ("additionalProperties", Value::Bool(false)),
        ])
    };
    let str_prop = |desc: &str| -> Value {
        json_object(vec![
            ("type", json_str("string")),
            ("description", json_str(desc)),
        ])
    };
    let str_array_prop = |desc: &str| -> Value {
        json_object(vec![
            ("type", json_str("array")),
            ("items", json_object(vec![("type", json_str("string"))])),
            ("description", json_str(desc)),
        ])
    };
    let fixtures_prop = |desc: &str| -> Value {
        json_object(vec![
            ("type", json_str("array")),
            ("description", json_str(desc)),
        ])
    };
    let annotations = || -> Value {
        json_object(vec![
            ("readOnlyHint", Value::Bool(true)),
            ("destructiveHint", Value::Bool(false)),
            ("idempotentHint", Value::Bool(true)),
            ("openWorldHint", Value::Bool(false)),
        ])
    };

    Value::Array(vec![
        json_object(vec![
            ("name", json_str("badbatch_stamp")),
            (
                "description",
                json_str(
                    "Parse one recorded run record and emit its deterministic SHA-256 stamp without modifying any files.",
                ),
            ),
            (
                "inputSchema",
                schema_obj(
                    vec![
                        ("run_record", str_prop("Recorded run-record text")),
                        ("source", str_prop("Optional source label for diagnostics")),
                    ],
                    vec!["run_record"],
                ),
            ),
            ("annotations", annotations()),
        ]),
        json_object(vec![
            ("name", json_str("badbatch_recall")),
            (
                "description",
                json_str(
                    "Walk a stamp graph from one or more start files against a recorded current state and return downstream artifacts sorted by reversibility class.",
                ),
            ),
            (
                "inputSchema",
                schema_obj(
                    vec![
                        ("stamp", str_prop("Recorded stamp document text")),
                        (
                            "current_state",
                            str_prop("Recorded current-state digest list"),
                        ),
                        (
                            "starts",
                            str_array_prop("One or more stamped start file paths"),
                        ),
                        (
                            "fixtures",
                            fixtures_prop(
                                "Optional array of synthetic fixture JSON strings or objects",
                            ),
                        ),
                    ],
                    vec!["stamp", "current_state", "starts"],
                ),
            ),
            ("annotations", annotations()),
        ]),
        json_object(vec![
            ("name", json_str("badbatch_plan")),
            (
                "description",
                json_str(
                    "Build a human-reviewable compensation plan over a recall walk without executing or approving any recall action.",
                ),
            ),
            (
                "inputSchema",
                schema_obj(
                    vec![
                        ("stamp", str_prop("Recorded stamp document text")),
                        (
                            "current_state",
                            str_prop("Recorded current-state digest list"),
                        ),
                        (
                            "starts",
                            str_array_prop("One or more stamped start file paths"),
                        ),
                        (
                            "fixtures",
                            fixtures_prop(
                                "Optional array of synthetic fixture JSON strings or objects",
                            ),
                        ),
                    ],
                    vec!["stamp", "current_state", "starts"],
                ),
            ),
            ("annotations", annotations()),
        ]),
        json_object(vec![
            ("name", json_str("badbatch_validate")),
            (
                "description",
                json_str(
                    "Strictly validate a run record, stamp, current-state text, or fixture array and return summary counts.",
                ),
            ),
            (
                "inputSchema",
                schema_obj(
                    vec![
                        (
                            "kind",
                            json_object(vec![
                                ("type", json_str("string")),
                                (
                                    "enum",
                                    Value::Array(vec![
                                        json_str("record"),
                                        json_str("stamp"),
                                        json_str("state"),
                                        json_str("fixtures"),
                                    ]),
                                ),
                                ("description", json_str("Input document kind")),
                            ]),
                        ),
                        (
                            "content",
                            str_prop(
                                "Document text (or JSON array of fixtures when kind is fixtures)",
                            ),
                        ),
                        ("source", str_prop("Optional source label for diagnostics")),
                    ],
                    vec!["kind", "content"],
                ),
            ),
            ("annotations", annotations()),
        ]),
        json_object(vec![
            ("name", json_str("badbatch_graph")),
            (
                "description",
                json_str(
                    "Render a recall blast-radius DAG as Mermaid, Graphviz DOT, or structured JSON.",
                ),
            ),
            (
                "inputSchema",
                schema_obj(
                    vec![
                        ("stamp", str_prop("Recorded stamp document text")),
                        (
                            "current_state",
                            str_prop("Recorded current-state digest list"),
                        ),
                        (
                            "starts",
                            str_array_prop("One or more stamped start file paths"),
                        ),
                        (
                            "fixtures",
                            fixtures_prop(
                                "Optional array of synthetic fixture JSON strings or objects",
                            ),
                        ),
                        (
                            "format",
                            json_object(vec![
                                ("type", json_str("string")),
                                (
                                    "enum",
                                    Value::Array(vec![
                                        json_str("json"),
                                        json_str("mermaid"),
                                        json_str("dot"),
                                    ]),
                                ),
                                (
                                    "description",
                                    json_str("Output format (json, mermaid, or dot)"),
                                ),
                            ]),
                        ),
                    ],
                    vec!["stamp", "current_state", "starts"],
                ),
            ),
            ("annotations", annotations()),
        ]),
    ])
}

fn require_str(obj: &[(PyStr, Value)], key: &str) -> std::result::Result<String, (i64, String)> {
    let val = obj
        .iter()
        .find(|(k, _)| k == &key)
        .map(|(_, v)| v)
        .ok_or_else(|| (INVALID_PARAMS, format!("missing required argument {key}")))?;
    match val.as_str() {
        Some(s) => Ok(s.to_display()),
        None => Err((INVALID_PARAMS, format!("argument {key} must be a string"))),
    }
}

fn opt_str(
    obj: &[(PyStr, Value)],
    key: &str,
) -> std::result::Result<Option<String>, (i64, String)> {
    let Some((_, val)) = obj.iter().find(|(k, _)| k == &key) else {
        return Ok(None);
    };
    match val {
        Value::Null => Ok(None),
        Value::Str(s) => Ok(Some(s.to_display())),
        _ => Err((INVALID_PARAMS, format!("argument {key} must be a string"))),
    }
}

fn require_starts(obj: &[(PyStr, Value)]) -> std::result::Result<Vec<PyStr>, (i64, String)> {
    let val = obj
        .iter()
        .find(|(k, _)| k == &"starts")
        .map(|(_, v)| v)
        .ok_or_else(|| {
            (
                INVALID_PARAMS,
                "missing required argument starts".to_string(),
            )
        })?;
    let Value::Array(items) = val else {
        return Err((
            INVALID_PARAMS,
            "argument starts must be an array".to_string(),
        ));
    };
    if items.is_empty() {
        return Err((
            INVALID_PARAMS,
            "argument starts must name at least one file".to_string(),
        ));
    }
    let mut out = Vec::with_capacity(items.len());
    for item in items {
        let Some(s) = item.as_str() else {
            return Err((
                INVALID_PARAMS,
                "every element of starts must be a string".to_string(),
            ));
        };
        if !out.contains(s) {
            out.push(s.clone());
        }
    }
    Ok(out)
}

fn opt_fixtures(
    obj: &[(PyStr, Value)],
) -> std::result::Result<Option<FixturePlayer>, (i64, String)> {
    let Some((_, val)) = obj.iter().find(|(k, _)| k == &"fixtures") else {
        return Ok(None);
    };
    if matches!(val, Value::Null) {
        return Ok(None);
    }
    let Value::Array(items) = val else {
        return Err((
            INVALID_PARAMS,
            "argument fixtures must be an array".to_string(),
        ));
    };
    let mut owned: Vec<(String, String)> = Vec::with_capacity(items.len());
    for (idx, item) in items.iter().enumerate() {
        let name = format!("fixture-{idx}.json");
        let json_text = match item {
            Value::Str(s) => s.to_display(),
            Value::Object(_) => to_json_string(item, false),
            _ => {
                return Err((
                    INVALID_PARAMS,
                    "each fixture entry must be a JSON string or object".to_string(),
                ));
            }
        };
        owned.push((name, json_text));
    }
    let borrowed: Vec<(&str, &str)> = owned
        .iter()
        .map(|(n, t)| (n.as_str(), t.as_str()))
        .collect();
    match FixturePlayer::from_json_pairs(&borrowed) {
        Ok(player) => Ok(Some(player)),
        Err(err) => Err((INVALID_PARAMS, err.message().to_string())),
    }
}

fn call_tool(name: &str, args: &Value) -> std::result::Result<Value, (i64, String)> {
    let Value::Object(obj) = args else {
        return Err((
            INVALID_PARAMS,
            "tool arguments must be an object".to_string(),
        ));
    };
    match name {
        "badbatch_stamp" => {
            let run_record = require_str(obj, "run_record")?;
            let source = opt_str(obj, "source")?.unwrap_or_else(|| "run-record.txt".to_string());
            match parse_run_record(&PyStr::from_str(&run_record), &PyStr::from_str(&source)) {
                Ok(record) => Ok(tool_result(stamp_to_value(&build_stamp(&record)), false)),
                Err(err) => Ok(tool_error(err.message())),
            }
        }
        "badbatch_recall" => {
            let stamp_raw = require_str(obj, "stamp")?;
            let state_raw = require_str(obj, "current_state")?;
            let starts = require_starts(obj)?;
            let player = match opt_fixtures(obj) {
                Ok(p) => p,
                Err((_, msg)) => return Ok(tool_error(&msg)),
            };
            let stamp =
                match parse_stamp(&PyStr::from_str(&stamp_raw), &PyStr::from_str("stamp.txt")) {
                    Ok(s) => s,
                    Err(err) => return Ok(tool_error(err.message())),
                };
            let state = match parse_current_state(
                &PyStr::from_str(&state_raw),
                &PyStr::from_str("current-state.txt"),
            ) {
                Ok(st) => st,
                Err(err) => return Ok(tool_error(err.message())),
            };
            let source_ref = player.as_ref().map(|p| p as &dyn JudgmentSource);
            match recall_walk_multi(&stamp, &state, &starts, source_ref) {
                Ok(entries) => Ok(tool_result(recall_to_value(&starts, &entries), false)),
                Err(err) => Ok(tool_error(err.message())),
            }
        }
        "badbatch_plan" => {
            let stamp_raw = require_str(obj, "stamp")?;
            let state_raw = require_str(obj, "current_state")?;
            let starts = require_starts(obj)?;
            let player = match opt_fixtures(obj) {
                Ok(p) => p,
                Err((_, msg)) => return Ok(tool_error(&msg)),
            };
            let stamp =
                match parse_stamp(&PyStr::from_str(&stamp_raw), &PyStr::from_str("stamp.txt")) {
                    Ok(s) => s,
                    Err(err) => return Ok(tool_error(err.message())),
                };
            let state = match parse_current_state(
                &PyStr::from_str(&state_raw),
                &PyStr::from_str("current-state.txt"),
            ) {
                Ok(st) => st,
                Err(err) => return Ok(tool_error(err.message())),
            };
            let source_ref = player.as_ref().map(|p| p as &dyn JudgmentSource);
            match build_plan_multi(&stamp, &state, &starts, source_ref) {
                Ok(entries) => Ok(tool_result(plan_to_value(&starts, &entries), false)),
                Err(err) => Ok(tool_error(err.message())),
            }
        }
        "badbatch_validate" => {
            let kind = require_str(obj, "kind")?;
            let content = require_str(obj, "content")?;
            let source = opt_str(obj, "source")?.unwrap_or_else(|| format!("{kind}.txt"));
            let report = match kind.as_str() {
                "record" => {
                    validate_record_text(&PyStr::from_str(&content), &PyStr::from_str(&source))
                }
                "stamp" => {
                    validate_stamp_text(&PyStr::from_str(&content), &PyStr::from_str(&source))
                }
                "state" => {
                    validate_state_text(&PyStr::from_str(&content), &PyStr::from_str(&source))
                }
                "fixtures" => {
                    let parsed = match loads(&PyStr::from_str(&content)) {
                        Ok(Value::Array(items)) => items,
                        _ => {
                            return Ok(tool_error(
                                "fixtures content must be a JSON array of fixture objects or strings",
                            ));
                        }
                    };
                    let mut owned: Vec<(String, String)> = Vec::with_capacity(parsed.len());
                    for (idx, item) in parsed.iter().enumerate() {
                        let text = match item {
                            Value::Str(s) => s.to_display(),
                            Value::Object(_) => to_json_string(item, false),
                            _ => {
                                return Ok(tool_error(
                                    "each fixture item must be a JSON object or string",
                                ));
                            }
                        };
                        owned.push((format!("fixture-{idx}.json"), text));
                    }
                    let borrowed: Vec<(&str, &str)> = owned
                        .iter()
                        .map(|(n, t)| (n.as_str(), t.as_str()))
                        .collect();
                    match FixturePlayer::from_json_pairs(&borrowed) {
                        Ok(_) => {
                            return Ok(tool_result(
                                json_object(vec![
                                    ("format", json_str("badbatch-validate/1")),
                                    ("kind", json_str("fixtures")),
                                    ("source", json_str(&source)),
                                    ("valid", Value::Bool(true)),
                                    (
                                        "summary",
                                        json_object(vec![(
                                            "fixtures",
                                            Value::Int(owned.len().to_string()),
                                        )]),
                                    ),
                                ]),
                                false,
                            ));
                        }
                        Err(err) => return Ok(tool_error(err.message())),
                    }
                }
                other => {
                    return Ok(tool_error(&format!(
                        "unknown validate kind {other} (expected record, stamp, state, or fixtures)"
                    )));
                }
            };
            let is_err = !report.valid;
            Ok(tool_result(report.to_value(), is_err))
        }
        "badbatch_graph" => {
            let stamp_raw = require_str(obj, "stamp")?;
            let state_raw = require_str(obj, "current_state")?;
            let starts = require_starts(obj)?;
            let format = opt_str(obj, "format")?.unwrap_or_else(|| "json".to_string());
            let player = match opt_fixtures(obj) {
                Ok(p) => p,
                Err((_, msg)) => return Ok(tool_error(&msg)),
            };
            let stamp =
                match parse_stamp(&PyStr::from_str(&stamp_raw), &PyStr::from_str("stamp.txt")) {
                    Ok(s) => s,
                    Err(err) => return Ok(tool_error(err.message())),
                };
            let state = match parse_current_state(
                &PyStr::from_str(&state_raw),
                &PyStr::from_str("current-state.txt"),
            ) {
                Ok(st) => st,
                Err(err) => return Ok(tool_error(err.message())),
            };
            let source_ref = player.as_ref().map(|p| p as &dyn JudgmentSource);
            let graph = match build_recall_graph(&stamp, &state, &starts, source_ref) {
                Ok(g) => g,
                Err(err) => return Ok(tool_error(err.message())),
            };
            match format.as_str() {
                "json" => Ok(tool_result(graph_to_value(&graph), false)),
                "mermaid" => Ok(tool_result(
                    json_object(vec![
                        ("format", json_str("mermaid")),
                        ("diagram", json_str(&render_mermaid(&graph))),
                    ]),
                    false,
                )),
                "dot" => Ok(tool_result(
                    json_object(vec![
                        ("format", json_str("dot")),
                        ("diagram", json_str(&render_dot(&graph))),
                    ]),
                    false,
                )),
                other => Ok(tool_error(&format!(
                    "unknown graph format {other} (expected json, mermaid, or dot)"
                ))),
            }
        }
        _ => Err((METHOD_NOT_FOUND, format!("unknown tool {name}"))),
    }
}

/// Process a single line of MCP JSON-RPC 2.0 input and return an optional response [`Value`].
pub fn handle_mcp_line(raw: &[u8]) -> Option<Value> {
    let Ok(text) = std::str::from_utf8(raw) else {
        return Some(error_response(Value::Null, PARSE_ERROR, "Parse error"));
    };
    if text.trim().is_empty() {
        return None;
    }
    let message = match loads(&PyStr::from_str(text)) {
        Ok(val) => val,
        Err(LoadsError::Invalid | LoadsError::Uncaught(_)) => {
            return Some(error_response(Value::Null, PARSE_ERROR, "Parse error"));
        }
    };
    let Value::Object(_) = &message else {
        return Some(error_response(
            Value::Null,
            INVALID_REQUEST,
            "Invalid Request",
        ));
    };
    let id = message.get("id").cloned();
    let method = match (message.get("jsonrpc"), message.get("method")) {
        (Some(Value::Str(v)), Some(Value::Str(m))) if v == &"2.0" => m.to_display(),
        _ => {
            return Some(error_response(
                id.filter(valid_id).unwrap_or(Value::Null),
                INVALID_REQUEST,
                "Invalid Request",
            ));
        }
    };
    let req_id = id?;
    if !valid_id(&req_id) {
        return Some(error_response(
            Value::Null,
            INVALID_REQUEST,
            "Invalid Request",
        ));
    }

    match method.as_str() {
        "initialize" => {
            let requested = message
                .get("params")
                .and_then(|p| p.get("protocolVersion"))
                .and_then(Value::as_str)
                .map(PyStr::to_display)
                .unwrap_or_else(|| DEFAULT_PROTOCOL_VERSION.to_string());
            let version = if SUPPORTED_VERSIONS.contains(&requested.as_str()) {
                requested
            } else {
                DEFAULT_PROTOCOL_VERSION.to_string()
            };
            Some(ok_response(
                req_id,
                json_object(vec![
                    ("protocolVersion", json_str(&version)),
                    (
                        "capabilities",
                        json_object(vec![(
                            "tools",
                            json_object(vec![("listChanged", Value::Bool(false))]),
                        )]),
                    ),
                    (
                        "serverInfo",
                        json_object(vec![
                            ("name", json_str("badbatch")),
                            ("version", json_str(env!("CARGO_PKG_VERSION"))),
                        ]),
                    ),
                ]),
            ))
        }
        "ping" => Some(ok_response(req_id, json_object(vec![]))),
        "tools/list" => Some(ok_response(
            req_id,
            json_object(vec![("tools", tool_definitions())]),
        )),
        "tools/call" => {
            let Some(Value::Object(params)) = message.get("params") else {
                return Some(error_response(
                    req_id,
                    INVALID_PARAMS,
                    "tools/call requires params object",
                ));
            };
            let Some(tool_name) = params
                .iter()
                .find(|(k, _)| k == &"name")
                .and_then(|(_, v)| v.as_str())
            else {
                return Some(error_response(
                    req_id,
                    INVALID_PARAMS,
                    "tools/call requires string name",
                ));
            };
            let empty_args = json_object(vec![]);
            let arguments = params
                .iter()
                .find(|(k, _)| k == &"arguments")
                .map(|(_, v)| v)
                .unwrap_or(&empty_args);
            match call_tool(&tool_name.to_display(), arguments) {
                Ok(res) => Some(ok_response(req_id, res)),
                Err((code, msg)) => Some(error_response(req_id, code, &msg)),
            }
        }
        _ => Some(error_response(req_id, METHOD_NOT_FOUND, "Method not found")),
    }
}

fn read_bounded_line<R: BufRead>(reader: &mut R, limit: usize) -> std::io::Result<Option<Vec<u8>>> {
    let mut buf = Vec::new();
    let mut limited = reader.take((limit + 1) as u64);
    let read = limited.read_until(b'\n', &mut buf)?;
    if read == 0 {
        return Ok(None);
    }
    if buf.len() > limit && !buf.ends_with(b"\n") {
        loop {
            let available = reader.fill_buf()?;
            if available.is_empty() {
                break;
            }
            if let Some(pos) = available.iter().position(|b| *b == b'\n') {
                reader.consume(pos + 1);
                break;
            }
            let len = available.len();
            reader.consume(len);
        }
    }
    Ok(Some(buf))
}

/// Serve MCP JSON-RPC 2.0 requests from `reader` and write compact JSON lines to `writer`.
pub fn serve_stdio<R: BufRead, W: Write>(
    mut reader: R,
    mut writer: W,
) -> std::result::Result<i32, String> {
    while let Some(line) =
        read_bounded_line(&mut reader, MAX_MCP_LINE_BYTES).map_err(|e| e.to_string())?
    {
        if let Some(response) = handle_mcp_line(&line) {
            let encoded = to_json_string(&response, false);
            writer
                .write_all(encoded.as_bytes())
                .and_then(|()| writer.write_all(b"\n"))
                .and_then(|()| writer.flush())
                .map_err(|e| format!("stdout write failed: {e}"))?;
        }
    }
    Ok(0)
}

/// Format copy-ready MCP configuration for the requested client.
pub fn format_mcp_config(client: Option<&str>) -> std::result::Result<String, String> {
    let json_cfg = concat!(
        "{\n",
        "  \"mcpServers\": {\n",
        "    \"badbatch\": {\n",
        "      \"command\": \"badbatch\",\n",
        "      \"args\": [\"mcp\"]\n",
        "    }\n",
        "  }\n",
        "}\n"
    );
    let codex_toml = "[mcp_servers.badbatch]\ncommand = \"badbatch\"\nargs = [\"mcp\"]\n";
    let gemini_json = concat!(
        "{\n",
        "  \"mcpServers\": {\n",
        "    \"badbatch\": {\n",
        "      \"command\": \"badbatch\",\n",
        "      \"args\": [\"mcp\"]\n",
        "    }\n",
        "  }\n",
        "}\n"
    );
    match client {
        None | Some("claude-code") | Some("claude-desktop") | Some("cursor") => {
            Ok(json_cfg.to_string())
        }
        Some("gemini") => Ok(gemini_json.to_string()),
        Some("codex") => Ok(codex_toml.to_string()),
        Some(other) => Err(format!(
            "invalid choice: {other} (expected claude-code, claude-desktop, codex, cursor, or gemini)"
        )),
    }
}
