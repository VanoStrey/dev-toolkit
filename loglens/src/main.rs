use std::fs::File;
use std::io::{self, BufRead, BufReader, IsTerminal};
use std::process::ExitCode;

use loglens::cli::{help_text, parse_args, CliConfig};
use loglens::parser::parse_line;
use loglens::render::render_text;
use loglens::stats::LogStats;

fn main() -> ExitCode {
    let cfg = match parse_args(std::env::args().skip(1)) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("error: {e}");
            return ExitCode::from(1);
        }
    };

    if cfg.help {
        println!("{}", help_text());
        return ExitCode::SUCCESS;
    }

    let mut stats = LogStats::default();
    let mut read_from_stdin = false;

    if cfg.inputs.is_empty() {
        if io::stdin().is_terminal() {
            eprintln!("{}\n\nerror: no input files provided and stdin is a terminal.", help_text());
            return ExitCode::from(1);
        }
        read_from_stdin = true;
    }

    if read_from_stdin {
        let stdin = io::stdin();
        if let Err(e) = process_reader(stdin.lock(), &cfg, &mut stats) {
            eprintln!("error reading stdin: {e}");
            return ExitCode::from(1);
        }
    } else {
        for path in &cfg.inputs {
            if path == "-" {
                let stdin = io::stdin();
                if let Err(e) = process_reader(stdin.lock(), &cfg, &mut stats) {
                    eprintln!("error reading stdin: {e}");
                    return ExitCode::from(1);
                }
            } else {
                let file = match File::open(path) {
                    Ok(f) => f,
                    Err(e) => {
                        eprintln!("error opening '{path}': {e}");
                        return ExitCode::from(1);
                    }
                };
                if let Err(e) = process_reader(BufReader::new(file), &cfg, &mut stats) {
                    eprintln!("error reading '{path}': {e}");
                    return ExitCode::from(1);
                }
            }
        }
    }

    let errors = stats.error_count();
    let report = stats.into_report(cfg.top_n);

    if cfg.json {
        match serde_json::to_string_pretty(&report) {
            Ok(s) => println!("{s}"),
            Err(e) => {
                eprintln!("error serializing JSON: {e}");
                return ExitCode::from(1);
            }
        }
    } else {
        print!("{}", render_text(&report));
    }

    if cfg.fail_on_error && errors > 0 {
        return ExitCode::from(2);
    }
    ExitCode::SUCCESS
}

fn process_reader<R: BufRead>(
    mut reader: R,
    cfg: &CliConfig,
    stats: &mut LogStats,
) -> io::Result<()> {
    let mut line = String::new();
    loop {
        line.clear();
        let n = reader.read_line(&mut line)?;
        if n == 0 {
            break;
        }
        let Some(rec) = parse_line(&line) else {
            continue;
        };

        if let Some(levels) = &cfg.levels {
            if !levels.contains(&rec.level) {
                continue;
            }
        }

        if let Some(needle) = &cfg.grep {
            let msg_match = rec.message.to_ascii_lowercase().contains(needle);
            let comp_match = rec
                .component
                .as_deref()
                .map(|c| c.to_ascii_lowercase().contains(needle))
                .unwrap_or(false);
            if !msg_match && !comp_match {
                continue;
            }
        }

        stats.push(&rec);
    }
    Ok(())
}
