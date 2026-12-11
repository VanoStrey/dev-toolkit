use std::fs;
use std::path::Path;
use std::process::Command;
use std::time::Instant;

use crate::spec::{evaluate_response, CheckOutcome, EndpointSpec};

const STATUS_MARKER: &str = "\n__HTTPCHECK_STATUS__:";

pub fn load_specs_from_file(path: &Path) -> Result<Vec<EndpointSpec>, String> {
    let raw = fs::read_to_string(path)
        .map_err(|e| format!("failed to read '{}': {e}", path.display()))?;
    serde_json::from_str::<Vec<EndpointSpec>>(&raw)
        .map_err(|e| format!("failed to parse '{}': {e}", path.display()))
}

pub fn run_probe(spec: &EndpointSpec, timeout_secs: u64) -> CheckOutcome {
    let timeout_str = timeout_secs.max(1).to_string();
    let method = if spec.method.trim().is_empty() {
        "GET"
    } else {
        spec.method.trim()
    };

    let start = Instant::now();
    let out = Command::new("curl")
        .args([
            "-sS",
            "--max-time",
            &timeout_str,
            "-X",
            method,
            "-w",
            "\n__HTTPCHECK_STATUS__:%{http_code}",
            &spec.url,
        ])
        .output();
    let elapsed_ms = start.elapsed().as_secs_f64() * 1000.0;

    let output = match out {
        Ok(o) => o,
        Err(e) => {
            return CheckOutcome {
                url: spec.url.clone(),
                ok: false,
                status: 0,
                elapsed_ms,
                errors: vec![format!("failed to execute curl: {e}")],
            };
        }
    };

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        return CheckOutcome {
            url: spec.url.clone(),
            ok: false,
            status: 0,
            elapsed_ms,
            errors: vec![if stderr.is_empty() {
                format!("curl exited with {}", output.status)
            } else {
                stderr
            }],
        };
    }

    let raw_stdout = String::from_utf8_lossy(&output.stdout);
    match parse_curl_output(&raw_stdout) {
        Some((body, status)) => evaluate_response(spec, status, elapsed_ms, body),
        None => CheckOutcome {
            url: spec.url.clone(),
            ok: false,
            status: 0,
            elapsed_ms,
            errors: vec!["failed to parse HTTP status marker from curl output".to_string()],
        },
    }
}

pub fn parse_curl_output(stdout: &str) -> Option<(&str, u16)> {
    let (body, status_str) = stdout.rsplit_once(STATUS_MARKER)?;
    let status = status_str.trim().parse::<u16>().ok()?;
    Some((body, status))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_body_and_status_marker() {
        let raw = "{\"ok\":true}\n__HTTPCHECK_STATUS__:200";
        let (body, status) = parse_curl_output(raw).unwrap();
        assert_eq!(body, "{\"ok\":true}");
        assert_eq!(status, 200);
    }

    #[test]
    fn loads_specs_from_json_array() {
        let dir = std::env::temp_dir();
        let path = dir.join("httpcheck_specs_test.json");
        fs::write(
            &path,
            r#"[{"url":"http://127.0.0.1:8080/health","expect_status":200,"max_ms":150}]"#,
        )
        .unwrap();
        let specs = load_specs_from_file(&path).unwrap();
        assert_eq!(specs.len(), 1);
        assert_eq!(specs[0].method, "GET");
        assert_eq!(specs[0].expect_status, 200);
        let _ = fs::remove_file(&path);
    }
}
