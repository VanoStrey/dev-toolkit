use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum FindingKind {
    KnownPrefix,
    PrivateKey,
    HighEntropy,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct SecretFinding {
    pub file: String,
    pub line: usize,
    pub kind: FindingKind,
    pub detail: String,
    pub preview: String,
}

const KNOWN_PREFIXES: &[(&str, &str)] = &[
    ("AKIA", "AWS Access Key ID"),
    ("ghp_", "GitHub Personal Access Token"),
    ("gho_", "GitHub OAuth Token"),
    ("github_pat_", "GitHub Fine-Grained PAT"),
    ("sk_live_", "Stripe Live Secret Key"),
    ("sk-proj-", "OpenAI Project Key"),
    ("xoxb-", "Slack Bot Token"),
    ("xoxp-", "Slack User Token"),
    ("AIza", "Google API Key"),
];

pub fn scan_text_for_secrets(file: &str, content: &str) -> Vec<SecretFinding> {
    let mut findings = Vec::new();

    for (idx, line) in content.lines().enumerate() {
        let line_num = idx + 1;
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }

        if trimmed.contains("PRIVATE KEY-----") {
            findings.push(SecretFinding {
                file: file.to_string(),
                line: line_num,
                kind: FindingKind::PrivateKey,
                detail: "PEM private key header".to_string(),
                preview: mask_preview(trimmed),
            });
            continue;
        }

        let mut matched_prefix = false;
        for &(prefix, label) in KNOWN_PREFIXES {
            if let Some(pos) = trimmed.find(prefix) {
                let token = &trimmed[pos..];
                let token_end = token
                    .find(|c: char| c.is_whitespace() || matches!(c, '"' | '\'' | ',' | ';'))
                    .unwrap_or(token.len());
                if token_end >= prefix.len() + 8 {
                    findings.push(SecretFinding {
                        file: file.to_string(),
                        line: line_num,
                        kind: FindingKind::KnownPrefix,
                        detail: label.to_string(),
                        preview: mask_preview(&token[..token_end]),
                    });
                    matched_prefix = true;
                    break;
                }
            }
        }
        if matched_prefix {
            continue;
        }

        // Check `KEY=value` or `KEY: "value"` style high-entropy secrets
        if let Some((lhs, rhs)) = split_assignment(trimmed) {
            let lhs_upper = lhs.to_ascii_uppercase();
            let looks_sensitive_name = lhs_upper.contains("SECRET")
                || lhs_upper.contains("TOKEN")
                || lhs_upper.contains("PASSWORD")
                || lhs_upper.contains("API_KEY")
                || lhs_upper.contains("PRIVATE_KEY");
            let val = rhs.trim_matches(|c: char| matches!(c, '"' | '\'' | ',' | ';'));

            if looks_sensitive_name
                && val.len() >= 20
                && !is_placeholder(val)
                && shannon_entropy(val) >= 3.5
            {
                findings.push(SecretFinding {
                    file: file.to_string(),
                    line: line_num,
                    kind: FindingKind::HighEntropy,
                    detail: format!("High-entropy value for sensitive key '{lhs}'"),
                    preview: mask_preview(val),
                });
            }
        }
    }

    findings
}

pub fn shannon_entropy(s: &str) -> f64 {
    if s.is_empty() {
        return 0.0;
    }
    let mut counts: HashMap<u8, usize> = HashMap::new();
    for b in s.bytes() {
        *counts.entry(b).or_insert(0) += 1;
    }
    let len = s.len() as f64;
    counts.values().fold(0.0, |acc, &c| {
        let p = c as f64 / len;
        acc - p * p.log2()
    })
}

fn split_assignment(line: &str) -> Option<(&str, &str)> {
    if let Some((l, r)) = line.split_once('=') {
        let k = l.trim().strip_prefix("export ").unwrap_or(l.trim()).trim();
        if !k.is_empty() && !k.contains(' ') {
            return Some((k, r.trim()));
        }
    }
    if let Some((l, r)) = line.split_once(':') {
        let k = l.trim().trim_matches(|c| matches!(c, '"' | '\''));
        if !k.is_empty() && !k.contains(' ') {
            return Some((k, r.trim()));
        }
    }
    None
}

fn is_placeholder(val: &str) -> bool {
    let lower = val.to_ascii_lowercase();
    lower.contains("example")
        || lower.contains("placeholder")
        || lower.contains("changeme")
        || lower.contains("your_")
        || lower.starts_with("${")
        || lower.starts_with('<')
        || val.chars().all(|c| c == 'x' || c == 'X' || c == '*')
}

fn mask_preview(secret: &str) -> String {
    let chars: Vec<char> = secret.chars().collect();
    if chars.len() <= 8 {
        return "***".to_string();
    }
    let head: String = chars[..4].iter().collect();
    let tail: String = chars[chars.len() - 4..].iter().collect();
    format!("{head}...{tail}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_known_prefix_and_masks_preview() {
        let sample = "GITHUB_TOKEN=ghp_1234567890abcdef1234567890abcdef1234\n";
        let hits = scan_text_for_secrets(".env", sample);
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].kind, FindingKind::KnownPrefix);
        assert_eq!(hits[0].preview, "ghp_...1234");
    }

    #[test]
    fn ignores_placeholders_and_flags_high_entropy_secrets() {
        let sample = concat!(
            "API_SECRET=\"your_placeholder_secret_value_here\"\n",
            "JWT_SECRET=\"k9Vm2xP8qL4zR7wN1cT6bY3hF5jD0sA\"\n",
        );
        let hits = scan_text_for_secrets("config.ts", sample);
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].kind, FindingKind::HighEntropy);
        assert_eq!(hits[0].line, 2);
    }
}
