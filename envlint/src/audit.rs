use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use crate::dotenv::{parse_dotenv, DotEnvFile};
use crate::scanner::{scan_directory, ScanResult};
use crate::secrets::SecretFinding;

#[derive(Debug, Clone, serde::Serialize)]
pub struct AuditReport {
    pub root: String,
    pub has_dotenv: bool,
    pub has_example: bool,
    pub files_scanned: usize,
    pub code_vars_found: usize,
    pub missing_in_env: Vec<String>,
    pub undocumented_in_example: Vec<String>,
    pub unused_in_code: Vec<String>,
    pub empty_in_env: Vec<String>,
    pub duplicate_keys: Vec<(String, usize)>,
    pub secret_findings: Vec<SecretFinding>,
}

impl AuditReport {
    pub fn has_critical_issues(&self) -> bool {
        !self.secret_findings.is_empty()
            || !self.duplicate_keys.is_empty()
            || (self.has_dotenv && !self.missing_in_env.is_empty())
    }
}

pub fn run_audit(
    root: &Path,
    env_path: &Path,
    example_path: &Path,
    check_secrets: bool,
) -> std::io::Result<AuditReport> {
    let dotenv = read_dotenv_if_exists(env_path);
    let example = read_dotenv_if_exists(example_path);
    let scan = scan_directory(root, check_secrets)?;

    Ok(build_report(
        root.to_string_lossy().to_string(),
        dotenv,
        example,
        scan,
    ))
}

pub fn build_report(
    root: String,
    dotenv: Option<DotEnvFile>,
    example: Option<DotEnvFile>,
    scan: ScanResult,
) -> AuditReport {
    let has_dotenv = dotenv.is_some();
    let has_example = example.is_some();

    let env_keys: BTreeSet<String> = dotenv
        .as_ref()
        .map(|d| d.entries.keys().cloned().collect())
        .unwrap_or_default();

    let example_keys: BTreeSet<String> = example
        .as_ref()
        .map(|d| d.entries.keys().cloned().collect())
        .unwrap_or_default();

    let code_keys: BTreeSet<String> = scan.references.keys().cloned().collect();

    let mut missing_in_env = Vec::new();
    if has_dotenv {
        for key in example_keys.union(&code_keys) {
            if !env_keys.contains(key) {
                missing_in_env.push(key.clone());
            }
        }
    }

    let mut undocumented_in_example = Vec::new();
    if has_example {
        for key in env_keys.union(&code_keys) {
            if !example_keys.contains(key) {
                undocumented_in_example.push(key.clone());
            }
        }
    }

    let mut unused_in_code = Vec::new();
    for key in env_keys.union(&example_keys) {
        if !code_keys.contains(key) {
            unused_in_code.push(key.clone());
        }
    }

    let empty_in_env: Vec<String> = dotenv
        .as_ref()
        .map(|d| {
            d.entries
                .values()
                .filter(|e| e.value.is_empty())
                .map(|e| e.key.clone())
                .collect()
        })
        .unwrap_or_default();

    let mut duplicate_keys = Vec::new();
    if let Some(d) = &dotenv {
        duplicate_keys.extend(d.duplicates.clone());
    }
    if let Some(ex) = &example {
        duplicate_keys.extend(ex.duplicates.clone());
    }

    AuditReport {
        root,
        has_dotenv,
        has_example,
        files_scanned: scan.files_scanned,
        code_vars_found: code_keys.len(),
        missing_in_env,
        undocumented_in_example,
        unused_in_code,
        empty_in_env,
        duplicate_keys,
        secret_findings: scan.secret_findings,
    }
}

fn read_dotenv_if_exists(path: &Path) -> Option<DotEnvFile> {
    let content = fs::read_to_string(path).ok()?;
    Some(parse_dotenv(&content))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scanner::EnvReference;
    use std::collections::BTreeMap;

    #[test]
    fn reconciles_env_example_and_code_refs() {
        let dotenv = parse_dotenv("DATABASE_URL=postgres://localhost/db\nOLD_FLAG=1\nEMPTY_VAR=\n");
        let example = parse_dotenv("DATABASE_URL=\nREDIS_URL=\n");
        let mut references = BTreeMap::new();
        references.insert(
            "DATABASE_URL".to_string(),
            vec![EnvReference {
                file: "src/db.ts".to_string(),
                line: 4,
            }],
        );
        references.insert(
            "REDIS_URL".to_string(),
            vec![EnvReference {
                file: "src/cache.ts".to_string(),
                line: 2,
            }],
        );
        references.insert(
            "JWT_SECRET".to_string(),
            vec![EnvReference {
                file: "src/auth.ts".to_string(),
                line: 9,
            }],
        );

        let report = build_report(
            ".".to_string(),
            Some(dotenv),
            Some(example),
            ScanResult {
                files_scanned: 3,
                references,
                secret_findings: vec![],
            },
        );

        assert_eq!(report.missing_in_env, vec!["JWT_SECRET", "REDIS_URL"]);
        assert_eq!(
            report.undocumented_in_example,
            vec!["EMPTY_VAR", "JWT_SECRET", "OLD_FLAG"]
        );
        assert_eq!(report.unused_in_code, vec!["EMPTY_VAR", "OLD_FLAG"]);
        assert_eq!(report.empty_in_env, vec!["EMPTY_VAR"]);
        assert!(report.has_critical_issues());
    }
}
