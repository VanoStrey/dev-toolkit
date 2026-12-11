use std::env;
use std::path::PathBuf;
use std::process::ExitCode;

use doccheck::checker::{check_repository, CheckReport};

struct CliOptions {
    root: PathBuf,
    json: bool,
    strict: bool,
    help: bool,
}

fn parse_args(args: &[String]) -> Result<CliOptions, String> {
    let mut opts = CliOptions {
        root: PathBuf::from("."),
        json: false,
        strict: false,
        help: false,
    };

    let mut saw_root = false;
    for arg in args {
        match arg.as_str() {
            "-h" | "--help" => opts.help = true,
            "--json" => opts.json = true,
            "--strict" => opts.strict = true,
            _ if arg.starts_with('-') => return Err(format!("Unknown flag: {arg}")),
            path_arg => {
                if saw_root {
                    return Err(format!("Unexpected positional argument: {path_arg}"));
                }
                opts.root = PathBuf::from(path_arg);
                saw_root = true;
            }
        }
    }

    Ok(opts)
}

fn print_help() {
    println!(
        "doccheck - Audit Markdown files for broken local links and heading anchors

USAGE:
  doccheck [PATH] [OPTIONS]

OPTIONS:
  --json     Output machine-readable JSON report
  --strict   Exit with code 2 if any broken links or anchors are found
  -h, --help Show this help message"
    );
}

fn render_text(report: &CheckReport) {
    println!("DocCheck Report: {}", report.root);
    println!(
        "Scanned {} markdown file(s), checked {} local link(s)",
        report.files_scanned, report.links_checked
    );

    if report.broken_links.is_empty() {
        println!("All links and anchors are valid.");
        return;
    }

    println!("\nBroken links ({}):", report.broken_links.len());
    for link in &report.broken_links {
        println!(
            "  {}:{} -> {} ({})",
            link.file,
            link.line,
            link.raw_target,
            link.reason.as_str()
        );
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let opts = match parse_args(&args) {
        Ok(o) => o,
        Err(err) => {
            eprintln!("doccheck error: {err}");
            return ExitCode::from(1);
        }
    };

    if opts.help {
        print_help();
        return ExitCode::SUCCESS;
    }

    let report = match check_repository(&opts.root) {
        Ok(r) => r,
        Err(err) => {
            eprintln!("doccheck error: {err}");
            return ExitCode::from(1);
        }
    };

    if opts.json {
        println!(
            "{}",
            serde_json::to_string_pretty(&report).expect("CheckReport serialization")
        );
    } else {
        render_text(&report);
    }

    if opts.strict && !report.broken_links.is_empty() {
        ExitCode::from(2)
    } else {
        ExitCode::SUCCESS
    }
}
