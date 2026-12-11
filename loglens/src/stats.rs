use std::collections::HashMap;

use crate::normalize::normalize_signature;
use crate::parser::{Level, LogRecord};

#[derive(Debug, Clone, serde::Serialize)]
pub struct ClusterSummary {
    pub level: Level,
    pub signature: String,
    pub count: usize,
    pub sample: String,
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct LatencySummary {
    pub count: usize,
    pub min_ms: f64,
    pub p50_ms: f64,
    pub p95_ms: f64,
    pub p99_ms: f64,
    pub max_ms: f64,
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct ComponentLatency {
    pub component: String,
    pub summary: LatencySummary,
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct LogReport {
    pub total_lines: usize,
    pub json_lines: usize,
    pub text_lines: usize,
    pub first_timestamp: Option<String>,
    pub last_timestamp: Option<String>,
    pub level_counts: HashMap<String, usize>,
    pub top_clusters: Vec<ClusterSummary>,
    pub overall_latency: Option<LatencySummary>,
    pub component_latencies: Vec<ComponentLatency>,
}

#[derive(Default)]
pub struct LogStats {
    total_lines: usize,
    json_lines: usize,
    text_lines: usize,
    first_timestamp: Option<String>,
    last_timestamp: Option<String>,
    level_counts: HashMap<Level, usize>,
    clusters: HashMap<(Level, String), (usize, String)>,
    durations: Vec<f64>,
    component_durations: HashMap<String, Vec<f64>>,
}

impl LogStats {
    pub fn push(&mut self, record: &LogRecord) {
        self.total_lines += 1;
        if record.is_json {
            self.json_lines += 1;
        } else {
            self.text_lines += 1;
        }

        if let Some(ts) = &record.timestamp {
            if self.first_timestamp.is_none() {
                self.first_timestamp = Some(ts.clone());
            }
            self.last_timestamp = Some(ts.clone());
        }

        *self.level_counts.entry(record.level).or_insert(0) += 1;

        if matches!(record.level, Level::Error | Level::Warn) {
            let sig = normalize_signature(&record.message);
            let entry = self
                .clusters
                .entry((record.level, sig))
                .or_insert_with(|| (0, record.message.clone()));
            entry.0 += 1;
        }

        if let Some(ms) = record.duration_ms {
            self.durations.push(ms);
            if let Some(comp) = &record.component {
                self.component_durations
                    .entry(comp.clone())
                    .or_default()
                    .push(ms);
            }
        }
    }

    pub fn error_count(&self) -> usize {
        self.level_counts.get(&Level::Error).copied().unwrap_or(0)
    }

    pub fn into_report(mut self, top_n: usize) -> LogReport {
        let mut level_counts = HashMap::new();
        for (lvl, count) in self.level_counts {
            level_counts.insert(lvl.as_str().to_string(), count);
        }

        let mut clusters: Vec<ClusterSummary> = self
            .clusters
            .into_iter()
            .map(|((level, signature), (count, sample))| ClusterSummary {
                level,
                signature,
                count,
                sample,
            })
            .collect();
        clusters.sort_by(|a, b| b.count.cmp(&a.count).then_with(|| a.level.cmp(&b.level)));
        clusters.truncate(top_n);

        let overall_latency = compute_latency(&mut self.durations);

        let mut component_latencies: Vec<ComponentLatency> = self
            .component_durations
            .into_iter()
            .filter_map(|(component, mut vals)| {
                compute_latency(&mut vals).map(|summary| ComponentLatency { component, summary })
            })
            .collect();
        component_latencies.sort_by(|a, b| {
            b.summary
                .p95_ms
                .partial_cmp(&a.summary.p95_ms)
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        component_latencies.truncate(top_n);

        LogReport {
            total_lines: self.total_lines,
            json_lines: self.json_lines,
            text_lines: self.text_lines,
            first_timestamp: self.first_timestamp,
            last_timestamp: self.last_timestamp,
            level_counts,
            top_clusters: clusters,
            overall_latency,
            component_latencies,
        }
    }
}

fn compute_latency(vals: &mut [f64]) -> Option<LatencySummary> {
    if vals.is_empty() {
        return None;
    }
    vals.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    Some(LatencySummary {
        count: vals.len(),
        min_ms: vals[0],
        p50_ms: percentile(vals, 0.50),
        p95_ms: percentile(vals, 0.95),
        p99_ms: percentile(vals, 0.99),
        max_ms: vals[vals.len() - 1],
    })
}

fn percentile(sorted: &[f64], p: f64) -> f64 {
    if sorted.len() == 1 {
        return sorted[0];
    }
    let idx = ((sorted.len() - 1) as f64 * p).round() as usize;
    sorted[idx.min(sorted.len() - 1)]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parser::parse_line;

    #[test]
    fn aggregates_clusters_and_percentiles() {
        let lines = [
            r#"{"level":"error","msg":"User 123 failed","route":"/login","latency_ms":10.0}"#,
            r#"{"level":"error","msg":"User 456 failed","route":"/login","latency_ms":50.0}"#,
            r#"{"level":"info","msg":"ok","route":"/health","latency_ms":2.0}"#,
            r#"{"level":"warn","msg":"slow query 99 ms","route":"/login","latency_ms":200.0}"#,
        ];
        let mut stats = LogStats::default();
        for l in lines {
            stats.push(&parse_line(l).unwrap());
        }
        assert_eq!(stats.error_count(), 2);
        let report = stats.into_report(10);
        assert_eq!(report.total_lines, 4);
        assert_eq!(report.top_clusters.len(), 2);
        assert_eq!(report.top_clusters[0].signature, "User <NUM> failed");
        assert_eq!(report.top_clusters[0].count, 2);
        let lat = report.overall_latency.unwrap();
        assert_eq!(lat.min_ms, 2.0);
        assert_eq!(lat.max_ms, 200.0);
    }
}
