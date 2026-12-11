use std::env;
use std::process::ExitCode;

use bountyfind::client::{fetch_bounties, SearchQuery, SourceFilter};
use bountyfind::models::BountyItem;

struct CliOptions {
    query: SearchQuery,
    min_usd: Option<u32>,
    max_comments: Option<u32>,
    limit: usize,
    json: bool,
    help: bool,
}

fn parse_args(args: &[String]) -> Result<CliOptions, String> {
    let mut opts = CliOptions {
        query: SearchQuery::default(),
        min_usd: None,
        max_comments: None,
        limit: 15,
        json: false,
        help: false,
    };

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "-h" | "--help" => opts.help = true,
            "--json" => opts.json = true,
            "--lang" => {
                i += 1;
                let val = args.get(i).ok_or("--lang requires a value")?;
                opts.query.language = Some(val.clone());
            }
            "--min-usd" => {
                i += 1;
                let val = args.get(i).ok_or("--min-usd requires an integer")?;
                opts.min_usd = Some(
                    val.parse::<u32>()
                        .map_err(|_| format!("Invalid --min-usd value: {val}"))?,
                );
            }
            "--max-comments" => {
                i += 1;
                let val = args.get(i).ok_or("--max-comments requires an integer")?;
                opts.max_comments = Some(
                    val.parse::<u32>()
                        .map_err(|_| format!("Invalid --max-comments value: {val}"))?,
                );
            }
            "--limit" => {
                i += 1;
                let val = args.get(i).ok_or("--limit requires an integer")?;
                opts.limit = val
                    .parse::<usize>()
                    .map_err(|_| format!("Invalid --limit value: {val}"))?;
            }
            "--source" => {
                i += 1;
                let val = args.get(i).ok_or("--source requires github|hn|all")?;
                opts.query.source = match val.to_ascii_lowercase().as_str() {
                    "github" => SourceFilter::Github,
                    "hn" => SourceFilter::Hn,
                    "all" => SourceFilter::All,
                    _ => return Err(format!("Unknown source: '{val}'")),
                };
            }
            other => return Err(format!("Unknown argument: {other}")),
        }
        i += 1;
    }
    Ok(opts)
}

fn print_help() {
    println!(
        "bountyfind - Live scanner for open GitHub bounties & HN freelance contracts

USAGE:
  bountyfind [OPTIONS]

OPTIONS:
  --lang <LANG>         Filter GitHub issues by repo language (e.g. rust, typescript, python)
  --min-usd <N>         Minimum extracted USD reward
  --max-comments <N>    Maximum issue comment count (find low-competition bounties)
  --limit <N>           Max items to output (default: 15)
  --source <SRC>        github | hn | all (default: github)
  --json                Output machine-readable JSON
  -h, --help            Show this help message"
    );
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let opts = match parse_args(&args) {
        Ok(o) => o,
        Err(e) => {
            eprintln!("error: {e}\nRun 'bountyfind --help' for usage.");
            return ExitCode::from(1);
        }
    };

    if opts.help {
        print_help();
        return ExitCode::SUCCESS;
    }

    let mut items = match fetch_bounties(&opts.query) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("error: {e}");
            return ExitCode::from(1);
        }
    };

    filter_and_sort(&mut items, &opts);

    if opts.json {
        match serde_json::to_string_pretty(&items) {
            Ok(s) => println!("{s}"),
            Err(e) => {
                eprintln!("error serializing JSON: {e}");
                return ExitCode::from(1);
            }
        }
        return ExitCode::SUCCESS;
    }

    println!("BountyFind: {} matching item(s)", items.len());
    if items.is_empty() {
        return ExitCode::SUCCESS;
    }
    println!(
        "  {:<8} {:>4}  {:<24} {:<44} URL",
        "REWARD", "CMT", "REPO / ORIGIN", "TITLE"
    );
    for item in &items {
        let reward = item
            .reward_usd
            .map(|r| format!("${r}"))
            .unwrap_or_else(|| "-".to_string());
        println!(
            "  {:<8} {:>4}  {:<24} {:<44} {}",
            reward,
            item.comments,
            truncate(&item.repo_or_origin, 24),
            truncate(&item.title, 44),
            item.url
        );
    }

    ExitCode::SUCCESS
}

fn filter_and_sort(items: &mut Vec<BountyItem>, opts: &CliOptions) {
    items.retain(|item| {
        if let Some(min_usd) = opts.min_usd {
            if item.reward_usd.unwrap_or(0) < min_usd {
                return false;
            }
        }
        if let Some(max_c) = opts.max_comments {
            if item.comments > max_c {
                return false;
            }
        }
        true
    });

    items.sort_by(|a, b| {
        b.reward_usd
            .cmp(&a.reward_usd)
            .then_with(|| b.updated_at.cmp(&a.updated_at))
            .then_with(|| a.comments.cmp(&b.comments))
    });
    items.truncate(opts.limit);
}

fn truncate(s: &str, max_chars: usize) -> String {
    let mut chars = s.chars();
    let collected: String = chars.by_ref().take(max_chars).collect();
    if chars.next().is_some() && max_chars > 3 {
        let trimmed: String = collected.chars().take(max_chars - 3).collect();
        format!("{trimmed}...")
    } else {
        collected
    }
}
