use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use crate::secrets::{scan_text_for_secrets, SecretFinding};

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

const CODE_EXTS: &[&str] = &[
    "rs", "ts", "tsx", "js", "jsx", "mjs", "cjs", "py", "go", "sh", "bash", "zsh", "yml",
    "yaml", "toml",
];

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct EnvReference {
    pub file: String,
    pub line: usize,
}

#[derive(Debug, Default)]
pub struct ScanResult {
    pub files_scanned: usize,
    pub references: BTreeMap<String, Vec<EnvReference>>,
    pub secret_findings: Vec<SecretFinding>,
}

pub fn scan_directory(root: &Path, check_secrets: bool) -> std::io::Result<ScanResult> {
    let mut result = ScanResult::default();
    walk_dir(root, root, check_secrets, &mut result)?;
    Ok(result)
}

fn walk_dir(
    root: &Path,
    dir: &Path,
    check_secrets: bool,
    result: &mut ScanResult,
) -> std::io::Result<()> {
    let entries = match fs::read_dir(dir) {
        Ok(e) => e,
        Err(_) => return Ok(()),
    };

    let mut paths: Vec<_> = entries.filter_map(Result::ok).map(|e| e.path()).collect();
    paths.sort();

    for path in paths {
        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
        if path.is_dir() {
            if !SKIP_DIRS.contains(&name) {
                walk_dir(root, &path, check_secrets, result)?;
            }
            continue;
        }

        let is_dotenv_file = name == ".env" || name.starts_with(".env.");
        let is_example = name == ".env.example" || name == ".env.template" || name == ".env.sample";
        let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
        let is_code = CODE_EXTS.contains(&ext);

        if !is_code && !is_example {
            continue;
        }

        let Ok(content) = fs::read_to_string(&path) else {
            continue;
        };

        let rel = path
            .strip_prefix(root)
            .unwrap_or(&path)
            .to_string_lossy()
            .to_string();

        result.files_scanned += 1;

        if is_code {
            extract_refs_from_text(&rel, &content, &mut result.references);
        }

        // Scan source code and `.env.example` for leaked secrets, but skip local `.env`
        if check_secrets && (!is_dotenv_file || is_example) {
            result
                .secret_findings
                .extend(scan_text_for_secrets(&rel, &content));
        }
    }

    Ok(())
}

pub fn extract_refs_from_text(
    file: &str,
    content: &str,
    refs: &mut BTreeMap<String, Vec<EnvReference>>,
) {
    for (idx, line) in content.lines().enumerate() {
        let line_num = idx + 1;
        for key in extract_line_env_keys(line) {
            refs.entry(key).or_default().push(EnvReference {
                file: file.to_string(),
                line: line_num,
            });
        }
    }
}

fn extract_line_env_keys(line: &str) -> Vec<String> {
    let mut keys = Vec::new();

    // Dot-access patterns: process.env.KEY, import.meta.env.KEY
    for prefix in ["process.env.", "import.meta.env."] {
        collect_ident_after(line, prefix, &mut keys);
    }

    // Call / bracket patterns with quoted key
    for prefix in [
        "process.env[",
        "std::env::var(",
        "env::var(",
        "env::var_os(",
        "option_env!(",
        "env!(",
        "os.getenv(",
        "os.environ.get(",
        "os.environ[",
        "os.Getenv(",
        "os.LookupEnv(",
    ] {
        collect_quoted_after(line, prefix, &mut keys);
    }

    // Shell / template `${KEY}` or `${KEY:-default}`
    let mut rest = line;
    while let Some(pos) = rest.find("${") {
        let after = &rest[pos + 2..];
        let key_end = after
            .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
            .unwrap_or(after.len());
        let candidate = &after[..key_end];
        if is_uppercase_env_name(candidate) {
            push_unique(&mut keys, candidate);
        }
        rest = after;
    }

    keys
}

fn collect_ident_after(line: &str, prefix: &str, out: &mut Vec<String>) {
    let mut rest = line;
    while let Some(pos) = rest.find(prefix) {
        let after = &rest[pos + prefix.len()..];
        let end = after
            .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
            .unwrap_or(after.len());
        let candidate = &after[..end];
        if is_uppercase_env_name(candidate) {
            push_unique(out, candidate);
        }
        rest = after;
    }
}

fn collect_quoted_after(line: &str, prefix: &str, out: &mut Vec<String>) {
    let mut rest = line;
    while let Some(pos) = rest.find(prefix) {
        let after = rest[pos + prefix.len()..].trim_start();
        if let Some(quote) = after.chars().next().filter(|&c| c == '"' || c == '\'') {
            let inner = &after[1..];
            if let Some(end_q) = inner.find(quote) {
                let candidate = &inner[..end_q];
                if is_uppercase_env_name(candidate) {
                    push_unique(out, candidate);
                }
            }
        }
        rest = &rest[pos + prefix.len()..];
    }
}

fn is_uppercase_env_name(s: &str) -> bool {
    let mut chars = s.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    s.len() >= 2
        && first.is_ascii_uppercase()
        && chars.all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_')
}

fn push_unique(out: &mut Vec<String>, key: &str) {
    if !out.iter().any(|k| k == key) {
        out.push(key.to_string());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_env_vars_across_languages() {
        let sample = r#"
const url = process.env.DATABASE_URL;
const mode = import.meta.env.VITE_API_BASE;
let key = std::env::var("OPENAI_API_KEY").unwrap();
val = os.environ['REDIS_HOST']
port = os.getenv("PORT")
echo "${APP_ENV:-prod}"
"#;
        let mut refs = BTreeMap::new();
        extract_refs_from_text("app.ts", sample, &mut refs);
        for expected in [
            "DATABASE_URL",
            "VITE_API_BASE",
            "OPENAI_API_KEY",
            "REDIS_HOST",
            "PORT",
            "APP_ENV",
        ] {
            assert!(refs.contains_key(expected), "missing {expected}");
        }
    }
}
