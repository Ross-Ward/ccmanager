//! The JSON contract Claude Code pipes to a `statusLine` command on stdin.
//!
//! Only the fields the status line actually renders are modeled here; unknown
//! fields are ignored by serde, and optional sections decode to `None` when
//! absent so a partial payload still renders. See:
//! <https://code.claude.com/docs/en/statusline>

use serde::Deserialize;

/// Root payload delivered to a status line command via stdin.
#[derive(Deserialize)]
pub struct StatusLinePayload {
    pub model: ModelInfo,
    pub workspace: WorkspaceInfo,
    #[serde(default)]
    pub cost: CostInfo,
    #[serde(default)]
    pub context_window: ContextWindowInfo,
    /// Reasoning effort; absent when the current model lacks the effort parameter.
    #[serde(default)]
    pub effort: Option<EffortInfo>,
    /// Active agent; absent unless running with `--agent` or agent settings.
    #[serde(default)]
    pub agent: Option<AgentInfo>,
    /// Active worktree; present only during `--worktree` sessions.
    #[serde(default)]
    pub worktree: Option<WorktreeInfo>,
}

/// Current model identifier and display name (`model`).
#[derive(Deserialize)]
pub struct ModelInfo {
    pub display_name: String,
}

/// Workspace directories and repository identity (`workspace`).
#[derive(Deserialize)]
pub struct WorkspaceInfo {
    pub current_dir: String,
}

/// Session cost and activity metrics (`cost`).
#[derive(Deserialize, Default)]
pub struct CostInfo {
    #[serde(default)]
    pub total_duration_ms: i64,
    #[serde(default)]
    pub total_lines_added: i64,
    #[serde(default)]
    pub total_lines_removed: i64,
}

/// Live context window usage from the most recent API response (`context_window`).
#[derive(Deserialize, Default)]
pub struct ContextWindowInfo {
    #[serde(default)]
    pub total_input_tokens: i64,
    #[serde(default)]
    pub context_window_size: i64,
    /// Pre-calculated percent used; may be null early in the session.
    #[serde(default)]
    pub used_percentage: Option<f64>,
}

/// Reasoning effort (`effort`).
#[derive(Deserialize)]
pub struct EffortInfo {
    pub level: EffortLevel,
}

/// Active agent (`agent`).
#[derive(Deserialize)]
pub struct AgentInfo {
    pub name: String,
}

/// Active worktree details (`worktree`).
#[derive(Deserialize)]
pub struct WorktreeInfo {
    pub name: String,
}

/// Reasoning effort level reported by `effort.level`.
#[derive(Deserialize, Clone, Copy)]
#[serde(rename_all = "lowercase")]
pub enum EffortLevel {
    Low,
    Medium,
    High,
    Xhigh,
    Max,
    Ultra,
}

impl EffortLevel {
    pub fn as_str(self) -> &'static str {
        match self {
            EffortLevel::Low => "low",
            EffortLevel::Medium => "medium",
            EffortLevel::High => "high",
            EffortLevel::Xhigh => "xhigh",
            EffortLevel::Max => "max",
            EffortLevel::Ultra => "ultra",
        }
    }
}
