//! Recall blast-radius graph construction and Mermaid, Graphviz DOT, and JSON rendering.

use std::collections::{HashMap, HashSet};

use crate::errors::Result;
use crate::format_json::{json_object, json_str, to_json_string};
use crate::judgment::JudgmentSource;
use crate::pyjson::Value;
use crate::pytext::PyStr;
use crate::stamps::Stamp;
use crate::walk::{WalkEntry, recall_walk_multi};

/// Output format for the `graph` subcommand.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GraphFormat {
    /// Mermaid flowchart (`flowchart LR`) colored by reversibility tier.
    Mermaid,
    /// Graphviz DOT (`digraph`).
    Dot,
    /// Structured JSON node and edge payload.
    Json,
}

/// One node in the rendered recall graph.
#[derive(Clone, Debug, PartialEq)]
pub struct GraphNode {
    /// Deterministic safe identifier (`n0`, `n1`, ...).
    pub id: String,
    /// Path in the stamp.
    pub path: String,
    /// Either `"file"` or `"artifact"`.
    pub kind: &'static str,
    /// Reversibility class (or `"start"` / `"file"` for file entries).
    pub rev_class: String,
    /// Whether the class came from a trusted proposal.
    pub proposed: bool,
    /// Current state status for reached artifacts (`current`, `drifted`, `missing`, or `unreached` / `start`).
    pub status: String,
    /// Whether this node is a start file or reached by the recall walk.
    pub reached: bool,
    /// Whether this node is one of the requested start files.
    pub is_start: bool,
    /// Earliest start that owns the chosen shortest chain, if reached.
    pub owner_start: Option<String>,
    /// Chosen shortest derivation chain, if reached.
    pub chain: Vec<String>,
}

/// One directed derivation edge in the stamp graph.
#[derive(Clone, Debug, PartialEq)]
pub struct GraphEdge {
    /// Source node ID.
    pub from_id: String,
    /// Target node ID.
    pub to_id: String,
    /// Source path.
    pub from: String,
    /// Target path.
    pub to: String,
    /// True when this edge lies on at least one chosen shortest recall chain.
    pub on_chosen_chain: bool,
}

/// Complete graph model for a multi-start recall walk.
#[derive(Clone, Debug, PartialEq)]
pub struct RecallGraph {
    /// Start file paths in argument order.
    pub starts: Vec<String>,
    /// All stamped file and artifact nodes in canonical sorted order.
    pub nodes: Vec<GraphNode>,
    /// All directed derivation edges in the stamp.
    pub edges: Vec<GraphEdge>,
}

/// Build a [`RecallGraph`] over a stamp, current state, and start list.
pub fn build_recall_graph(
    stamp: &Stamp,
    state: &HashMap<PyStr, PyStr>,
    starts: &[PyStr],
    judgment: Option<&dyn JudgmentSource>,
) -> Result<RecallGraph> {
    let entries = recall_walk_multi(stamp, state, starts, judgment)?;
    let start_set: HashSet<String> = starts.iter().map(PyStr::to_display).collect();
    let walked: HashMap<String, &WalkEntry> = entries
        .iter()
        .map(|entry| (entry.path.to_display(), entry))
        .collect();
    let mut chosen_edges: HashSet<(String, String)> = HashSet::new();
    for entry in &entries {
        for pair in entry.chain.windows(2) {
            chosen_edges.insert((pair[0].to_display(), pair[1].to_display()));
        }
    }

    let mut nodes: Vec<GraphNode> = Vec::new();
    let mut id_by_path: HashMap<String, String> = HashMap::new();

    for file in &stamp.files {
        let path = file.path.to_display();
        let id = format!("n{}", nodes.len());
        let is_start = start_set.contains(&path);
        id_by_path.insert(path.clone(), id.clone());
        nodes.push(GraphNode {
            id,
            path: path.clone(),
            kind: "file",
            rev_class: file.action.to_display(),
            proposed: false,
            status: if is_start {
                "start".to_string()
            } else {
                "untouched-by-recall".to_string()
            },
            reached: is_start,
            is_start,
            owner_start: if is_start { Some(path) } else { None },
            chain: Vec::new(),
        });
    }

    for artifact in &stamp.artifacts {
        let path = artifact.path.to_display();
        let id = format!("n{}", nodes.len());
        id_by_path.insert(path.clone(), id.clone());
        if let Some(entry) = walked.get(&path) {
            let chain: Vec<String> = entry.chain.iter().map(PyStr::to_display).collect();
            let owner_start = chain.first().cloned();
            nodes.push(GraphNode {
                id,
                path,
                kind: "artifact",
                rev_class: entry.rev_class.to_display(),
                proposed: entry.proposed,
                status: entry.status.to_display(),
                reached: true,
                is_start: false,
                owner_start,
                chain,
            });
        } else {
            nodes.push(GraphNode {
                id,
                path,
                kind: "artifact",
                rev_class: artifact.rev_class.to_display(),
                proposed: false,
                status: "unreached".to_string(),
                reached: false,
                is_start: false,
                owner_start: None,
                chain: Vec::new(),
            });
        }
    }

    let mut edges: Vec<GraphEdge> = Vec::new();
    for artifact in &stamp.artifacts {
        let to = artifact.path.to_display();
        let to_id = id_by_path[&to].clone();
        for parent in &artifact.parents {
            let from = parent.to_display();
            if let Some(from_id) = id_by_path.get(&from) {
                let on_chosen_chain = chosen_edges.contains(&(from.clone(), to.clone()));
                edges.push(GraphEdge {
                    from_id: from_id.clone(),
                    to_id: to_id.clone(),
                    from,
                    to: to.clone(),
                    on_chosen_chain,
                });
            }
        }
    }

    Ok(RecallGraph {
        starts: starts.iter().map(PyStr::to_display).collect(),
        nodes,
        edges,
    })
}

fn escape_mermaid_label(text: &str) -> String {
    text.replace('"', "&quot;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

fn escape_dot_label(text: &str) -> String {
    text.replace('\\', "\\\\").replace('"', "\\\"")
}

/// Render a [`RecallGraph`] as a Mermaid `flowchart LR` diagram.
pub fn render_mermaid(graph: &RecallGraph) -> String {
    let mut out = String::from("flowchart LR\n");
    for node in &graph.nodes {
        let label = if node.kind == "file" {
            if node.is_start {
                format!("{}<br/>[START FILE]", escape_mermaid_label(&node.path))
            } else {
                format!(
                    "{}<br/>[file {}]",
                    escape_mermaid_label(&node.path),
                    escape_mermaid_label(&node.rev_class)
                )
            }
        } else if node.reached {
            let prop = if node.proposed { " proposed" } else { "" };
            format!(
                "{}<br/>[{}{} / {}]",
                escape_mermaid_label(&node.path),
                escape_mermaid_label(&node.rev_class),
                prop,
                escape_mermaid_label(&node.status)
            )
        } else {
            format!(
                "{}<br/>[{} / unreached]",
                escape_mermaid_label(&node.path),
                escape_mermaid_label(&node.rev_class)
            )
        };
        let class_name = if node.is_start {
            "startNode"
        } else if !node.reached {
            "unreachedNode"
        } else {
            match node.rev_class.as_str() {
                "reversible" => "revNode",
                "reversible-with-compensation" => "compNode",
                "irreversible" => "irrevNode",
                _ => "unreachedNode",
            }
        };
        out.push_str(&format!("  {}[\"{}\"]:::{}\n", node.id, label, class_name));
    }
    for edge in &graph.edges {
        let arrow = if edge.on_chosen_chain { "==>" } else { "-->" };
        out.push_str(&format!("  {} {} {}\n", edge.from_id, arrow, edge.to_id));
    }
    out.push_str(
        "  classDef startNode fill:#1e293b,stroke:#38bdf8,stroke-width:2px,color:#f8fafc\n",
    );
    out.push_str("  classDef revNode fill:#0d2e2b,stroke:#14b8a6,stroke-width:2px,color:#ccfbf1\n");
    out.push_str(
        "  classDef compNode fill:#33220a,stroke:#f59e0b,stroke-width:2px,color:#fef3c7\n",
    );
    out.push_str(
        "  classDef irrevNode fill:#3b1219,stroke:#ef4444,stroke-width:2px,color:#fee2e2\n",
    );
    out.push_str(
        "  classDef unreachedNode fill:#0f172a,stroke:#475569,stroke-width:1px,color:#94a3b8\n",
    );
    out
}

/// Render a [`RecallGraph`] as Graphviz DOT.
pub fn render_dot(graph: &RecallGraph) -> String {
    let mut out = String::from(
        "digraph badbatch_recall {\n  rankdir=LR;\n  node [shape=box, style=filled, fontname=\"monospace\"];\n",
    );
    for node in &graph.nodes {
        let (fill, color) = if node.is_start {
            ("#1e293b", "#38bdf8")
        } else if !node.reached {
            ("#0f172a", "#475569")
        } else {
            match node.rev_class.as_str() {
                "reversible" => ("#0d2e2b", "#14b8a6"),
                "reversible-with-compensation" => ("#33220a", "#f59e0b"),
                "irreversible" => ("#3b1219", "#ef4444"),
                _ => ("#0f172a", "#475569"),
            }
        };
        let label = if node.kind == "file" {
            if node.is_start {
                format!("{}\\n[START FILE]", node.path)
            } else {
                format!("{}\\n[file {}]", node.path, node.rev_class)
            }
        } else if node.reached {
            let prop = if node.proposed { " proposed" } else { "" };
            format!(
                "{}\\n[{}{} / {}]",
                node.path, node.rev_class, prop, node.status
            )
        } else {
            format!("{}\\n[{} / unreached]", node.path, node.rev_class)
        };
        out.push_str(&format!(
            "  {} [label=\"{}\", fillcolor=\"{}\", color=\"{}\", fontcolor=\"#f8fafc\"];\n",
            node.id,
            escape_dot_label(&label),
            fill,
            color
        ));
    }
    for edge in &graph.edges {
        if edge.on_chosen_chain {
            out.push_str(&format!(
                "  {} -> {} [penwidth=2.5, color=\"#38bdf8\"];\n",
                edge.from_id, edge.to_id
            ));
        } else {
            out.push_str(&format!(
                "  {} -> {} [style=dashed, color=\"#64748b\"];\n",
                edge.from_id, edge.to_id
            ));
        }
    }
    out.push_str("}\n");
    out
}

/// Convert a [`RecallGraph`] into a JSON [`Value`].
pub fn graph_to_value(graph: &RecallGraph) -> Value {
    let starts = graph.starts.iter().map(|s| json_str(s)).collect();
    let nodes = graph
        .nodes
        .iter()
        .map(|node| {
            let owner = match &node.owner_start {
                Some(o) => json_str(o),
                None => Value::Null,
            };
            let chain = node.chain.iter().map(|c| json_str(c)).collect();
            json_object(vec![
                ("id", json_str(&node.id)),
                ("path", json_str(&node.path)),
                ("kind", json_str(node.kind)),
                ("class", json_str(&node.rev_class)),
                ("proposed", Value::Bool(node.proposed)),
                ("status", json_str(&node.status)),
                ("reached", Value::Bool(node.reached)),
                ("is_start", Value::Bool(node.is_start)),
                ("owner_start", owner),
                ("chain", Value::Array(chain)),
            ])
        })
        .collect();
    let edges = graph
        .edges
        .iter()
        .map(|edge| {
            json_object(vec![
                ("from_id", json_str(&edge.from_id)),
                ("to_id", json_str(&edge.to_id)),
                ("from", json_str(&edge.from)),
                ("to", json_str(&edge.to)),
                ("on_chosen_chain", Value::Bool(edge.on_chosen_chain)),
            ])
        })
        .collect();
    json_object(vec![
        ("format", json_str("badbatch-graph/1")),
        ("starts", Value::Array(starts)),
        ("nodes", Value::Array(nodes)),
        ("edges", Value::Array(edges)),
    ])
}

/// Format a [`RecallGraph`] in the requested [`GraphFormat`].
pub fn format_graph(graph: &RecallGraph, format: GraphFormat) -> String {
    match format {
        GraphFormat::Mermaid => render_mermaid(graph),
        GraphFormat::Dot => render_dot(graph),
        GraphFormat::Json => to_json_string(&graph_to_value(graph), true),
    }
}
