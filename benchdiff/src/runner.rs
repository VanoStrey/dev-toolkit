use std::process::{Command, Stdio};
use std::time::Instant;

use crate::stats::{compute_stats, SampleStats};

#[derive(Debug, Clone)]
pub struct RunConfig {
    pub warmup: usize,
    pub runs: usize,
    pub show_output: bool,
    pub ignore_failure: bool,
}

impl Default for RunConfig {
    fn default() -> Self {
        Self {
            warmup: 2,
            runs: 10,
            show_output: false,
            ignore_failure: false,
        }
    }
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct CommandBenchmark {
    pub command: String,
    pub samples_ms: Vec<f64>,
    pub stats: SampleStats,
}

pub fn benchmark_command(command: &str, cfg: &RunConfig) -> Result<CommandBenchmark, String> {
    if cfg.runs == 0 {
        return Err("runs must be >= 1".to_string());
    }

    for i in 0..cfg.warmup {
        let _ = execute_once(command, cfg.show_output, cfg.ignore_failure)
            .map_err(|e| format!("warmup #{} failed: {e}", i + 1))?;
    }

    let mut samples_ms = Vec::with_capacity(cfg.runs);
    for i in 0..cfg.runs {
        let elapsed_ms = execute_once(command, cfg.show_output, cfg.ignore_failure)
            .map_err(|e| format!("run #{} failed: {e}", i + 1))?;
        samples_ms.push(elapsed_ms);
    }

    let stats = compute_stats(&samples_ms)
        .ok_or_else(|| "failed to compute stats on empty samples".to_string())?;

    Ok(CommandBenchmark {
        command: command.to_string(),
        samples_ms,
        stats,
    })
}

fn execute_once(command: &str, show_output: bool, ignore_failure: bool) -> Result<f64, String> {
    let stdout_cfg = if show_output {
        Stdio::inherit()
    } else {
        Stdio::null()
    };
    let stderr_cfg = if show_output {
        Stdio::inherit()
    } else {
        Stdio::null()
    };

    let start = Instant::now();
    let status = Command::new("sh")
        .arg("-c")
        .arg(command)
        .stdout(stdout_cfg)
        .stderr(stderr_cfg)
        .status()
        .map_err(|e| format!("failed to spawn shell for '{command}': {e}"))?;
    let elapsed_ms = start.elapsed().as_secs_f64() * 1000.0;

    if !status.success() && !ignore_failure {
        let code = status
            .code()
            .map(|c| c.to_string())
            .unwrap_or_else(|| "signal".to_string());
        return Err(format!("command '{command}' exited with status {code}"));
    }

    Ok(elapsed_ms)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn benchmarks_simple_command() {
        let cfg = RunConfig {
            warmup: 1,
            runs: 3,
            show_output: false,
            ignore_failure: false,
        };
        let res = benchmark_command("true", &cfg).unwrap();
        assert_eq!(res.samples_ms.len(), 3);
        assert_eq!(res.stats.count, 3);
        assert!(res.stats.min_ms >= 0.0);
    }

    #[test]
    fn errors_on_nonzero_exit_unless_ignored() {
        let cfg = RunConfig {
            warmup: 0,
            runs: 1,
            show_output: false,
            ignore_failure: false,
        };
        assert!(benchmark_command("exit 3", &cfg).is_err());

        let ignored = RunConfig {
            ignore_failure: true,
            ..cfg
        };
        assert!(benchmark_command("exit 3", &ignored).is_ok());
    }
}
