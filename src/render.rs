//! Formats a [`StatusLinePayload`] into the single ANSI-colored status line.

use crate::git;
use crate::payload::{ContextWindowInfo, CostInfo, EffortInfo, EffortLevel, StatusLinePayload};

/// ANSI color codes used by the status line.
pub mod ansi {
    pub const RESET: &str = "\u{1b}[0m";
    pub const DIM: &str = "\u{1b}[2m";
    pub const RED: &str = "\u{1b}[1;31m";
    pub const GREEN: &str = "\u{1b}[32m";
    pub const YELLOW: &str = "\u{1b}[33m";
    pub const CYAN: &str = "\u{1b}[36m";

    pub const BRIGHT_RED: u8 = 196;
    pub const ORANGE_RED: u8 = 202;
    pub const ORANGE: u8 = 208;
    pub const AMBER: u8 = 214;
    pub const GOLD: u8 = 220;
    pub const BRIGHT_YELLOW: u8 = 226;
    pub const BLUE: u8 = 33;
    pub const PINK: u8 = 211;

    /// A 256-color foreground escape.
    pub fn fg(code: u8) -> String {
        format!("\u{1b}[38;5;{code}m")
    }

    /// Wraps `text` in `color` and a reset.
    pub fn color(color: &str, text: &str) -> String {
        format!("{color}{text}{RESET}")
    }
}

const BAR_WIDTH: i64 = 10;
const TOKENS_PER_CELL: i64 = 100_000;

fn separator() -> String {
    format!(" {}|{} ", ansi::DIM, ansi::RESET)
}

pub fn format_status_line(payload: &StatusLinePayload) -> String {
    let separator = separator();
    let mut out = String::new();

    out.push_str(&render_model_info(payload));
    out.push_str(&separator);
    out.push_str(&render_context_info(&payload.context_window));
    out.push_str(&separator);
    out.push_str(&render_directory_info(payload));
    out.push_str(&separator);
    out.push_str(&render_duration(payload.cost.total_duration_ms));

    if payload.cost.total_lines_added > 0 || payload.cost.total_lines_removed > 0 {
        out.push_str(&separator);
        out.push_str(&render_session_lines(&payload.cost));
    }

    out
}

fn render_model_info(payload: &StatusLinePayload) -> String {
    let mut model_info = render_model_name(&payload.model.display_name);

    if let Some(effort) = &payload.effort {
        model_info += &format!(" - {}", render_effort(effort));
    }
    if let Some(agent) = &payload.agent {
        model_info += &format!(" - {}", ansi::color(ansi::CYAN, &agent.name));
    }

    model_info
}

fn render_model_name(display_name: &str) -> String {
    let name = match display_name.find('(') {
        Some(index) if index > 0 => display_name[..index].trim_end(),
        _ => display_name,
    };

    let lower = name.to_lowercase();
    let color = if lower.contains("opus") {
        ansi::fg(ansi::ORANGE)
    } else if lower.contains("sonnet") {
        ansi::fg(ansi::BLUE)
    } else if lower.contains("haiku") {
        ansi::fg(ansi::PINK)
    } else {
        ansi::CYAN.to_string()
    };

    ansi::color(&color, name)
}

fn render_effort(effort: &EffortInfo) -> String {
    let color = match effort.level {
        EffortLevel::Low => ansi::fg(ansi::BRIGHT_RED),
        EffortLevel::Medium => ansi::fg(ansi::ORANGE_RED),
        EffortLevel::High => ansi::fg(ansi::ORANGE),
        EffortLevel::Xhigh => ansi::fg(ansi::AMBER),
        EffortLevel::Max => ansi::fg(ansi::GOLD),
        EffortLevel::Ultra => ansi::fg(ansi::BRIGHT_YELLOW),
    };
    ansi::color(&color, effort.level.as_str())
}

fn render_context_info(context_window: &ContextWindowInfo) -> String {
    format!(
        "{} {} - {}",
        render_context_bar(context_window),
        render_context_percent(context_window),
        render_context_stats(context_window),
    )
}

fn render_context_bar(context_window: &ContextWindowInfo) -> String {
    let tokens = context_window.total_input_tokens;
    let filled = (tokens / TOKENS_PER_CELL).clamp(0, BAR_WIDTH) as usize;
    let bar = "▰".repeat(filled) + &"▱".repeat(BAR_WIDTH as usize - filled);

    let color = if tokens >= 600_000 {
        ansi::RED.to_string()
    } else if tokens >= 400_000 {
        ansi::fg(ansi::ORANGE)
    } else if tokens >= 200_000 {
        ansi::YELLOW.to_string()
    } else {
        ansi::GREEN.to_string()
    };

    ansi::color(&color, &bar)
}

fn render_context_percent(context_window: &ContextWindowInfo) -> String {
    let percent = context_window.used_percentage.unwrap_or(0.0).round() as i64;
    format!("{percent}%")
}

fn render_context_stats(context_window: &ContextWindowInfo) -> String {
    let stats = format!(
        "{}/{}",
        format_tokens(context_window.total_input_tokens),
        format_tokens(context_window.context_window_size),
    );
    ansi::color(ansi::DIM, &stats)
}

fn render_directory_info(payload: &StatusLinePayload) -> String {
    let mut directory_info = String::new();

    if let Some(git_status) = git::read(&payload.workspace.current_dir) {
        directory_info += &format!(
            "{} {} @ ",
            render_git_changes(git_status.lines_added, git_status.lines_removed),
            git_status.branch,
        );
    }

    directory_info += &render_directory(&payload.workspace.current_dir);

    if let Some(worktree) = &payload.worktree {
        directory_info += &separator();
        directory_info += &format!("wt:{}", worktree.name);
    }

    directory_info
}

fn render_directory(current_dir: &str) -> String {
    let trimmed = current_dir.trim_end_matches(['/', '\\']);
    let leaf = trimmed.rsplit(['/', '\\']).next().unwrap_or("");
    if leaf.is_empty() {
        current_dir.to_string()
    } else {
        leaf.to_string()
    }
}

fn render_git_changes(lines_added: i64, lines_removed: i64) -> String {
    if lines_added == 0 && lines_removed == 0 {
        return String::new();
    }
    let added = ansi::color(ansi::GREEN, &format!("+{lines_added}"));
    let removed = ansi::color(ansi::RED, &format!("-{lines_removed}"));
    format!("{added} {removed}")
}

fn render_duration(milliseconds: i64) -> String {
    let total_seconds = milliseconds / 1000;
    let mut minutes = total_seconds / 60;
    let seconds = total_seconds % 60;
    if minutes < 60 {
        return format!("{minutes}m {seconds}s");
    }

    let hours = minutes / 60;
    minutes %= 60;
    format!("{hours}h {minutes}m")
}

fn render_session_lines(cost: &CostInfo) -> String {
    ansi::color(
        ansi::DIM,
        &format!(
            "\u{0394} +{} -{}",
            cost.total_lines_added, cost.total_lines_removed
        ),
    )
}

fn format_tokens(tokens: i64) -> String {
    if tokens >= 1000 {
        let thousands = tokens as f64 / 1000.0;
        let mut text = format!("{thousands:.1}");
        if let Some(stripped) = text.strip_suffix(".0") {
            text = stripped.to_string();
        }
        format!("{text}k")
    } else {
        tokens.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn format_tokens_scales_to_thousands() {
        assert_eq!(format_tokens(0), "0");
        assert_eq!(format_tokens(999), "999");
        assert_eq!(format_tokens(1000), "1k");
        assert_eq!(format_tokens(200_000), "200k");
        assert_eq!(format_tokens(12_345), "12.3k");
    }

    #[test]
    fn duration_switches_to_hours_after_60_minutes() {
        assert_eq!(render_duration(0), "0m 0s");
        assert_eq!(render_duration(90_000), "1m 30s");
        assert_eq!(render_duration(59 * 60 * 1000 + 5000), "59m 5s");
        assert_eq!(render_duration(3_600_000), "1h 0m");
        assert_eq!(render_duration(2 * 3_600_000 + 15 * 60_000), "2h 15m");
    }

    #[test]
    fn model_name_strips_parenthetical_and_colors_by_family() {
        // Opus -> orange (208), text is the pre-paren portion, trimmed.
        let rendered = render_model_name("Opus 4.8 (1M context)");
        assert!(rendered.contains(&ansi::fg(ansi::ORANGE)));
        assert!(rendered.contains("Opus 4.8"));
        assert!(!rendered.contains("1M context"));

        assert!(render_model_name("Sonnet 4.6").contains(&ansi::fg(ansi::BLUE)));
        assert!(render_model_name("Haiku 4.5").contains(&ansi::fg(ansi::PINK)));
        assert!(render_model_name("Mystery Model").contains(ansi::CYAN));
    }

    #[test]
    fn context_bar_fills_one_cell_per_100k_tokens() {
        let cw = ContextWindowInfo {
            total_input_tokens: 350_000,
            context_window_size: 1_000_000,
            used_percentage: Some(35.0),
        };
        let bar = render_context_bar(&cw);
        assert_eq!(bar.matches('▰').count(), 3);
        assert_eq!(bar.matches('▱').count(), 7);
    }

    #[test]
    fn context_percent_rounds() {
        let cw = ContextWindowInfo {
            total_input_tokens: 0,
            context_window_size: 0,
            used_percentage: Some(42.6),
        };
        assert_eq!(render_context_percent(&cw), "43%");

        let cw_none = ContextWindowInfo {
            total_input_tokens: 0,
            context_window_size: 0,
            used_percentage: None,
        };
        assert_eq!(render_context_percent(&cw_none), "0%");
    }

    #[test]
    fn git_changes_empty_when_no_lines() {
        assert_eq!(render_git_changes(0, 0), "");
        assert!(render_git_changes(3, 1).contains("+3"));
        assert!(render_git_changes(3, 1).contains("-1"));
    }

    #[test]
    fn directory_returns_leaf() {
        assert_eq!(render_directory("F:\\Software Developement\\proj"), "proj");
        assert_eq!(render_directory("/home/ross/proj/"), "proj");
    }
}
