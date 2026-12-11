use serde_json::Value;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Level {
    Error,
    Warn,
    Info,
    Debug,
    Other,
}

impl Level {
    pub fn from_str_loose(s: &str) -> Self {
        match s.trim().to_ascii_lowercase().as_str() {
            "error" | "err" | "fatal" | "critical" | "crit" | "panic" => Level::Error,
            "warn" | "warning" => Level::Warn,
            "info" | "notice" => Level::Info,
            "debug" | "trace" => Level::Debug,
            _ => Level::Other,
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Level::Error => "error",
            Level::Warn => "warn",
            Level::Info => "info",
            Level::Debug => "debug",
            Level::Other => "other",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct LogRecord {
    pub is_json: bool,
    pub level: Level,
    pub timestamp: Option<String>,
    pub message: String,
    pub component: Option<String>,
    pub duration_ms: Option<f64>,
}

pub fn parse_line(line: &str) -> Option<LogRecord> {
    let trimmed = line.trim();
    if trimmed.is_empty() {
        return None;
    }

    if trimmed.starts_with('{') {
        if let Ok(Value::Object(map)) = serde_json::from_str::<Value>(trimmed) {
            let level = extract_str(&map, &["level", "severity", "lvl", "log_level"])
                .map(Level::from_str_loose)
                .unwrap_or_else(|| infer_level_from_text(trimmed));

            let timestamp = extract_str(
                &map,
                &["timestamp", "ts", "time", "@timestamp", "created_at", "date"],
            )
            .map(ToOwned::to_owned);

            let message = extract_str(&map, &["message", "msg", "error", "err", "event"])
                .map(ToOwned::to_owned)
                .unwrap_or_else(|| trimmed.to_string());

            let component = extract_str(
                &map,
                &["route", "path", "service", "component", "module", "logger"],
            )
            .map(ToOwned::to_owned);

            let duration_ms = extract_duration_ms(&map);

            return Some(LogRecord {
                is_json: true,
                level,
                timestamp,
                message,
                component,
                duration_ms,
            });
        }
    }

    Some(LogRecord {
        is_json: false,
        level: infer_level_from_text(trimmed),
        timestamp: None,
        message: trimmed.to_string(),
        component: None,
        duration_ms: None,
    })
}

fn extract_str<'a>(map: &'a serde_json::Map<String, Value>, keys: &[&str]) -> Option<&'a str> {
    for &k in keys {
        if let Some(Value::String(s)) = map.get(k) {
            if !s.is_empty() {
                return Some(s.as_str());
            }
        }
    }
    None
}

fn extract_duration_ms(map: &serde_json::Map<String, Value>) -> Option<f64> {
    for k in &["duration_ms", "latency_ms", "elapsed_ms", "took_ms", "duration", "latency"] {
        if let Some(v) = map.get(*k) {
            if let Some(n) = v.as_f64() {
                if n.is_finite() && n >= 0.0 {
                    return Some(n);
                }
            }
        }
    }
    None
}

fn infer_level_from_text(text: &str) -> Level {
    let upper = text.to_ascii_uppercase();
    if upper.contains("ERROR") || upper.contains("FATAL") || upper.contains("PANIC") {
        Level::Error
    } else if upper.contains("WARN") {
        Level::Warn
    } else if upper.contains("INFO") {
        Level::Info
    } else if upper.contains("DEBUG") || upper.contains("TRACE") {
        Level::Debug
    } else {
        Level::Other
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_json_record_with_standard_fields() {
        let line = r#"{"timestamp":"2026-12-11T03:00:00Z","level":"ERROR","msg":"Timeout on db","route":"/api/users","latency_ms":142.5}"#;
        let rec = parse_line(line).unwrap();
        assert!(rec.is_json);
        assert_eq!(rec.level, Level::Error);
        assert_eq!(rec.timestamp.as_deref(), Some("2026-12-11T03:00:00Z"));
        assert_eq!(rec.message, "Timeout on db");
        assert_eq!(rec.component.as_deref(), Some("/api/users"));
        assert_eq!(rec.duration_ms, Some(142.5));
    }

    #[test]
    fn falls_back_to_plain_text() {
        let rec = parse_line("2026-12-11 WARN disk usage at 92%").unwrap();
        assert!(!rec.is_json);
        assert_eq!(rec.level, Level::Warn);
        assert_eq!(rec.message, "2026-12-11 WARN disk usage at 92%");
    }

    #[test]
    fn skips_blank_lines() {
        assert!(parse_line("   \t\n").is_none());
    }
}
