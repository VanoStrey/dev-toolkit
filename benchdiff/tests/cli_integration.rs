use std::process::Command;

fn bin() -> Command {
    Command::new(env!("CARGO_BIN_EXE_benchdiff"))
}

#[test]
fn help_exits_zero() {
    let out = bin().arg("--help").output().unwrap();
    assert!(out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("USAGE:"));
    assert!(stdout.contains("--fail-on-regression"));
}

#[test]
fn compares_commands_in_json_and_detects_regression_exit_2() {
    let out = bin()
        .args([
            "--warmup",
            "1",
            "--runs",
            "4",
            "--json",
            "--fail-on-regression",
            "true",
            "sleep 0.025",
        ])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(2));

    let v: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(v["warmup"], 1);
    assert_eq!(v["runs"], 4);
    assert_eq!(v["benchmarks"].as_array().unwrap().len(), 2);
    assert_eq!(v["comparisons"][0]["comparison"]["verdict"], "slower");
}

#[test]
fn markdown_output_contains_table() {
    let out = bin()
        .args(["--warmup", "0", "--runs", "3", "--markdown", "true", "true"])
        .output()
        .unwrap();
    assert!(out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("| Command |"));
    assert!(stdout.contains("| --- |"));
}
