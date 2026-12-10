//! Tests for Wave 2 (BB-459 and BB-460): read-only MCP stdio server,
//! `mcp-config`, and multi-client AI plugin bundle manifests.

mod common;

use std::io::{BufReader, Cursor, Write};
use std::path::Path;
use std::process::{Command, Stdio};

use badbatch::mcp::{handle_mcp_line, serve_stdio};
use common::{run_cli, test_dir};

fn repo_root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

fn call_json_line(payload: serde_json::Value) -> serde_json::Value {
    let line = format!("{payload}\n");
    let resp = handle_mcp_line(line.as_bytes()).expect("expected response");
    let serialized = badbatch::format_json::to_json_string(&resp, false);
    serde_json::from_str(&serialized).expect("valid json response")
}

#[test]
fn mcp_initialize_ping_notification_and_tools_list() {
    let init = call_json_line(serde_json::json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "initialize",
        "params": { "protocolVersion": "2024-11-05" }
    }));
    assert_eq!(init["jsonrpc"], "2.0");
    assert_eq!(init["id"], 1);
    assert_eq!(init["result"]["protocolVersion"], "2024-11-05");
    assert_eq!(init["result"]["serverInfo"]["name"], "badbatch");
    assert_eq!(init["result"]["serverInfo"]["version"], "0.2.0");
    assert_eq!(
        init["result"]["capabilities"]["tools"]["listChanged"],
        false
    );

    let notif = handle_mcp_line(br#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#);
    assert!(notif.is_none(), "notification must produce no response");

    let ping = call_json_line(serde_json::json!({
        "jsonrpc": "2.0",
        "id": "p-1",
        "method": "ping"
    }));
    assert_eq!(ping["id"], "p-1");
    assert_eq!(ping["result"], serde_json::json!({}));

    let list = call_json_line(serde_json::json!({
        "jsonrpc": "2.0",
        "id": 2,
        "method": "tools/list"
    }));
    let tools = list["result"]["tools"].as_array().unwrap();
    assert_eq!(tools.len(), 5);
    let names: Vec<&str> = tools.iter().map(|t| t["name"].as_str().unwrap()).collect();
    assert_eq!(
        names,
        [
            "badbatch_stamp",
            "badbatch_recall",
            "badbatch_plan",
            "badbatch_validate",
            "badbatch_graph",
        ]
    );
    for tool in tools {
        assert_eq!(tool["annotations"]["readOnlyHint"], true);
        assert_eq!(tool["annotations"]["destructiveHint"], false);
        assert_eq!(tool["annotations"]["idempotentHint"], true);
        assert_eq!(tool["annotations"]["openWorldHint"], false);
    }
}

#[test]
fn mcp_calls_all_five_tools_and_handles_errors_cleanly() {
    let record = std::fs::read_to_string(repo_root().join("examples/run-record.txt")).unwrap();
    let stamp = std::fs::read_to_string(repo_root().join("examples/stamp.txt")).unwrap();
    let state = std::fs::read_to_string(repo_root().join("examples/current-state.txt")).unwrap();
    let fx = std::fs::read_to_string(
        repo_root().join("fixtures/classification-report-html-reversible.json"),
    )
    .unwrap();

    // 1. badbatch_stamp
    let stamped = call_json_line(serde_json::json!({
        "jsonrpc": "2.0",
        "id": 10,
        "method": "tools/call",
        "params": {
            "name": "badbatch_stamp",
            "arguments": { "run_record": record }
        }
    }));
    assert_eq!(stamped["result"]["isError"], false);
    assert_eq!(stamped["result"]["structuredContent"]["run"], "run-0013");

    // 2. badbatch_recall with in-memory fixtures
    let unclassed_stamp = stamp.replace(
        "artifact build/report.html reversible 12c4808c74ebc0c7ea8139991a7e6b7deef13f0f058bc729212264057c5740f4",
        "artifact build/report.html unclassed 224f1d44070761b167ab1d338a429921d0c63f4c0bd177c2fed6ff800e29d3b0",
    );
    let unclassed_state = state.replace(
        "12c4808c74ebc0c7ea8139991a7e6b7deef13f0f058bc729212264057c5740f4",
        "224f1d44070761b167ab1d338a429921d0c63f4c0bd177c2fed6ff800e29d3b0",
    );
    let recall = call_json_line(serde_json::json!({
        "jsonrpc": "2.0",
        "id": 11,
        "method": "tools/call",
        "params": {
            "name": "badbatch_recall",
            "arguments": {
                "stamp": unclassed_stamp,
                "current_state": unclassed_state,
                "starts": ["src/report.py"],
                "fixtures": [fx]
            }
        }
    }));
    assert_eq!(recall["result"]["isError"], false);
    assert_eq!(
        recall["result"]["structuredContent"]["artifacts"][0]["proposed"],
        true
    );

    // 3. badbatch_plan
    let plan = call_json_line(serde_json::json!({
        "jsonrpc": "2.0",
        "id": 12,
        "method": "tools/call",
        "params": {
            "name": "badbatch_plan",
            "arguments": {
                "stamp": stamp,
                "current_state": state,
                "starts": ["src/report.py"]
            }
        }
    }));
    assert_eq!(plan["result"]["isError"], false);
    assert_eq!(
        plan["result"]["structuredContent"]["artifacts"]
            .as_array()
            .unwrap()
            .len(),
        3
    );

    // 4. badbatch_validate
    let val = call_json_line(serde_json::json!({
        "jsonrpc": "2.0",
        "id": 13,
        "method": "tools/call",
        "params": {
            "name": "badbatch_validate",
            "arguments": {
                "kind": "stamp",
                "content": stamp
            }
        }
    }));
    assert_eq!(val["result"]["isError"], false);
    assert_eq!(val["result"]["structuredContent"]["valid"], true);

    // 5. badbatch_graph (mermaid)
    let graph = call_json_line(serde_json::json!({
        "jsonrpc": "2.0",
        "id": 14,
        "method": "tools/call",
        "params": {
            "name": "badbatch_graph",
            "arguments": {
                "stamp": stamp,
                "current_state": state,
                "starts": ["src/report.py"],
                "format": "mermaid"
            }
        }
    }));
    assert_eq!(graph["result"]["isError"], false);
    assert!(
        graph["result"]["structuredContent"]["diagram"]
            .as_str()
            .unwrap()
            .starts_with("flowchart LR\n")
    );

    // Error paths
    let bad_record = call_json_line(serde_json::json!({
        "jsonrpc": "2.0",
        "id": 15,
        "method": "tools/call",
        "params": {
            "name": "badbatch_stamp",
            "arguments": { "run_record": "run only\n" }
        }
    }));
    assert_eq!(bad_record["result"]["isError"], true);

    let unknown_tool = call_json_line(serde_json::json!({
        "jsonrpc": "2.0",
        "id": 16,
        "method": "tools/call",
        "params": {
            "name": "nonexistent",
            "arguments": {}
        }
    }));
    assert_eq!(unknown_tool["error"]["code"], -32601);

    let parse_err = handle_mcp_line(b"{broken json\n").unwrap();
    let parsed: serde_json::Value =
        serde_json::from_str(&badbatch::format_json::to_json_string(&parse_err, false)).unwrap();
    assert_eq!(parsed["error"]["code"], -32700);
}

#[test]
fn mcp_stdio_binary_round_trip_and_serve_stdio() {
    let input = concat!(
        "{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"initialize\",\"params\":{\"protocolVersion\":\"2025-11-25\"}}\n",
        "{\"jsonrpc\":\"2.0\",\"method\":\"notifications/initialized\"}\n",
        "{\"jsonrpc\":\"2.0\",\"id\":2,\"method\":\"tools/list\"}\n"
    );
    let mut out = Vec::new();
    let code = serve_stdio(BufReader::new(Cursor::new(input.as_bytes())), &mut out).unwrap();
    assert_eq!(code, 0);
    let text = String::from_utf8(out).unwrap();
    assert_eq!(text.lines().count(), 2);

    let mut child = Command::new(env!("CARGO_BIN_EXE_badbatch"))
        .arg("mcp")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("spawn badbatch mcp");
    child
        .stdin
        .as_mut()
        .unwrap()
        .write_all(input.as_bytes())
        .unwrap();
    drop(child.stdin.take());
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert_eq!(stdout.lines().count(), 2);
}

#[test]
fn mcp_config_and_plugin_manifests_are_aligned() {
    let dir = test_dir("launch-mcp-config");
    for client in ["claude-code", "claude-desktop", "cursor", "gemini"] {
        let out = run_cli(&["mcp-config", client], &dir);
        assert_eq!(out.code, 0, "{client}: {}", out.stderr_text());
        let val: serde_json::Value = serde_json::from_str(&out.stdout_text()).unwrap();
        assert_eq!(val["mcpServers"]["badbatch"]["command"], "badbatch");
        assert_eq!(
            val["mcpServers"]["badbatch"]["args"],
            serde_json::json!(["mcp"])
        );
    }
    let codex = run_cli(&["mcp-config", "codex"], &dir);
    assert_eq!(codex.code, 0);
    assert!(codex.stdout_text().contains("[mcp_servers.badbatch]"));

    let bad = run_cli(&["mcp-config", "unknown"], &dir);
    assert_eq!(bad.code, 2);

    for rel in [
        ".claude-plugin/plugin.json",
        ".codex-plugin/plugin.json",
        ".cursor-plugin/plugin.json",
        "gemini-extension.json",
    ] {
        let raw = std::fs::read_to_string(repo_root().join(rel)).unwrap();
        let val: serde_json::Value = serde_json::from_str(&raw).unwrap();
        assert_eq!(val["version"], "0.2.0", "{rel} version mismatch");
    }
    assert!(repo_root().join("docs/media/icon.png").is_file());
    assert!(repo_root().join("docs/assets/social-card.png").is_file());
    assert!(repo_root().join("skills/badbatch/SKILL.md").is_file());
    assert!(repo_root().join("glama.json").is_file());
}
