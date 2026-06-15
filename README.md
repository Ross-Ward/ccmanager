# ClaudeCodeManager (Rust)

A fast, dependency-light status line for [Claude Code](https://code.claude.com/docs/en/statusline),
written in Rust. Reads the status line JSON that Claude Code pipes on stdin and
prints up to two colored rows:

```
Opus 4.8 - max - Explore | ▰▰▰▱▱▱▱▱▱▱ 35% - 350k/1000k | +12 -3 main @ my-project | 1h 30m | Δ +42 -7
▓▓▓░░ 2/4 · Rendering the second row | ▕ repo↗ ▏ ▕ PR #7↗ ▏ ▕ main↗ ▏ ▕ +PR↗ ▏ | $0.42
```

### Row 1 — metrics (separated by ` | `)

1. **Model** — display name colored by family (Opus = orange, Sonnet = blue,
   Haiku = pink, other = cyan), with any `(…)` suffix stripped. Optionally
   ` - <effort>` (low→ultra, warm-colored) and ` - <agent>` when present.
2. **Context** — a 10-cell usage bar (one cell per 100k input tokens; green →
   yellow → orange → red at 200k/400k/600k), the used percentage, and
   `input/window` token counts.
3. **Directory** — `git` line changes (`+added -removed`) and branch when in a
   repo, then the current directory leaf, plus `wt:<name>` during a worktree
   session.
4. **Duration** — session wall-clock (`Nm Ns`, rolling over to `Nh Nm`).
5. **Session lines** — `Δ +added -removed` for the session (only when non-zero).

### Row 2 — backlog + buttons (printed only when it has content)

1. **Backlog** — a 5-cell progress bar `▓▓▓░░ done/total · current`. Source: the
   **live Claude Code todo list** for the session
   (`~/.claude/todos/<session_id>-agent-<session_id>.json`), falling back to the
   **current project's `BACKLOG.md` → `PLAN.md` → `TODO.md`** checkbox progress
   (`- [x]`/`- [ ]`; first file with checkboxes wins).
2. **Buttons** — bracket-pill **clickable hyperlinks** (OSC 8). Ctrl/Cmd+click to
   open in the browser. Shown when `workspace.repo` is present:
   - `repo↗` — the repository home
   - `PR #n↗` — the open PR, colored by review state (approved = green,
     changes_requested = red, pending = yellow, draft = dim)
   - `<branch>↗` — the branch tree on the remote
   - `+PR↗` — the "create pull request" / compare page for the branch
3. **Cost** — `$X.XX` estimated session cost (omitted when zero; note it's a
   client-side estimate and may read low on a Claude subscription).

> **Clickable links** require a terminal with OSC 8 support — works in the VS Code
> integrated terminal (http/https), iTerm2, Kitty, WezTerm. Windows Terminal and
> tmux strip them (the pills still read fine as plain text). If links don't render,
> set `FORCE_HYPERLINK=1` in the environment.

## Build

Requires a Rust toolchain (stable).

```sh
cargo build --release      # binary at target/release/ccmanager
cargo test                 # unit tests
```

## Install

```sh
cargo install --path .     # installs `ccmanager` into ~/.cargo/bin (on PATH)
```

Then point Claude Code at it in `~/.claude/settings.json`:

```json
{
  "statusLine": {
    "type": "command",
    "command": "ccmanager statusline",
    "padding": 0
  }
}
```

## Usage

`ccmanager` reads the payload on stdin; Claude Code supplies it automatically.
To try it by hand:

```sh
echo '{"model":{"display_name":"Opus 4.8"},"workspace":{"current_dir":"/tmp/demo"},"cost":{"total_duration_ms":0,"total_lines_added":0,"total_lines_removed":0},"context_window":{"total_input_tokens":50000,"context_window_size":200000}}' | ccmanager statusline
```

Commands: `statusline` (alias `sl`), `--help`.
