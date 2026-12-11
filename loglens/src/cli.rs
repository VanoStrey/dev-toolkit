use std::collections::HashSet;

use crate::parser::Level;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CliConfig {
    pub inputs: Vec<String>,
    pub levels: Option<HashSet<Level>>,
    pub grep: Option<String>,
    pub top_n: usize,
    pub json: bool,
    pub fail_on_error: bool,
    pub help: bool,
}

impl Default for CliConfig {
    fn default() -> Self {
        Self {
            inputs: Vec::new(),
            levels: None,
            grep: None,
            top_n: 10,
            json: false,
            fail_on_error: false,
            help: false,
        }
    }
}

pub fn help_text() -> &'static str {
    "loglens — fast streaming JSONL & plain-text log triage CLI

USAGE:
    loglens [OPTIONS] [FILE...]

ARGS:
    [FILE...]            Log file(s) to analyze, or '-' for stdin.
                         If omitted, reads from stdin when piped.

OPTIONS:
    -l, --level <LIST>   Filter by comma-separated levels (error,warn,info,debug,other)
    -g, --grep <SUBSTR>  Case-insensitive substring filter on message or component
    -t, --top <N>        Max error clusters and component rows to show (default: 10)
        --json           Output machine-readable JSON report
        --fail-on-error  Exit with code 2 if any error-level lines remain after filtering
    -h, --help           Show this help message"
}

pub fn parse_args<I>(args: I) -> Result<CliConfig, String>
where
    I: IntoIterator<Item = String>,
{
    let mut cfg = CliConfig::default();
    let mut iter = args.into_iter();
    let mut positional_only = false;

    while let Some(arg) = iter.next() {
        if positional_only {
            cfg.inputs.push(arg);
            continue;
        }

        match arg.as_str() {
            "--" => positional_only = true,
            "-h" | "--help" => {
                cfg.help = true;
                return Ok(cfg);
            }
            "--json" => cfg.json = true,
            "--fail-on-error" => cfg.fail_on_error = true,
            "-l" | "--level" => {
                let val = iter
                    .next()
                    .ok_or_else(|| format!("Missing value for {arg}"))?;
                parse_levels_into(&val, &mut cfg.levels)?;
            }
            _ if arg.starts_with("--level=") => {
                parse_levels_into(&arg["--level=".len()..], &mut cfg.levels)?;
            }
            "-g" | "--grep" => {
                let val = iter
                    .next()
                    .ok_or_else(|| format!("Missing value for {arg}"))?;
                cfg.grep = Some(val.to_ascii_lowercase());
            }
            _ if arg.starts_with("--grep=") => {
                cfg.grep = Some(arg["--grep=".len()..].to_ascii_lowercase());
            }
            "-t" | "--top" => {
                let val = iter
                    .next()
                    .ok_or_else(|| format!("Missing value for {arg}"))?;
                cfg.top_n = val
                    .parse::<usize>()
                    .map_err(|_| format!("Invalid --top value: '{val}'"))?;
            }
            _ if arg.starts_with("--top=") => {
                let val = &arg["--top=".len()..];
                cfg.top_n = val
                    .parse::<usize>()
                    .map_err(|_| format!("Invalid --top value: '{val}'"))?;
            }
            "-" => cfg.inputs.push(arg),
            _ if arg.starts_with('-') => {
                return Err(format!("Unknown option: {arg}\nRun 'loglens --help' for usage."));
            }
            _ => cfg.inputs.push(arg),
        }
    }

    Ok(cfg)
}

fn parse_levels_into(raw: &str, target: &mut Option<HashSet<Level>>) -> Result<(), String> {
    let set = target.get_or_insert_with(HashSet::new);
    for part in raw.split(',') {
        let trimmed = part.trim();
        if trimmed.is_empty() {
            continue;
        }
        let lvl = match trimmed.to_ascii_lowercase().as_str() {
            "error" | "err" | "fatal" | "critical" | "crit" | "panic" => Level::Error,
            "warn" | "warning" => Level::Warn,
            "info" | "notice" => Level::Info,
            "debug" | "trace" => Level::Debug,
            "other" => Level::Other,
            _ => return Err(format!("Unknown log level: '{trimmed}'")),
        };
        set.insert(lvl);
    }
    if set.is_empty() {
        return Err("Empty --level filter".to_string());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_flags_and_files() {
        let args = [
            "--level",
            "error,warn",
            "--grep=timeout",
            "--top",
            "5",
            "--json",
            "--fail-on-error",
            "app.log",
            "-",
        ]
        .into_iter()
        .map(String::from);
        let cfg = parse_args(args).unwrap();
        assert_eq!(cfg.top_n, 5);
        assert!(cfg.json);
        assert!(cfg.fail_on_error);
        assert_eq!(cfg.grep.as_deref(), Some("timeout"));
        assert_eq!(cfg.inputs, vec!["app.log", "-"]);
        let lvls = cfg.levels.unwrap();
        assert!(lvls.contains(&Level::Error));
        assert!(lvls.contains(&Level::Warn));
        assert_eq!(lvls.len(), 2);
    }

    #[test]
    fn rejects_unknown_level() {
        let args = ["--level", "bogus"].into_iter().map(String::from);
        assert!(parse_args(args).is_err());
    }
}
