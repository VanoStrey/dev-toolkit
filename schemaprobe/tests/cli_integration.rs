use std::io::Write;
use std::process::{Command, Stdio};

fn bin() -> Command {
    Command::new(env!("CARGO_BIN_EXE_schemaprobe"))
}

#[test]
fn help_exits_zero() {
    let out = bin().arg("--help").output().unwrap();
    assert!(out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("USAGE:"));
    assert!(stdout.contains("--rust"));
}

#[test]
fn infers_ts_and_rust_from_jsonl_stdin() {
    let jsonl = concat!(
        r#"{"id":1,"name":"alpha"}"#,
        "\n",
        r#"{"id":2,"name":"beta","latency_ms":12.5}"#,
        "\n"
    );

    let mut child_ts = bin()
        .args(["--ts", "--name", "LogItem", "-"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    child_ts
        .stdin
        .as_mut()
        .unwrap()
        .write_all(jsonl.as_bytes())
        .unwrap();
    let out_ts = child_ts.wait_with_output().unwrap();
    assert!(out_ts.status.success());
    let ts_str = String::from_utf8_lossy(&out_ts.stdout);
    assert!(ts_str.contains("export interface LogItem"));
    assert!(ts_str.contains("latency_ms?: number;"));

    let mut child_rs = bin()
        .args(["--rust", "--name", "LogItem", "-"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    child_rs
        .stdin
        .as_mut()
        .unwrap()
        .write_all(jsonl.as_bytes())
        .unwrap();
    let out_rs = child_rs.wait_with_output().unwrap();
    assert!(out_rs.status.success());
    let rs_str = String::from_utf8_lossy(&out_rs.stdout);
    assert!(rs_str.contains("pub struct LogItem"));
    assert!(rs_str.contains("pub latency_ms: Option<f64>,"));
}
