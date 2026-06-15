//! Terminal hyperlinks (OSC 8) and the remote URLs the status-line "buttons"
//! point at. All functions are pure so they can be unit-tested without a
//! terminal or network.

use crate::payload::RepoInfo;

/// Wraps `text` in an OSC 8 hyperlink pointing at `url`.
///
/// Sequence: `ESC ]8;;URL ST  text  ESC ]8;; ST`, with `ST` = `ESC \`.
/// Terminals that support OSC 8 (VS Code for http/https, iTerm2, Kitty,
/// WezTerm) render `text` as clickable; others show `text` verbatim.
pub fn osc8(url: &str, text: &str) -> String {
    format!("\u{1b}]8;;{url}\u{1b}\\{text}\u{1b}]8;;\u{1b}\\")
}

/// `https://{host}/{owner}/{name}` for the repo's web home.
pub fn repo_url(repo: &RepoInfo) -> String {
    format!("https://{}/{}/{}", repo.host, repo.owner, repo.name)
}

/// Web URL for `branch` on the remote. GitHub/GitLab/Bitbucket all use the
/// `/tree/{branch}` form for the default web host.
pub fn branch_url(repo: &RepoInfo, branch: &str) -> String {
    format!("{}/tree/{}", repo_url(repo), branch)
}

/// "Create pull request" / compare page for `branch`.
///
/// GitHub uses `/compare/{branch}?expand=1`; GitLab uses a merge-request URL.
/// Other hosts fall back to the GitHub-style compare path (Ross's repos are
/// github.com, so this is the common case).
pub fn new_pr_url(repo: &RepoInfo, branch: &str) -> String {
    let base = repo_url(repo);
    if repo.host.eq_ignore_ascii_case("gitlab.com") {
        format!("{base}/-/merge_requests/new?merge_request%5Bsource_branch%5D={branch}")
    } else {
        format!("{base}/compare/{branch}?expand=1")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn repo() -> RepoInfo {
        RepoInfo {
            host: "github.com".into(),
            owner: "Ross-Ward".into(),
            name: "ClaudeCodeManager".into(),
        }
    }

    #[test]
    fn osc8_wraps_with_the_expected_escape_bytes() {
        let link = osc8("https://example.com", "click");
        assert_eq!(
            link,
            "\u{1b}]8;;https://example.com\u{1b}\\click\u{1b}]8;;\u{1b}\\"
        );
        // The visible text is present and the URL is carried in the escape.
        assert!(link.contains("click"));
        assert!(link.contains("https://example.com"));
    }

    #[test]
    fn repo_and_branch_urls() {
        assert_eq!(
            repo_url(&repo()),
            "https://github.com/Ross-Ward/ClaudeCodeManager"
        );
        assert_eq!(
            branch_url(&repo(), "main"),
            "https://github.com/Ross-Ward/ClaudeCodeManager/tree/main"
        );
    }

    #[test]
    fn new_pr_url_is_github_compare_by_default() {
        assert_eq!(
            new_pr_url(&repo(), "feature"),
            "https://github.com/Ross-Ward/ClaudeCodeManager/compare/feature?expand=1"
        );
    }

    #[test]
    fn new_pr_url_handles_gitlab() {
        let gl = RepoInfo {
            host: "gitlab.com".into(),
            owner: "g".into(),
            name: "p".into(),
        };
        assert_eq!(
            new_pr_url(&gl, "feature"),
            "https://gitlab.com/g/p/-/merge_requests/new?merge_request%5Bsource_branch%5D=feature"
        );
    }
}
