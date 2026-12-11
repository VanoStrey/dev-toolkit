use std::env;
use std::path::PathBuf;
use std::process::ExitCode;

use envlint::audit::{run_audit, AuditReport};

struct CliOptions {
    root: PathBuf,
    env_path: Option<PathBuf>,
    example_path: Option<PathBuf>,
    skip_secrets: bool,
    json: bool,
    strict: bool,
    help: bool,
}

fn parse_args(args: &[String]) -> Result<CliOptions, String> {
    let mut opts = CliOptions {
        root: PathBuf::from("."),
        env_path: None,
        example_path: None,
        skip_secrets: false,
        json: false,
        strict: false,
        help: false,
    };

    let mut i = 0;
    let mut saw_root = false;
    while i < args.len() {
        match args[i].as_str() {
            "-h" | "--help" => opts.help = true,
            "--json" => opts.json = true,
            "--strict" => opts.strict = true,
            "--skip-secrets" => opts.skip_secrets = true,
            "--env" => {
                i += 1;
                let val = args.get(i).ok_or("--env requires a path")?;
                opts.env_path = Some(PathBuf::from(val));
            }
            "--example" => {
                i += 1;
                let val = args.get(i).ok_or("--example requires a path")?;
                opts.example_path = Some(PathBuf::from(val));
            }
            arg if arg.starts_with('-') => {
                return Err(format!("Unknown flag: {arg}"));
            }
            path_arg => {
                if saw_root {
                    return Err(format!("Unexpected positional argument: {path_arg}"));
                }
                opts.root = PathBuf::from(path_arg);
                saw_root = true;
            }
        }
        i += 1;
    }

    Ok(opts)
}

fn print_help() {
    println!(
        "envlint - Audit .env drift, env-var references, and secret leaks

USAGE:
  envlint [PATH] [OPTIONS]

OPTIONS:
  --env <FILE>       Path to .env file (default: <PATH>/.env)
  --example <FILE>   Path to .env.example file (default: <PATH>/.env.example)
  --skip-secrets     Skip secret leak scanning in source and example files
  --json             Output machine-readable JSON report
  --strict           Exit with code 2 if critical issues or secrets are found
  -h, --help         Show this help message"
    );
}

fn render_text(report: &AuditReport) {
    println!("EnvLint Report: {}", report.root);
    println!(
        "Scanned {} file(s), {} unique env var(s) referenced in code",
        report.files_scanned, report.code_vars_found
    );
    println!(
        ".env: {} | .env.example: {}",
        if report.has_dotenv { "found" } else { "missing" },
        if report.has_example { "found" } else { "missing" }
    );

    print_list("Missing in .env", &report.missing_in_env);
    print_list("Undocumented in .env.example", &report.undocumented_in_example);
    print_list("Unused in code", &report.unused_in_code);
    print_list("Empty values in .env", &report.empty_in_env);

    if !report.duplicate_keys.is_empty() {
        println!("\nDuplicate keys:");
        for (key, line) in &report.duplicate_keys {
            println!("  - {key} (line {line})");
        }
    }

    if !report.secret_findings.is_empty() {
        println!("\nPotential secret leaks ({}):", report.secret_findings.len());
        for f in &report.secret_findings {
            println!(
                "  - {}:{} [{:?}] {} ({})",
                f.file, f.line, f.kind, f.detail, f.preview
            );
        }
    }

    if !report.has_critical_issues()
        && report.undocumented_in_example.is_empty()
        && report.unused_in_code.is_empty()
        && report.empty_in_env.is_empty()
    {
        println!("\nAll checks clean.");
    }
}

fn print_list(title: &str, items: &[String]) {
    if items.is_empty() {
        return;
    }
    println!("\n{title} ({}):", items.len());
    for item in items {
        println!("  - {item}");
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let opts = match parse_args(&args) {
        Ok(o) => o,
        Err(err) => {
            eprintln!("envlint error: {err}");
            return ExitCode::from(1);
        }
    };

    if opts.help {
        print_help();
        return ExitCode::SUCCESS;
    }

    let env_path = opts
        .env_path
        .unwrap_or_else(|| opts.root.join(".env"));
    let example_path = opts
        .example_path
        .unwrap_or_else(|| opts.root.join(".env.example"));

    let report = match run_audit(&opts.root, &env_path, &example_path, !opts.skip_secrets) {
        Ok(r) => r,
        Err(err) => {
            eprintln!("envlint error: {err}");
            return ExitCode::from(1);
        }
    };

    if opts.json {
        println!(
            "{}",
            serde_json::to_string_pretty(&report).expect("AuditReport serialization")
        );
    } else {
        render_text(&report);
    }

    if opts.strict && report.has_critical_issues() {
        ExitCode::from(2)
    } else {
        ExitCode::SUCCESS
    }
}
