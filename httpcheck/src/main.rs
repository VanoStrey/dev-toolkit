use std::env;
use std::path::PathBuf;
use std::process::ExitCode;

use httpcheck::probe::{load_specs_from_file, run_probe};
use httpcheck::spec::{CheckOutcome, EndpointSpec};

#[derive(Debug, serde::Serialize)]
struct ProbeReport {
    total: usize,
    passed: usize,
    failed: usize,
    outcomes: Vec<CheckOutcome>,
}

struct CliOptions {
    urls: Vec<String>,
    file: Option<PathBuf>,
    method: String,
    expect_status: u16,
    max_ms: Option<f64>,
    body_contains: Option<String>,
    json_path: Option<String>,
    json_eq: Option<String>,
    timeout_secs: u64,
    json: bool,
    help: bool,
}

fn parse_args(args: &[String]) -> Result<CliOptions, String> {
    let mut opts = CliOptions {
        urls: Vec::new(),
        file: None,
        method: "GET".to_string(),
        expect_status: 200,
        max_ms: None,
        body_contains: None,
        json_path: None,
        json_eq: None,
        timeout_secs: 10,
        json: false,
        help: false,
    };

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "-h" | "--help" => opts.help = true,
            "--json" => opts.json = true,
            "--file" => {
                i += 1;
                let val = args.get(i).ok_or("--file requires a path")?;
                opts.file = Some(PathBuf::from(val));
            }
            "--method" => {
                i += 1;
                opts.method = args
                    .get(i)
                    .ok_or("--method requires a value")?
                    .to_ascii_uppercase();
            }
            "--status" => {
                i += 1;
                let val = args.get(i).ok_or("--status requires a status code")?;
                opts.expect_status = val
                    .parse::<u16>()
                    .map_err(|_| format!("Invalid --status value: {val}"))?;
            }
            "--max-ms" => {
                i += 1;
                let val = args.get(i).ok_or("--max-ms requires a number")?;
                let ms = val
                    .parse::<f64>()
                    .map_err(|_| format!("Invalid --max-ms value: {val}"))?;
                opts.max_ms = Some(ms);
            }
            "--contains" => {
                i += 1;
                opts.body_contains = Some(
                    args.get(i)
                        .ok_or("--contains requires a substring")?
                        .clone(),
                );
            }
            "--json-path" => {
                i += 1;
                opts.json_path = Some(
                    args.get(i)
                        .ok_or("--json-path requires a path")?
                        .clone(),
                );
            }
            "--json-eq" => {
                i += 1;
                opts.json_eq = Some(
                    args.get(i)
                        .ok_or("--json-eq requires a value")?
                        .clone(),
                );
            }
            "--timeout" => {
                i += 1;
                let val = args.get(i).ok_or("--timeout requires seconds")?;
                opts.timeout_secs = val
                    .parse::<u64>()
                    .map_err(|_| format!("Invalid --timeout value: {val}"))?;
            }
            arg if arg.starts_with('-') => return Err(format!("Unknown flag: {arg}")),
            url => opts.urls.push(url.to_string()),
        }
        i += 1;
    }

    Ok(opts)
}

fn print_help() {
    println!(
        "httpcheck - Fast HTTP/API health-checker with status, JSON-path, and latency SLA assertions

USAGE:
  httpcheck [OPTIONS] [URL...]
  httpcheck --file <checks.json> [OPTIONS]

OPTIONS:
  --file <PATH>       Load EndpointSpec array from JSON file
  --method <METHOD>   HTTP method for URL args (default: GET)
  --status <CODE>     Expected HTTP status code (default: 200)
  --max-ms <MS>       Maximum allowed latency in milliseconds
  --contains <TEXT>   Require substring in response body
  --json-path <PATH>  Dot-separated JSON path (e.g. data.0.status)
  --json-eq <VAL>     Expected value at --json-path
  --timeout <SEC>     Request timeout in seconds (default: 10)
  --json              Output machine-readable JSON report
  -h, --help          Show this help message"
    );
}

fn render_text(report: &ProbeReport) {
    println!(
        "HttpCheck: {}/{} passed ({} failed)",
        report.passed, report.total, report.failed
    );
    for o in &report.outcomes {
        let tag = if o.ok { "PASS" } else { "FAIL" };
        println!(
            "  [{tag}] {} -> status {} ({:.1} ms)",
            o.url, o.status, o.elapsed_ms
        );
        for err in &o.errors {
            println!("         - {err}");
        }
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let opts = match parse_args(&args) {
        Ok(o) => o,
        Err(err) => {
            eprintln!("httpcheck error: {err}");
            return ExitCode::from(1);
        }
    };

    if opts.help {
        print_help();
        return ExitCode::SUCCESS;
    }

    let mut specs = Vec::new();
    if let Some(file) = &opts.file {
        match load_specs_from_file(file) {
            Ok(loaded) => specs.extend(loaded),
            Err(err) => {
                eprintln!("httpcheck error: {err}");
                return ExitCode::from(1);
            }
        }
    }

    for url in &opts.urls {
        specs.push(EndpointSpec {
            url: url.clone(),
            method: opts.method.clone(),
            expect_status: opts.expect_status,
            max_ms: opts.max_ms,
            body_contains: opts.body_contains.clone(),
            json_path: opts.json_path.clone(),
            json_eq: opts.json_eq.clone(),
        });
    }

    if specs.is_empty() {
        eprintln!("httpcheck error: provide at least one URL or --file (see --help)");
        return ExitCode::from(1);
    }

    let outcomes: Vec<CheckOutcome> = specs
        .iter()
        .map(|s| run_probe(s, opts.timeout_secs))
        .collect();
    let passed = outcomes.iter().filter(|o| o.ok).count();
    let total = outcomes.len();
    let failed = total - passed;

    let report = ProbeReport {
        total,
        passed,
        failed,
        outcomes,
    };

    if opts.json {
        println!(
            "{}",
            serde_json::to_string_pretty(&report).expect("ProbeReport serialization")
        );
    } else {
        render_text(&report);
    }

    if failed > 0 {
        ExitCode::from(2)
    } else {
        ExitCode::SUCCESS
    }
}
