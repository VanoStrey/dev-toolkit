use std::io::Write;
use std::process::{Command, Stdio};

fn bin() -> Command {
    Command::new(env!("CARGO_BIN_EXE_loglens"))
}

#[test]
fn help_exits_zero() {
    let out = bin().arg("--help").output().unwrap();
    assert!(out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("USAGE:"));
    assert!(stdout.contains("--fail-on-error"));
}

#[test]
fn analyzes_file_with_json_output_and_fail_on_error() {
    let mut path = std::env::temp_dir();
    path.push(format!("loglens_test_{}.jsonl", std::process::id()));
    let sample = concat!(
        r#"{"timestamp":"2026-12-11T03:00:00Z","level":"info","msg":"started","route":"/health","latency_ms":2.0}"#,
        "\n",
        r#"{"timestamp":"2026-12-11T03:00:01Z","level":"error","msg":"db timeout for user 101","route":"/api/users","latency_ms":150.0}"#,
        "\n",
        r#"{"timestamp":"2026-12-11T03:00:02Z","level":"error","msg":"db timeout for user 202","route":"/api/users","latency_ms":250.0}"#,
        "\n",
        "2026-12-11 WARN fallback plain text line\n"
    );
    std::fs::write(&path, sample).unwrap();

    let out = bin()
        .args(["--json", "--fail-on-error", path.to_str().unwrap()])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(2));
    let v: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(v["total_lines"], 4);
    assert_eq!(v["json_lines"], 3);
    assert_eq!(v["text_lines"], 1);
    assert_eq!(v["level_counts"]["error"], 2);
    assert_eq!(v["top_clusters"][0]["signature"], "db timeout for user <NUM>");
    assert_eq!(v["top_clusters"][0]["count"], 2);

    // Filtering out errors should exit 0 even with --fail-on-error
    let out_info = bin()
        .args([
            "--level",
            "info",
            "--fail-on-error",
            path.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(out_info.status.success());

    let _ = std::fs::remove_file(&path);
}

#[test]
fn reads_stdin_and_applies_grep() {
    let mut child = bin()
        .args(["--grep", "checkout", "-"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();

    {
        let stdin = child.stdin.as_mut().unwrap();
        writeln!(
            stdin,
            r#"{{"level":"error","msg":"payment failed","route":"/checkout","latency_ms":42.0}}"#
        )
        .unwrap();
        writeln!(
            stdin,
            r#"{{"level":"error","msg":"cache miss","route":"/catalog","latency_ms":5.0}}"#
        )
        .unwrap();
    }

    let out = child.wait_with_output().unwrap();
    assert!(out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("1 lines"));
    assert!(stdout.contains("payment failed"));
    assert!(!stdout.contains("cache miss"));
}

#[test]
fn missing_file_exits_one() {
    let out = bin().arg("/nonexistent/path/to/loglens_missing.log").output().unwrap();
    assert_eq!(out.status.code(), Some(1));
}
