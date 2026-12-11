#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct SampleStats {
    pub count: usize,
    pub min_ms: f64,
    pub median_ms: f64,
    pub p95_ms: f64,
    pub max_ms: f64,
    pub mean_ms: f64,
    pub stddev_ms: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Verdict {
    Faster,
    Slower,
    NoSignificantChange,
}

#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct ComparisonResult {
    pub speedup: f64,
    pub pct_change: f64,
    pub welch_t: f64,
    pub verdict: Verdict,
}

pub fn compute_stats(samples_ms: &[f64]) -> Option<SampleStats> {
    if samples_ms.is_empty() {
        return None;
    }
    let mut sorted = samples_ms.to_vec();
    sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));

    let n = sorted.len();
    let mean_ms = sorted.iter().sum::<f64>() / n as f64;
    let variance = if n > 1 {
        sorted
            .iter()
            .map(|x| {
                let d = x - mean_ms;
                d * d
            })
            .sum::<f64>()
            / (n - 1) as f64
    } else {
        0.0
    };

    Some(SampleStats {
        count: n,
        min_ms: sorted[0],
        median_ms: percentile(&sorted, 0.50),
        p95_ms: percentile(&sorted, 0.95),
        max_ms: sorted[n - 1],
        mean_ms,
        stddev_ms: variance.sqrt(),
    })
}

pub fn compare_samples(baseline: &SampleStats, candidate: &SampleStats) -> ComparisonResult {
    let speedup = if candidate.mean_ms > 0.0 {
        baseline.mean_ms / candidate.mean_ms
    } else {
        1.0
    };
    let pct_change = if baseline.mean_ms > 0.0 {
        ((candidate.mean_ms - baseline.mean_ms) / baseline.mean_ms) * 100.0
    } else {
        0.0
    };

    let se_base = (baseline.stddev_ms * baseline.stddev_ms) / baseline.count.max(1) as f64;
    let se_cand = (candidate.stddev_ms * candidate.stddev_ms) / candidate.count.max(1) as f64;
    let denom = (se_base + se_cand).sqrt();
    let welch_t = if denom > 1e-12 {
        (candidate.mean_ms - baseline.mean_ms) / denom
    } else {
        0.0
    };

    let verdict = if baseline.count >= 3 && candidate.count >= 3 && welch_t.abs() >= 2.0 {
        if welch_t < 0.0 {
            Verdict::Faster
        } else {
            Verdict::Slower
        }
    } else {
        Verdict::NoSignificantChange
    };

    ComparisonResult {
        speedup,
        pct_change,
        welch_t,
        verdict,
    }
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

    #[test]
    fn computes_summary_stats() {
        let s = compute_stats(&[10.0, 20.0, 30.0, 40.0, 50.0]).unwrap();
        assert_eq!(s.count, 5);
        assert_eq!(s.min_ms, 10.0);
        assert_eq!(s.median_ms, 30.0);
        assert_eq!(s.max_ms, 50.0);
        assert!((s.mean_ms - 30.0).abs() < 1e-9);
    }

    #[test]
    fn detects_statistically_significant_speedup() {
        let base = compute_stats(&[100.0, 102.0, 99.0, 101.0, 100.0]).unwrap();
        let cand = compute_stats(&[50.0, 51.0, 49.0, 50.0, 50.0]).unwrap();
        let cmp = compare_samples(&base, &cand);
        assert_eq!(cmp.verdict, Verdict::Faster);
        assert!((cmp.speedup - 2.0).abs() < 0.05);
        assert!(cmp.pct_change < -45.0);
    }
}
