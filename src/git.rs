//! Reads the current git branch and working-tree line changes relative to HEAD
//! by shelling out to `git`.

use std::process::Command;

/// Current git branch and the working-tree line changes relative to HEAD.
pub struct GitStatus {
    pub branch: String,
    pub lines_added: i64,
    pub lines_removed: i64,
}

/// Returns the git status for `working_directory`, or `None` when it is not a
/// git repo (or git is unavailable / HEAD is detached).
pub fn read(working_directory: &str) -> Option<GitStatus> {
    let branch = run_git(working_directory, &["branch", "--show-current"])?;
    if branch.is_empty() {
        return None;
    }

    let numstat = run_git(working_directory, &["diff", "HEAD", "--numstat"]);
    let (lines_added, lines_removed) = sum_numstat(numstat.as_deref());
    Some(GitStatus {
        branch,
        lines_added,
        lines_removed,
    })
}

/// Sums the added/removed columns of `git diff --numstat` output, skipping
/// binary (`-`) rows.
fn sum_numstat(numstat: Option<&str>) -> (i64, i64) {
    let Some(text) = numstat else {
        return (0, 0);
    };

    let mut added = 0;
    let mut removed = 0;
    for line in text.split('\n').filter(|line| !line.is_empty()) {
        let columns: Vec<&str> = line.split('\t').collect();
        if columns.len() < 2 {
            continue;
        }
        if let Ok(value) = columns[0].parse::<i64>() {
            added += value;
        }
        if let Ok(value) = columns[1].parse::<i64>() {
            removed += value;
        }
    }
    (added, removed)
}

fn run_git(working_directory: &str, arguments: &[&str]) -> Option<String> {
    // git is not installed or the directory is inaccessible: treat as "no git info".
    let output = Command::new("git")
        .current_dir(working_directory)
        .args(arguments)
        .output()
        .ok()?;

    if output.status.success() {
        Some(String::from_utf8_lossy(&output.stdout).trim().to_string())
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::sum_numstat;

    #[test]
    fn sums_added_and_removed_columns() {
        let numstat = "3\t1\tsrc/a.rs\n10\t0\tsrc/b.rs\n";
        assert_eq!(sum_numstat(Some(numstat)), (13, 1));
    }

    #[test]
    fn skips_binary_rows_and_malformed_lines() {
        let numstat = "-\t-\timage.png\n5\t2\tsrc/c.rs\nshort\n";
        assert_eq!(sum_numstat(Some(numstat)), (5, 2));
    }

    #[test]
    fn empty_input_is_zero() {
        assert_eq!(sum_numstat(None), (0, 0));
        assert_eq!(sum_numstat(Some("")), (0, 0));
    }
}
