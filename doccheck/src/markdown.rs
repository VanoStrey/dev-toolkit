use std::collections::HashSet;

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct MarkdownLink {
    pub line: usize,
    pub raw_target: String,
    pub path_part: String,
    pub anchor: Option<String>,
}

/// Extracts GitHub-style heading slugs (`# My Heading!` -> `my-heading`)
/// outside fenced code blocks.
pub fn extract_heading_slugs(content: &str) -> HashSet<String> {
    let mut slugs = HashSet::new();
    let mut in_fence = false;

    for raw_line in content.lines() {
        let trimmed = raw_line.trim_start();
        if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
            in_fence = !in_fence;
            continue;
        }
        if in_fence {
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix('#') {
            let heading = rest.trim_start_matches('#').trim();
            if !heading.is_empty() && trimmed.starts_with('#') {
                // Ensure ATX heading has space after `#`s
                let hash_count = trimmed.bytes().take_while(|&b| b == b'#').count();
                if hash_count <= 6 && trimmed.as_bytes().get(hash_count) == Some(&b' ') {
                    slugs.insert(slugify_heading(heading));
                }
            }
        }
    }

    slugs
}

pub fn slugify_heading(heading: &str) -> String {
    let mut out = String::new();
    for ch in heading.trim().chars() {
        if ch.is_alphanumeric() {
            for lc in ch.to_lowercase() {
                out.push(lc);
            }
        } else if ch == ' ' || ch == '-' || ch == '_' {
            out.push('-');
        }
    }
    out.trim_matches('-').to_string()
}

/// Extracts inline Markdown links `[label](target)` outside fenced code blocks
/// and inline `` `code` `` spans, skipping external URLs (`http://`, `https://`, `mailto:`).
pub fn extract_local_links(content: &str) -> Vec<MarkdownLink> {
    let mut links = Vec::new();
    let mut in_fence = false;

    for (idx, raw_line) in content.lines().enumerate() {
        let line_num = idx + 1;
        let trimmed = raw_line.trim_start();
        if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
            in_fence = !in_fence;
            continue;
        }
        if in_fence {
            continue;
        }

        let cleaned = strip_inline_code(raw_line);
        let bytes = cleaned.as_bytes();
        let mut i = 0;
        while i < bytes.len() {
            if bytes[i] == b']' && i + 1 < bytes.len() && bytes[i + 1] == b'(' {
                if let Some(rel_end) = cleaned[i + 2..].find(')') {
                    let raw = cleaned[i + 2..i + 2 + rel_end].trim();
                    let target = raw
                        .split_whitespace()
                        .next()
                        .unwrap_or("")
                        .trim_matches(|c| c == '<' || c == '>');

                    if !target.is_empty() && !is_external_target(target) {
                        let (path_part, anchor) = match target.split_once('#') {
                            Some((p, a)) => (
                                p.to_string(),
                                if a.is_empty() {
                                    None
                                } else {
                                    Some(a.to_string())
                                },
                            ),
                            None => (target.to_string(), None),
                        };
                        links.push(MarkdownLink {
                            line: line_num,
                            raw_target: target.to_string(),
                            path_part,
                            anchor,
                        });
                    }
                    i += 2 + rel_end + 1;
                    continue;
                }
            }
            i += 1;
        }
    }

    links
}

fn is_external_target(target: &str) -> bool {
    let lower = target.to_ascii_lowercase();
    lower.starts_with("http://")
        || lower.starts_with("https://")
        || lower.starts_with("mailto:")
        || lower.starts_with("tel:")
        || lower.starts_with("data:")
}

fn strip_inline_code(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut in_code = false;
    for ch in line.chars() {
        if ch == '`' {
            in_code = !in_code;
        } else if !in_code {
            out.push(ch);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_headings_and_ignores_code_fences() {
        let md = "# Hello World!\n\n```md\n# Not A Heading\n```\n\n## Sub-Section 2\n";
        let slugs = extract_heading_slugs(md);
        assert!(slugs.contains("hello-world"));
        assert!(slugs.contains("sub-section-2"));
        assert!(!slugs.contains("not-a-heading"));
    }

    #[test]
    fn extracts_local_links_and_skips_external_and_inline_code() {
        let md = "See [guide](./docs/setup.md#install) and [web](https://example.com) and `[ignore](x.md)`.\nJump to [top](#hello-world).\n";
        let links = extract_local_links(md);
        assert_eq!(links.len(), 2);
        assert_eq!(links[0].path_part, "./docs/setup.md");
        assert_eq!(links[0].anchor.as_deref(), Some("install"));
        assert_eq!(links[1].path_part, "");
        assert_eq!(links[1].anchor.as_deref(), Some("hello-world"));
    }
}
