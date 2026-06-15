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
    /// Stable id for the current session; keys the live todo store on disk.
    #[serde(default)]
    pub session_id: String,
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
    /// Open pull request for the current branch; absent until one is found.
    #[serde(default)]
    pub pr: Option<PullRequestInfo>,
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
    /// Project root; absent on older clients. Preferred dir for the project backlog.
    #[serde(default)]
    pub project_dir: Option<String>,
    /// Repository identity from the `origin` remote; absent outside git/origin.
    #[serde(default)]
    pub repo: Option<RepoInfo>,
}

/// Repository identity parsed from the `origin` remote (`workspace.repo`).
#[derive(Deserialize)]
pub struct RepoInfo {
    pub host: String,
    pub owner: String,
    pub name: String,
}

/// Open pull request for the current branch (`pr`).
#[derive(Deserialize)]
pub struct PullRequestInfo {
    pub number: i64,
    pub url: String,
    /// Review status; may be absent even when the PR is present.
    #[serde(default)]
    pub review_state: Option<ReviewState>,
}

/// Review status of the open pull request reported by `pr.review_state`.
#[derive(Deserialize, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ReviewState {
    Approved,
    Pending,
    ChangesRequested,
    Draft,
}

/// Session cost and activity metrics (`cost`).
#[derive(Deserialize, Default)]
pub struct CostInfo {
    /// Estimated session cost in USD, computed client-side (may be ~0 on a subscription).
    #[serde(default)]
    pub total_cost_usd: f64,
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
