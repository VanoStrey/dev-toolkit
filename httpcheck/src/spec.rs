use serde_json::Value;

#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
pub struct EndpointSpec {
    pub url: String,
    #[serde(default = "default_method")]
    pub method: String,
    #[serde(default = "default_status")]
    pub expect_status: u16,
    #[serde(default)]
    pub max_ms: Option<f64>,
    #[serde(default)]
    pub body_contains: Option<String>,
    #[serde(default)]
    pub json_path: Option<String>,
    #[serde(default)]
    pub json_eq: Option<String>,
}

fn default_method() -> String {
    "GET".to_string()
}

fn default_status() -> u16 {
    200
}

#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct CheckOutcome {
    pub url: String,
    pub ok: bool,
    pub status: u16,
    pub elapsed_ms: f64,
    pub errors: Vec<String>,
}

pub fn evaluate_response(
    spec: &EndpointSpec,
    status: u16,
    elapsed_ms: f64,
    body: &str,
) -> CheckOutcome {
    let mut errors = Vec::new();

    if status != spec.expect_status {
        errors.push(format!(
            "expected status {}, got {}",
            spec.expect_status, status
        ));
    }

    if let Some(max_ms) = spec.max_ms {
        if elapsed_ms > max_ms {
            errors.push(format!(
                "latency {:.1}ms exceeded SLA {:.1}ms",
                elapsed_ms, max_ms
            ));
        }
    }

    if let Some(substr) = &spec.body_contains {
        if !body.contains(substr) {
            errors.push(format!("response body missing substring '{substr}'"));
        }
    }

    if let Some(path) = &spec.json_path {
        match serde_json::from_str::<Value>(body) {
            Ok(root) => match extract_json_path(&root, path) {
                Some(val) => {
                    if let Some(expected) = &spec.json_eq {
                        let actual = value_to_comparable_string(val);
                        if actual != *expected {
                            errors.push(format!(
                                "json '{path}' expected '{expected}', got '{actual}'"
                            ));
                        }
                    }
                }
                None => errors.push(format!("json path '{path}' not found")),
            },
            Err(e) => errors.push(format!("invalid JSON body: {e}")),
        }
    }

    CheckOutcome {
        url: spec.url.clone(),
        ok: errors.is_empty(),
        status,
        elapsed_ms,
        errors,
    }
}

pub fn extract_json_path<'a>(root: &'a Value, path: &str) -> Option<&'a Value> {
    let mut cur = root;
    for seg in path.split('.').filter(|s| !s.is_empty()) {
        if let Ok(idx) = seg.parse::<usize>() {
            cur = cur.get(idx)?;
        } else {
            cur = cur.get(seg)?;
        }
    }
    Some(cur)
}

fn value_to_comparable_string(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => n.to_string(),
        Value::Null => "null".to_string(),
        other => other.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn passes_when_all_assertions_hold() {
        let spec = EndpointSpec {
            url: "https://example.com/health".to_string(),
            method: "GET".to_string(),
            expect_status: 200,
            max_ms: Some(150.0),
            body_contains: Some("ok".to_string()),
            json_path: Some("service.status".to_string()),
            json_eq: Some("ok".to_string()),
        };
        let out = evaluate_response(&spec, 200, 42.3, r#"{"service":{"status":"ok"}}"#);
        assert!(out.ok);
        assert!(out.errors.is_empty());
    }

    #[test]
    fn reports_status_sla_and_json_failures() {
        let spec = EndpointSpec {
            url: "https://example.com/api".to_string(),
            method: "GET".to_string(),
            expect_status: 200,
            max_ms: Some(50.0),
            body_contains: None,
            json_path: Some("data.count".to_string()),
            json_eq: Some("5".to_string()),
        };
        let out = evaluate_response(&spec, 503, 120.0, r#"{"data":{"count":2}}"#);
        assert!(!out.ok);
        assert_eq!(out.errors.len(), 3);
    }
}
