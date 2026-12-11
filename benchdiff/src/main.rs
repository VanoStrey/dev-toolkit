use std::env;
use std::process::ExitCode;

use benchdiff::runner::{benchmark_command, CommandBenchmark, RunConfig};
use benchdiff::stats::{compare_samples, ComparisonResult, Verdict};

#[derive(Debug, Clone, serde::Serialize)]
struct CommandComparison {
    command: String,
    comparison: ComparisonResult,
}

#[derive(Debug, serde::Serialize)]
struct BenchReport {
    warmup: usize,
    runs: usize,
    benchmarks: Vec<CommandBenchmark>,
    comparisons: Vec<CommandComparison>,
}

enum OutputFormat {
    Text,
    Json,
    Markdown,
}

struct CliOptions {
    commands: Vec<String>,
    config: RunConfig,
    format: OutputFormat,
    fail_on_regression: bool,
    help: bool,
}

fn parse_args(args: &[String]) -> Result<CliOptions, String> {
    let mut opts = CliOptions {
        commands: Vec::new(),
        config: RunConfig::default(),
        format: OutputFormat::Text,
        fail_on_regression: false,
        help: false,
    };

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "-h" | "--help" => opts.help = true,
            "--json" => opts.format = OutputFormat::Json,
            "--markdown" => opts.format = OutputFormat::Markdown,
            "--show-output" => opts.config.show_output = true,
            "--ignore-failure" => opts.config.ignore_failure = true,
            "--fail-on-regression" => opts.fail_on_regression = true,
            "--warmup" => {
                i += 1;
                let val = args.get(i).ok_or("--warmup requires an integer")?;
                opts.config.warmup = val
                    .parse::<usize>()
                    .map_err(|_| format!("Invalid --warmup value: {val}"))?;
            }
            "--runs" => {
                i += 1;
                let val = args.get(i).ok_or("--runs requires an integer")?;
                let runs = val
                    .parse::<usize>()
                    .map_err(|_| format!("Invalid --runs value: {val}"))?;
                if runs == 0 {
                    return Err("--runs must be >= 1".to_string());
                }
                opts.config.runs = runs;
            }
            arg if arg.starts_with('-') => {
                return Err(format!("Unknown flag: {arg}"));
            }
            cmd => opts.commands.push(cmd.to_string()),
        }
        i += 1;
    }

    Ok(opts)
}

fn print_help() {
    println!(
        "benchdiff - Benchmark shell commands and detect statistical regressions

USAGE:
  benchdiff [OPTIONS] <CMD>...

OPTIONS:
  --warmup <N>           Warmup runs before measurement (default: 2)
  --runs <N>             Measured runs per command (default: 10)
  --show-output          Do not suppress command stdout/stderr
  --ignore-failure       Continue even if a command exits non-zero
  --json                 Output machine-readable JSON report
  --markdown             Output GitHub-flavored Markdown table
  --fail-on-regression   Exit with code 2 if any command is significantly slower than baseline
  -h, --help             Show this help message"
    );
}

fn verdict_label(v: Verdict) -> &'static str {
    match v {
        Verdict::Faster => "FASTER",
        Verdict::Slower => "SLOWER",
        Verdict::NoSignificantChange => "NO_SIG_CHANGE",
    }
}

fn render_text(report: &BenchReport) {
    println!(
        "BenchDiff ({} warmup, {} runs per command)",
        report.warmup, report.runs
    );
    println!(
        "  {:<36} {:>18} {:>9} {:>9} {:>17}",
        "COMMAND", "MEAN ± STDDEV", "MEDIAN", "P95", "MIN..MAX"
    );
    for b in &report.benchmarks {
        let s = &b.stats;
        let cmd_disp = truncate_cmd(&b.command, 36);
        let mean_str = format!("{:.2} ± {:.2} ms", s.mean_ms, s.stddev_ms);
        let range_str = format!("{:.1}..{:.1} ms", s.min_ms, s.max_ms);
        println!(
            "  {:<36} {:>18} {:>6.2} ms {:>6.2} ms {:>17}",
            cmd_disp, mean_str, s.median_ms, s.p95_ms, range_str
        );
    }

    if !report.comparisons.is_empty() {
        println!("\nComparison vs baseline ({}):", report.benchmarks[0].command);
        for c in &report.comparisons {
            let cmp = &c.comparison;
            println!(
                "  {:<36} {:>6.2}x ({:+.1}%, t={:+.2}) -> {}",
                truncate_cmd(&c.command, 36),
                cmp.speedup,
                cmp.pct_change,
                cmp.welch_t,
                verdict_label(cmp.verdict)
            );
        }
    }
}

fn render_markdown(report: &BenchReport) {
    println!("| Command | Mean ± Stddev | Median | P95 | Min..Max | vs Baseline |");
    println!("| --- | ---: | ---: | ---: | ---: | --- |");
    for (idx, b) in report.benchmarks.iter().enumerate() {
        let s = &b.stats;
        let vs_base = if idx == 0 {
            "baseline".to_string()
        } else if let Some(c) = report.comparisons.get(idx - 1) {
            let cmp = &c.comparison;
            format!(
                "{:.2}x ({:+.1}%, {})",
                cmp.speedup,
                cmp.pct_change,
                verdict_label(cmp.verdict)
            )
        } else {
            "-".to_string()
        };
        println!(
            "| `{}` | {:.2} ± {:.2} ms | {:.2} ms | {:.2} ms | {:.1}..{:.1} ms | {} |",
            b.command.replace('|', "\\|"),
            s.mean_ms,
            s.stddev_ms,
            s.median_ms,
            s.p95_ms,
            s.min_ms,
            s.max_ms,
            vs_base
        );
    }
}

fn truncate_cmd(cmd: &str, max_len: usize) -> String {
    if cmd.chars().count() <= max_len {
        return cmd.to_string();
    }
    let mut s: String = cmd.chars().take(max_len.saturating_sub(3)).collect();
    s.push_str("...");
    s
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let opts = match parse_args(&args) {
        Ok(o) => o,
        Err(err) => {
            eprintln!("benchdiff error: {err}");
            return ExitCode::from(1);
        }
    };

    if opts.help {
        print_help();
        return ExitCode::SUCCESS;
    }

    if opts.commands.is_empty() {
        eprintln!("benchdiff error: at least one command is required (see --help)");
        return ExitCode::from(1);
    }

    let mut benchmarks = Vec::with_capacity(opts.commands.len());
    for cmd in &opts.commands {
        match benchmark_command(cmd, &opts.config) {
            Ok(b) => benchmarks.push(b),
            Err(err) => {
                eprintln!("benchdiff error: {err}");
                return ExitCode::from(1);
            }
        }
    }

    let mut comparisons = Vec::new();
    let mut has_regression = false;
    if benchmarks.len() > 1 {
        let base = &benchmarks[0].stats;
        for cand in &benchmarks[1..] {
            let cmp = compare_samples(base, &cand.stats);
            if cmp.verdict == Verdict::Slower {
                has_regression = true;
            }
            comparisons.push(CommandComparison {
                command: cand.command.clone(),
                comparison: cmp,
            });
        }
    }

    let report = BenchReport {
        warmup: opts.config.warmup,
        runs: opts.config.runs,
        benchmarks,
        comparisons,
    };

    match opts.format {
        OutputFormat::Json => {
            println!(
                "{}",
                serde_json::to_string_pretty(&report).expect("BenchReport serialization")
            );
        }
        OutputFormat::Markdown => render_markdown(&report),
        OutputFormat::Text => render_text(&report),
    }

    if opts.fail_on_regression && has_regression {
        ExitCode::from(2)
    } else {
        ExitCode::SUCCESS
    }
}
