//! Walks a batch of stamped artifacts and lists everything downstream of the bad one, so a poisoned prompt or a broken model version can be recalled like a product recall.
//!
//! Badbatch stamps what a run left behind. It never records
//! the run itself. A stamp is built from a run record another
//! tool left, and the recall walk and the execution plan read
//! the stamp against a recorded current state and report only.

pub mod completions;
pub mod errors;
pub mod format_json;
pub mod graph;
pub mod judgment;
pub mod mcp;
pub mod paths;
pub mod plan;
pub mod pyjson;
pub mod pytext;
pub mod records;
pub mod stamps;
pub mod validate;
pub mod walk;

mod printable_table;

pub use completions::generate_completions;
pub use errors::{Error, Result};
pub use format_json::{format_plan_json, format_recall_json, format_stamp_json};
pub use graph::{GraphEdge, GraphFormat, GraphNode, RecallGraph, build_recall_graph, format_graph};
pub use judgment::{
    CANDIDATES, CONFIDENCE_THRESHOLD, FixturePlayer, JUDGMENT_POINT, JudgmentSource, RANKING_POINT,
    check_answer, check_ranking_answer, classification_request, ranking_request, trusted,
    trusted_score, validate_fixture,
};
pub use mcp::{MAX_MCP_LINE_BYTES, format_mcp_config, handle_mcp_line, serve_stdio};
pub use plan::{build_plan, build_plan_multi, candidates_for, format_plan, format_plan_multi};
pub use records::{ACTIONS, CLASSES, UNCLASSED, content_digest, parse_run_record};
pub use stamps::{build_stamp, format_stamp, parse_stamp};
#[cfg(not(target_arch = "wasm32"))]
pub use validate::validate_fixtures_dir;
pub use validate::{
    ValidateKind, ValidationReport, validate_record_text, validate_stamp_text, validate_state_text,
};
pub use walk::{
    format_recall, format_recall_multi, parse_current_state, recall_walk, recall_walk_multi,
    start_refusal,
};
