use std::io::{Read, Write};
use std::net::TcpListener;
use std::process::Command;
use std::thread;

fn bin() -> Command {
    Command::new(env!("CARGO_BIN_EXE_httpcheck"))
}

fn spawn_one_shot_server(status_line: &str, body: &'static str) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let status = status_line.to_string();

    thread::spawn(move || {
        if let Ok((mut stream, _)) = listener.accept() {
            let mut buf = [0u8; 1024];
            let _ = stream.read(&mut buf);
            let resp = format!(
                "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
            let _ = stream.write_all(resp.as_bytes());
        }
    });

    format!("http://127.0.0.1:{}/health", addr.port())
}

#[test]
fn help_exits_zero() {
    let out = bin().arg("--help").output().unwrap();
    assert!(out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("USAGE:"));
    assert!(stdout.contains("--json-path"));
}

#[test]
fn passes_against_local_http_server() {
    let url = spawn_one_shot_server("200 OK", r#"{"status":"ok","version":2}"#);
    let out = bin()
        .args([
            "--status",
            "200",
            "--max-ms",
            "2000",
            "--json-path",
            "status",
            "--json-eq",
            "ok",
            "--json",
            &url,
        ])
        .output()
        .unwrap();
    assert!(out.status.success());
    let v: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(v["passed"], 1);
    assert_eq!(v["failed"], 0);
}

#[test]
fn fails_with_exit_2_on_status_mismatch() {
    let url = spawn_one_shot_server("503 Service Unavailable", r#"{"status":"down"}"#);
    let out = bin()
        .args(["--status", "200", &url])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(2));
}
