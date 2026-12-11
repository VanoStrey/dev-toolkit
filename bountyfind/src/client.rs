use std::process::Command;

use serde_json::Value;

use crate::models::{BountyItem, SourceKind};
use crate::reward::extract_usd_reward;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SourceFilter {
    Github,
    Hn,
    All,
}

#[derive(Debug, Clone)]
pub struct SearchQuery {
    pub language: Option<String>,
    pub source: SourceFilter,
    pub per_page: usize,
}

impl Default for SearchQuery {
    fn default() -> Self {
        Self {
            language: None,
            source: SourceFilter::Github,
            per_page: 30,
        }
    }
}

pub fn fetch_bounties(query: &SearchQuery) -> Result<Vec<BountyItem>, String> {
    let mut items = Vec::new();

    if matches!(query.source, SourceFilter::Github | SourceFilter::All) {
        let gh_url = build_github_url(query);
        let body = curl_get(&gh_url, true)?;
        items.extend(parse_github_search_json(&body)?);
    }

    if matches!(query.source, SourceFilter::Hn | SourceFilter::All) {
        let hn_url = format!(
            "https://hn.algolia.com/api/v1/search_by_date?query=freelance&tags=comment&hitsPerPage={}",
            query.per_page.min(30)
        );
        let body = curl_get(&hn_url, false)?;
        items.extend(parse_hn_search_json(&body)?);
    }

    Ok(items)
}

fn build_github_url(query: &SearchQuery) -> String {
    let mut q = String::from("is:issue+is:open+label:bounty");
    if let Some(lang) = &query.language {
        let clean: String = lang
            .trim()
            .chars()
            .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
            .collect();
        if !clean.is_empty() {
            q.push_str("+language:");
            q.push_str(&clean);
        }
    }
    format!(
        "https://api.github.com/search/issues?q={q}&sort=updated&order=desc&per_page={}",
        query.per_page.clamp(1, 50)
    )
}

fn curl_get(url: &str, github_headers: bool) -> Result<String, String> {
    let mut cmd = Command::new("curl");
    cmd.args([
        "-sS",
        "--fail-with-body",
        "--max-time",
        "12",
        "-H",
        "User-Agent: bountyfind/0.1",
    ]);
    if github_headers {
        cmd.args(["-H", "Accept: application/vnd.github+json"]);
    }
    cmd.arg(url);

    let out = cmd
        .output()
        .map_err(|e| format!("Failed to execute curl: {e}"))?;
    if !out.status.success() {
        let stderr = String::from_utf8_lossy(&out.stderr);
        let stdout = String::from_utf8_lossy(&out.stdout);
        return Err(format!(
            "HTTP request failed ({}): {}{}",
            out.status,
            stderr.trim(),
            if stdout.is_empty() {
                String::new()
            } else {
                format!(" | {}", stdout.chars().take(200).collect::<String>())
            }
        ));
    }
    String::from_utf8(out.stdout).map_err(|e| format!("Invalid UTF-8 response: {e}"))
}

pub fn parse_github_search_json(json_str: &str) -> Result<Vec<BountyItem>, String> {
    let root: Value =
        serde_json::from_str(json_str).map_err(|e| format!("GitHub JSON parse error: {e}"))?;
    let arr = root
        .get("items")
        .and_then(|v| v.as_array())
        .ok_or_else(|| "GitHub response missing 'items' array".to_string())?;

    let mut out = Vec::with_capacity(arr.len());
    for item in arr {
        let title = item
            .get("title")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        let url = item
            .get("html_url")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        if title.is_empty() || url.is_empty() {
            continue;
        }
        let body = item.get("body").and_then(|v| v.as_str()).unwrap_or("");
        let comments = item.get("comments").and_then(|v| v.as_u64()).unwrap_or(0) as u32;
        let updated_at = item
            .get("updated_at")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        let repo_or_origin = item
            .get("repository_url")
            .and_then(|v| v.as_str())
            .and_then(|u| u.strip_prefix("https://api.github.com/repos/"))
            .unwrap_or("github")
            .to_string();
        let labels = item
            .get("labels")
            .and_then(|v| v.as_array())
            .map(|ls| {
                ls.iter()
                    .filter_map(|l| l.get("name").and_then(|n| n.as_str()).map(String::from))
                    .collect()
            })
            .unwrap_or_default();

        let combined = format!("{title}\n{body}");
        if is_spam_bounty(&repo_or_origin, &title) {
            continue;
        }
        let reward_usd = extract_usd_reward(&combined);

        out.push(BountyItem {
            source: SourceKind::GitHubBounty,
            repo_or_origin,
            title,
            url,
            reward_usd,
            comments,
            labels,
            updated_at,
        });
    }
    Ok(out)
}

fn is_spam_bounty(repo: &str, title: &str) -> bool {
    let repo_l = repo.to_ascii_lowercase();
    let title_l = title.to_ascii_lowercase();
    repo_l.contains("bounty-plaza")
        || repo_l.contains("bounty-bot")
        || repo_l.contains("misakanet")
        || repo_l.contains("toyol-digital")
        || repo_l.contains("claude-builders-bounty")
        || title_l.contains("[web3] [bounty")
        || title_l.contains("linked question(s)")
}

pub fn parse_hn_search_json(json_str: &str) -> Result<Vec<BountyItem>, String> {
    let root: Value =
        serde_json::from_str(json_str).map_err(|e| format!("HN JSON parse error: {e}"))?;
    let arr = root
        .get("hits")
        .and_then(|v| v.as_array())
        .ok_or_else(|| "HN response missing 'hits' array".to_string())?;

    let mut out = Vec::with_capacity(arr.len());
    for hit in arr {
        let id = hit.get("objectID").and_then(|v| v.as_str()).unwrap_or("");
        let text = hit
            .get("comment_text")
            .and_then(|v| v.as_str())
            .unwrap_or("");
        if id.is_empty() || text.is_empty() {
            continue;
        }
        let lower = text.to_ascii_lowercase();
        if lower.contains("seeking work")
            || lower.contains("available for hire")
            || lower.contains("looking for work")
        {
            continue;
        }
        let author = hit
            .get("author")
            .and_then(|v| v.as_str())
            .unwrap_or("hn_user");
        let updated_at = hit
            .get("created_at")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        let clean_title: String = text
            .replace("<p>", " ")
            .replace("</p>", " ")
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        let short_title: String = clean_title.chars().take(100).collect();

        out.push(BountyItem {
            source: SourceKind::HackerNews,
            repo_or_origin: format!("hn/{author}"),
            title: short_title,
            url: format!("https://news.ycombinator.com/item?id={id}"),
            reward_usd: extract_usd_reward(text),
            comments: 0,
            labels: vec!["hn-freelance".to_string()],
            updated_at,
        });
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_github_search_payload() {
        let payload = r#"{
          "items": [
            {
              "title": "💎 $500 - Fix streaming parser",
              "html_url": "https://github.com/acme/tool/issues/42",
              "repository_url": "https://api.github.com/repos/acme/tool",
              "comments": 2,
              "updated_at": "2026-12-10T12:00:00Z",
              "labels": [{"name": "bounty"}, {"name": "rust"}],
              "body": "Reward is $500 USD upon merged PR."
            }
          ]
        }"#;
        let items = parse_github_search_json(payload).unwrap();
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].repo_or_origin, "acme/tool");
        assert_eq!(items[0].reward_usd, Some(500));
        assert_eq!(items[0].comments, 2);
        assert_eq!(items[0].labels, vec!["bounty", "rust"]);
    }

    #[test]
    fn parses_hn_algolia_payload() {
        let payload = r#"{
          "hits": [
            {
              "objectID": "999888",
              "author": "founder",
              "created_at": "2026-12-10T10:00:00Z",
              "comment_text": "Looking for Rust freelance contractor, budget $2k."
            }
          ]
        }"#;
        let items = parse_hn_search_json(payload).unwrap();
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].reward_usd, Some(2000));
        assert_eq!(items[0].url, "https://news.ycombinator.com/item?id=999888");
    }

    #[test]
    fn filters_known_spam_bounty_farms() {
        assert!(is_spam_bounty("zhangjiayang6835-cyber/bounty-plaza", "[Bounty] Fix"));
        assert!(is_spam_bounty("Ikalus1988/MisakaNet", "[Bounty] answer 2 linked question(s)"));
        assert!(!is_spam_bounty("jenkinsci/build-monitor-plugin", "Support Multibranch [$15]"));
    }
}
