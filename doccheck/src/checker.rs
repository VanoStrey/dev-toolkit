use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

use crate::markdown::{extract_heading_slugs, extract_local_links};

const SKIP_DIRS: &[&str] = &[
    ".git",
    "node_modules",
    "target",
    "dist",
    "build",
    ".next",
    "__pycache__",
    ".venv",
    "venv",
];

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum BrokenReason {
    MissingTarget,
    MissingAnchor,
    EmptyTarget,
}

impl BrokenReason {
    pub fn as_str(&self) -> &'static str {
        match self {
            BrokenReason::MissingTarget => "missing target",
            BrokenReason::MissingAnchor => "missing anchor",
            BrokenReason::EmptyTarget => "empty target",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct BrokenLink {
    pub file: String,
    pub line: usize,
    pub raw_target: String,
    pub reason: BrokenReason,
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct CheckReport {
    pub root: String,
    pub files_scanned: usize,
    pub links_checked: usize,
    pub broken_links: Vec<BrokenLink>,
}

pub fn check_repository(root: &Path) -> std::io::Result<CheckReport> {
    let mut md_files = Vec::new();
    collect_markdown_files(root, &mut md_files)?;
    md_files.sort();

    let mut slug_cache: HashMap<PathBuf, HashSet<String>> = HashMap::new();
    let mut contents: Vec<(PathBuf, String)> = Vec::with_capacity(md_files.len());

    for path in &md_files {
        if let Ok(text) = fs::read_to_string(path) {
            let slugs = extract_heading_slugs(&text);
            let key = canonical_or_self(path);
            slug_cache.insert(key, slugs);
            contents.push((path.clone(), text));
        }
    }

    let mut links_checked = 0usize;
    let mut broken_links = Vec::new();

    for (path, text) in &contents {
        let rel_file = path
            .strip_prefix(root)
            .unwrap_or(path)
            .to_string_lossy()
            .to_string();
        let parent = path.parent().unwrap_or(root);
        let self_key = canonical_or_self(path);

        for link in extract_local_links(text) {
            links_checked += 1;

            if link.path_part.is_empty() {
                let Some(anchor) = &link.anchor else {
                    broken_links.push(BrokenLink {
                        file: rel_file.clone(),
                        line: link.line,
                        raw_target: link.raw_target,
                        reason: BrokenReason::EmptyTarget,
                    });
                    continue;
                };
                let norm_anchor = anchor.to_lowercase();
                let has_anchor = slug_cache
                    .get(&self_key)
                    .map(|s| s.contains(&norm_anchor))
                    .unwrap_or(false);
                if !has_anchor {
                    broken_links.push(BrokenLink {
                        file: rel_file.clone(),
                        line: link.line,
                        raw_target: link.raw_target,
                        reason: BrokenReason::MissingAnchor,
                    });
                }
                continue;
            }

            let target_path = if let Some(abs) = link.path_part.strip_prefix("file://") {
                PathBuf::from(abs)
            } else if link.path_part.starts_with('/') {
                root.join(link.path_part.trim_start_matches('/'))
            } else {
                parent.join(&link.path_part)
            };

            if !target_path.exists() {
                broken_links.push(BrokenLink {
                    file: rel_file.clone(),
                    line: link.line,
                    raw_target: link.raw_target,
                    reason: BrokenReason::MissingTarget,
                });
                continue;
            }

            if let Some(anchor) = &link.anchor {
                if is_markdown_path(&target_path) {
                    let target_key = canonical_or_self(&target_path);
                    let slugs = if let Some(cached) = slug_cache.get(&target_key) {
                        Some(cached)
                    } else if let Ok(target_text) = fs::read_to_string(&target_path) {
                        slug_cache.insert(target_key.clone(), extract_heading_slugs(&target_text));
                        slug_cache.get(&target_key)
                    } else {
                        None
                    };
                    let norm_anchor = anchor.to_lowercase();
                    if !slugs.map(|s| s.contains(&norm_anchor)).unwrap_or(false) {
                        broken_links.push(BrokenLink {
                            file: rel_file.clone(),
                            line: link.line,
                            raw_target: link.raw_target,
                            reason: BrokenReason::MissingAnchor,
                        });
                    }
                }
            }
        }
    }

    Ok(CheckReport {
        root: root.to_string_lossy().to_string(),
        files_scanned: contents.len(),
        links_checked,
        broken_links,
    })
}

fn collect_markdown_files(dir: &Path, out: &mut Vec<PathBuf>) -> std::io::Result<()> {
    let entries = match fs::read_dir(dir) {
        Ok(e) => e,
        Err(_) => return Ok(()),
    };

    for entry in entries.filter_map(Result::ok) {
        let path = entry.path();
        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
        if path.is_dir() {
            if !SKIP_DIRS.contains(&name) {
                collect_markdown_files(&path, out)?;
            }
        } else if is_markdown_path(&path) {
            out.push(path);
        }
    }

    Ok(())
}

fn is_markdown_path(path: &Path) -> bool {
    matches!(
        path.extension().and_then(|e| e.to_str()),
        Some("md" | "markdown" | "MD")
    )
}

fn canonical_or_self(path: &Path) -> PathBuf {
    fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp_dir(label: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("doccheck_{label}_{nanos}"));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn validates_relative_links_and_anchors() {
        let root = temp_dir("links");
        fs::create_dir_all(root.join("docs")).unwrap();
        fs::write(
            root.join("README.md"),
            "# Intro\nSee [guide](docs/guide.md#setup) and [missing](docs/nope.md) and [bad](#nope).\n",
        )
        .unwrap();
        fs::write(
            root.join("docs/guide.md"),
            "# Setup\nBack to [root](/README.md#intro) or [bad anchor](/README.md#missing).\n",
        )
        .unwrap();

        let report = check_repository(&root).unwrap();
        assert_eq!(report.files_scanned, 2);
        assert_eq!(report.links_checked, 5);
        assert_eq!(report.broken_links.len(), 3);
        assert_eq!(report.broken_links[0].reason, BrokenReason::MissingTarget);
        assert_eq!(report.broken_links[1].reason, BrokenReason::MissingAnchor);
        assert_eq!(report.broken_links[2].reason, BrokenReason::MissingAnchor);

        let _ = fs::remove_dir_all(&root);
    }
}
