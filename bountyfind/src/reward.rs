/// Extracts the largest plausible USD reward amount from text (e.g. `$250`, `$1,500`, `500 USD`).
/// Filters out amounts < $5 or > $250,000 to avoid noise like `$0` or IDs.
pub fn extract_usd_reward(text: &str) -> Option<u32> {
    let mut best: Option<u32> = None;
    let bytes = text.as_bytes();
    let mut i = 0;

    while i < bytes.len() {
        if bytes[i] == b'$' {
            if let Some((amount, next_i)) = parse_amount(&bytes[i + 1..]) {
                if (5..=250_000).contains(&amount) {
                    best = Some(best.map_or(amount, |b| b.max(amount)));
                }
                i += 1 + next_i;
                continue;
            }
        }
        i += 1;
    }

    // Also check `<digits> USD`
    for word_pair in text.split_whitespace().collect::<Vec<_>>().windows(2) {
        if word_pair[1]
            .trim_matches(|c: char| !c.is_ascii_alphabetic())
            .eq_ignore_ascii_case("USD")
        {
            let cleaned: String = word_pair[0].chars().filter(|c| c.is_ascii_digit()).collect();
            if let Ok(amount) = cleaned.parse::<u32>() {
                if (5..=250_000).contains(&amount) {
                    best = Some(best.map_or(amount, |b| b.max(amount)));
                }
            }
        }
    }

    best
}

fn parse_amount(slice: &[u8]) -> Option<(u32, usize)> {
    let mut digits = String::new();
    let mut i = 0;
    while i < slice.len() {
        let b = slice[i];
        if b.is_ascii_digit() {
            digits.push(b as char);
        } else if b == b',' && !digits.is_empty() {
            // allow thousands separator
        } else {
            break;
        }
        i += 1;
    }
    if digits.is_empty() {
        return None;
    }
    // Check for `k` suffix like `$2k`
    if i < slice.len() && (slice[i] == b'k' || slice[i] == b'K') {
        if let Ok(val) = digits.parse::<u32>() {
            return Some((val.saturating_mul(1000), i + 1));
        }
    }
    digits.parse::<u32>().ok().map(|v| (v, i))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_dollar_and_usd_amounts() {
        assert_eq!(extract_usd_reward("💎 $500 bounty for Rust fix"), Some(500));
        assert_eq!(extract_usd_reward("Reward: $1,250 for completion"), Some(1250));
        assert_eq!(extract_usd_reward("Bounty 300 USD!"), Some(300));
        assert_eq!(extract_usd_reward("Up to $2k"), Some(2000));
        assert_eq!(extract_usd_reward("No price $0 here"), None);
    }
}
