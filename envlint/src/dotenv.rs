use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct EnvEntry {
    pub key: String,
    pub value: String,
    pub line: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct DotEnvFile {
    pub entries: BTreeMap<String, EnvEntry>,
    pub duplicates: Vec<(String, usize)>,
}

/// Parses `.env` / `.env.example` content, supporting `export KEY=VAL`,
/// single/double quotes, `#` comments, and tracking duplicate keys.
pub fn parse_dotenv(content: &str) -> DotEnvFile {
    let mut entries: BTreeMap<String, EnvEntry> = BTreeMap::new();
    let mut duplicates = Vec::new();

    for (idx, raw_line) in content.lines().enumerate() {
        let line_num = idx + 1;
        let trimmed = raw_line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }

        let without_export = trimmed
            .strip_prefix("export ")
            .map(str::trim_start)
            .unwrap_or(trimmed);

        let Some((raw_key, raw_val)) = without_export.split_once('=') else {
            continue;
        };

        let key = raw_key.trim();
        if !is_valid_env_key(key) {
            continue;
        }

        let value = parse_value(raw_val.trim());
        if entries.contains_key(key) {
            duplicates.push((key.to_string(), line_num));
        }
        entries.insert(
            key.to_string(),
            EnvEntry {
                key: key.to_string(),
                value,
                line: line_num,
            },
        );
    }

    DotEnvFile {
        entries,
        duplicates,
    }
}

fn is_valid_env_key(key: &str) -> bool {
    !key.is_empty()
        && key
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_')
}

fn parse_value(raw: &str) -> String {
    if raw.len() >= 2 && raw.starts_with('"') && raw.ends_with('"') {
        let inner = &raw[1..raw.len() - 1];
        return inner
            .replace("\\n", "\n")
            .replace("\\r", "\r")
            .replace("\\t", "\t")
            .replace("\\\"", "\"");
    }
    if raw.len() >= 2 && raw.starts_with('\'') && raw.ends_with('\'') {
        return raw[1..raw.len() - 1].to_string();
    }
    // Strip unquoted inline comment (`FOO=bar # comment`)
    if let Some((before_comment, _)) = raw.split_once(" #") {
        return before_comment.trim_end().to_string();
    }
    raw.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_standard_and_exported_entries() {
        let src = r#"
# Database
export DB_HOST=localhost
DB_PORT=5432 # default port
API_KEY="secret\"value"
SINGLE='raw # not comment'
EMPTY=
"#;
        let parsed = parse_dotenv(src);
        assert_eq!(parsed.entries["DB_HOST"].value, "localhost");
        assert_eq!(parsed.entries["DB_PORT"].value, "5432");
        assert_eq!(parsed.entries["API_KEY"].value, "secret\"value");
        assert_eq!(parsed.entries["SINGLE"].value, "raw # not comment");
        assert_eq!(parsed.entries["EMPTY"].value, "");
        assert!(parsed.duplicates.is_empty());
    }

    #[test]
    fn records_duplicate_keys() {
        let src = "FOO=1\nBAR=2\nFOO=3\n";
        let parsed = parse_dotenv(src);
        assert_eq!(parsed.entries["FOO"].value, "3");
        assert_eq!(parsed.duplicates, vec![("FOO".to_string(), 3)]);
    }
}
