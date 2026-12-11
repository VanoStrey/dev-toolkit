use std::env;
use std::fs;
use std::io::{self, IsTerminal, Read};
use std::path::PathBuf;
use std::process::ExitCode;

use serde_json::Value;

use schemaprobe::infer::{infer_value, merge_types, render_ts_interface, InferredType};
use schemaprobe::rust_gen::render_rust_structs;

enum OutputLang {
    Ts,
    Rust,
}

struct CliOptions {
    inputs: Vec<PathBuf>,
    lang: OutputLang,
    name: String,
    jsonl: bool,
    help: bool,
}

fn parse_args(args: &[String]) -> Result<CliOptions, String> {
    let mut opts = CliOptions {
        inputs: Vec::new(),
        lang: OutputLang::Ts,
        name: "Root".to_string(),
        jsonl: false,
        help: false,
    };

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "-h" | "--help" => opts.help = true,
            "--ts" => opts.lang = OutputLang::Ts,
            "--rust" => opts.lang = OutputLang::Rust,
            "--jsonl" => opts.jsonl = true,
            "--name" => {
                i += 1;
                let val = args.get(i).ok_or("--name requires a type name")?;
                opts.name = val.clone();
            }
            "-" => opts.inputs.push(PathBuf::from("-")),
            arg if arg.starts_with('-') => return Err(format!("Unknown flag: {arg}")),
            path => opts.inputs.push(PathBuf::from(path)),
        }
        i += 1;
    }

    Ok(opts)
}

fn print_help() {
    println!(
        "schemaprobe - Infer TypeScript interfaces or Rust structs from JSON / JSONL

USAGE:
  schemaprobe [OPTIONS] [FILE...]
  cat data.jsonl | schemaprobe --rust --name Event

OPTIONS:
  --ts             Generate TypeScript interface (default)
  --rust           Generate Rust structs with serde derives
  --name <NAME>    Root type name (default: Root)
  --jsonl          Force line-by-line JSONL merging (auto-detected by default)
  -h, --help       Show this help message"
    );
}

fn infer_from_text(text: &str, force_jsonl: bool) -> Result<InferredType, String> {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return Err("empty input".to_string());
    }

    if !force_jsonl {
        if let Ok(val) = serde_json::from_str::<Value>(trimmed) {
            return Ok(infer_value(&val));
        }
    }

    let mut acc: Option<InferredType> = None;
    for (idx, raw_line) in trimmed.lines().enumerate() {
        let line = raw_line.trim();
        if line.is_empty() {
            continue;
        }
        let val: Value = serde_json::from_str(line)
            .map_err(|e| format!("JSONL parse error on line {}: {e}", idx + 1))?;
        let inferred = infer_value(&val);
        acc = Some(match acc {
            Some(prev) => merge_types(prev, inferred),
            None => inferred,
        });
    }

    acc.ok_or_else(|| "no valid JSON records found".to_string())
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let opts = match parse_args(&args) {
        Ok(o) => o,
        Err(err) => {
            eprintln!("schemaprobe error: {err}");
            return ExitCode::from(1);
        }
    };

    if opts.help {
        print_help();
        return ExitCode::SUCCESS;
    }

    let mut inputs = opts.inputs;
    if inputs.is_empty() {
        if io::stdin().is_terminal() {
            eprintln!("schemaprobe error: provide at least one file or pipe JSON on stdin");
            return ExitCode::from(1);
        }
        inputs.push(PathBuf::from("-"));
    }

    let mut combined: Option<InferredType> = None;
    for path in &inputs {
        let text = if path.as_os_str() == "-" {
            let mut buf = String::new();
            if let Err(e) = io::stdin().read_to_string(&mut buf) {
                eprintln!("schemaprobe error: failed to read stdin: {e}");
                return ExitCode::from(1);
            }
            buf
        } else {
            match fs::read_to_string(path) {
                Ok(s) => s,
                Err(e) => {
                    eprintln!("schemaprobe error: failed to read '{}': {e}", path.display());
                    return ExitCode::from(1);
                }
            }
        };

        let force_jsonl = opts.jsonl
            || path
                .extension()
                .and_then(|e| e.to_str())
                .is_some_and(|ext| matches!(ext, "jsonl" | "ndjson"));

        match infer_from_text(&text, force_jsonl) {
            Ok(ty) => {
                combined = Some(match combined {
                    Some(prev) => merge_types(prev, ty),
                    None => ty,
                });
            }
            Err(err) => {
                eprintln!("schemaprobe error ({}): {err}", path.display());
                return ExitCode::from(1);
            }
        }
    }

    let Some(final_ty) = combined else {
        eprintln!("schemaprobe error: no input processed");
        return ExitCode::from(1);
    };

    match opts.lang {
        OutputLang::Ts => println!("{}", render_ts_interface(&opts.name, &final_ty)),
        OutputLang::Rust => println!("{}", render_rust_structs(&opts.name, &final_ty)),
    }

    ExitCode::SUCCESS
}
