//! Backlog / "where are we" progress for the status line.
//!
//! Two sources, tried in order:
//!   1. The live Claude Code todo list for the current session
//!      (`~/.claude/todos/{session_id}-agent-{session_id}.json`).
//!   2. The current project's `BACKLOG.md`, then `PLAN.md`, then `TODO.md`
//!      checkbox progress (first file with checkboxes wins).
//!
//! The parsing helpers (`parse_todos`, `count_plan`) take `&str` so they are
//! unit-testable without touching disk.

use std::path::PathBuf;

use serde::Deserialize;

use crate::payload::StatusLinePayload;

/// A resolved progress snapshot: `done` of `total`, plus the current focus.
pub struct Backlog {
    pub done: usize,
    pub total: usize,
    /// The in-progress todo (or first unchecked plan item), if any.
    pub current: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct TodoItem {
    #[serde(default)]
    content: String,
    #[serde(default)]
    status: String,
    /// JSON key is `activeForm` (the present-continuous label Claude Code shows).
    #[serde(default)]
    active_form: String,
}

/// Picks the best available backlog for `payload`, preferring live session
/// todos over the project plan. Returns `None` when neither has anything.
pub fn resolve(payload: &StatusLinePayload) -> Option<Backlog> {
    read_session_todos(&payload.session_id).or_else(|| {
        let dir = payload
            .workspace
            .project_dir
            .as_deref()
            .unwrap_or(&payload.workspace.current_dir);
        read_plan_progress(dir)
    })
}

/// Reads the live todo store for `session_id`, or `None` if missing/empty.
fn read_session_todos(session_id: &str) -> Option<Backlog> {
    if session_id.is_empty() {
        return None;
    }
    let home = home_dir()?;
    let path = home
        .join(".claude")
        .join("todos")
        .join(format!("{session_id}-agent-{session_id}.json"));
    let text = std::fs::read_to_string(path).ok()?;
    parse_todos(&text)
}

/// Parses a todo-store JSON array into a [`Backlog`]. `None` if empty.
fn parse_todos(text: &str) -> Option<Backlog> {
    let items: Vec<TodoItem> = serde_json::from_str(text).ok()?;
    if items.is_empty() {
        return None;
    }

    let total = items.len();
    let done = items.iter().filter(|i| i.status == "completed").count();
    let current = items
        .iter()
        .find(|i| i.status == "in_progress")
        .map(|i| {
            if i.active_form.is_empty() {
                i.content.clone()
            } else {
                i.active_form.clone()
            }
        })
        .filter(|s| !s.is_empty());

    Some(Backlog {
        done,
        total,
        current,
    })
}

/// Reads `BACKLOG.md`, then `PLAN.md`, then `TODO.md` from `dir` and counts
/// checkbox progress (first file that has any checkboxes wins).
fn read_plan_progress(dir: &str) -> Option<Backlog> {
    for name in ["BACKLOG.md", "PLAN.md", "TODO.md"] {
        let path = PathBuf::from(dir).join(name);
        if let Ok(text) = std::fs::read_to_string(&path) {
            if let Some(backlog) = count_plan(&text) {
                return Some(backlog);
            }
        }
    }
    None
}

/// Counts markdown checkboxes (`- [ ]` / `- [x]`) and reports the first
/// unchecked item as the current focus. `None` if there are no checkboxes.
fn count_plan(text: &str) -> Option<Backlog> {
    let mut done = 0;
    let mut total = 0;
    let mut current: Option<String> = None;

    for line in text.lines() {
        let trimmed = line.trim_start();
        if let Some(checked) = checkbox_mark(trimmed) {
            total += 1;
            if checked {
                done += 1;
            } else if current.is_none() {
                // Drop the `- [ ] ` / `* [ ] ` prefix (5 chars) for the label.
                let item = trimmed[5..].trim().to_string();
                if !item.is_empty() {
                    current = Some(item);
                }
            }
        }
    }

    if total == 0 {
        None
    } else {
        Some(Backlog {
            done,
            total,
            current,
        })
    }
}

/// Returns `Some(true)` for a checked box, `Some(false)` for unchecked, `None`
/// if `line` is not a `- [ ]` / `- [x]` checkbox item.
fn checkbox_mark(line: &str) -> Option<bool> {
    let body = line
        .strip_prefix("- [")
        .or_else(|| line.strip_prefix("* ["))?;
    let mut chars = body.chars();
    let mark = chars.next()?;
    if chars.next()? != ']' {
        return None;
    }
    match mark {
        ' ' => Some(false),
        'x' | 'X' => Some(true),
        _ => None,
    }
}

fn home_dir() -> Option<PathBuf> {
    std::env::var_os("USERPROFILE")
        .or_else(|| std::env::var_os("HOME"))
        .map(PathBuf::from)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_todos_counts_done_and_finds_in_progress() {
        let json = r#"[
            {"content":"Write payload","status":"completed","activeForm":"Writing payload","id":"1"},
            {"content":"Build links","status":"in_progress","activeForm":"Building links","id":"2"},
            {"content":"Render row","status":"pending","activeForm":"Rendering row","id":"3"}
        ]"#;
        let b = parse_todos(json).unwrap();
        assert_eq!((b.done, b.total), (1, 3));
        assert_eq!(b.current.as_deref(), Some("Building links"));
    }

    #[test]
    fn parse_todos_falls_back_to_content_when_active_form_missing() {
        let json = r#"[{"content":"Do the thing","status":"in_progress","id":"1"}]"#;
        let b = parse_todos(json).unwrap();
        assert_eq!(b.current.as_deref(), Some("Do the thing"));
    }

    #[test]
    fn parse_todos_empty_is_none() {
        assert!(parse_todos("[]").is_none());
        assert!(parse_todos("not json").is_none());
    }

    #[test]
    fn count_plan_counts_checkboxes_and_first_unchecked() {
        let md = "\
# Plan
## Phase 0
- [x] Clone the repo
- [x] Build it
- [ ] Add buttons
- [ ] Ship it
Some prose, not a checkbox.
";
        let b = count_plan(md).unwrap();
        assert_eq!((b.done, b.total), (2, 4));
        assert_eq!(b.current.as_deref(), Some("Add buttons"));
    }

    #[test]
    fn count_plan_no_checkboxes_is_none() {
        assert!(count_plan("# Just a heading\n\nsome text").is_none());
    }
}
