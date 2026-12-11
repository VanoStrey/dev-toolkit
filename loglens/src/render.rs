use std::fmt::Write as _;

use crate::stats::LogReport;

const ORDERED_LEVELS: [&str; 5] = ["error", "warn", "info", "debug", "other"];

pub fn render_text(report: &LogReport) -> String {
    let mut out = String::new();

    let _ = writeln!(
        out,
        "LogLens Summary: {} lines ({} json, {} text)",
        report.total_lines, report.json_lines, report.text_lines
    );

    if let (Some(first), Some(last)) = (&report.first_timestamp, &report.last_timestamp) {
        let _ = writeln!(out, "Time Range:      {first} .. {last}");
    }

    let _ = writeln!(out, "\nLevels:");
    for lvl in ORDERED_LEVELS {
        let count = report.level_counts.get(lvl).copied().unwrap_or(0);
        if count == 0 && lvl == "other" {
            continue;
        }
        let pct = if report.total_lines > 0 {
            (count as f64 / report.total_lines as f64) * 100.0
        } else {
            0.0
        };
        let _ = writeln!(out, "  {lvl:<6} {count:>8} ({pct:>5.1}%)");
    }

    if !report.top_clusters.is_empty() {
        let _ = writeln!(out, "\nTop Error/Warn Clusters:");
        let _ = writeln!(out, "  {:>6}  {:<5}  SIGNATURE", "COUNT", "LEVEL");
        for c in &report.top_clusters {
            let _ = writeln!(
                out,
                "  {:>6}  {:<5}  {}",
                c.count,
                c.level.as_str(),
                truncate(&c.signature, 96)
            );
            if c.sample != c.signature {
                let _ = writeln!(out, "                 e.g. {}", truncate(&c.sample, 90));
            }
        }
    }

    if let Some(lat) = &report.overall_latency {
        let _ = writeln!(out, "\nLatency (ms):");
        let _ = writeln!(
            out,
            "  {:<24} {:>6} {:>8} {:>8} {:>8} {:>8} {:>8}",
            "COMPONENT", "COUNT", "MIN", "P50", "P95", "P99", "MAX"
        );
        let _ = writeln!(
            out,
            "  {:<24} {:>6} {:>8.1} {:>8.1} {:>8.1} {:>8.1} {:>8.1}",
            "<overall>",
            lat.count,
            lat.min_ms,
            lat.p50_ms,
            lat.p95_ms,
            lat.p99_ms,
            lat.max_ms
        );
        for comp in &report.component_latencies {
            let s = &comp.summary;
            let _ = writeln!(
                out,
                "  {:<24} {:>6} {:>8.1} {:>8.1} {:>8.1} {:>8.1} {:>8.1}",
                truncate(&comp.component, 24),
                s.count,
                s.min_ms,
                s.p50_ms,
                s.p95_ms,
                s.p99_ms,
                s.max_ms
            );
        }
    }

    out
}

fn truncate(s: &str, max_chars: usize) -> String {
    let mut chars = s.chars();
    let collected: String = chars.by_ref().take(max_chars).collect();
    if chars.next().is_some() && max_chars > 3 {
        let trimmed: String = collected.chars().take(max_chars - 3).collect();
        format!("{trimmed}...")
    } else {
        collected
    }
}
