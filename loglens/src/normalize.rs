/// Normalizes dynamic tokens in a log message (UUIDs, IPv4 addresses, hex hashes,
/// and numbers) so structurally identical errors cluster together.
pub fn normalize_signature(msg: &str) -> String {
    let mut out = String::with_capacity(msg.len());
    let tokens = msg.split_whitespace();

    for (idx, tok) in tokens.enumerate() {
        if idx > 0 {
            out.push(' ');
        }
        let (prefix, core, suffix) = split_punctuation(tok);
        out.push_str(prefix);
        if core.is_empty() {
            out.push_str(suffix);
            continue;
        }
        if is_uuid(core) {
            out.push_str("<UUID>");
        } else if is_ipv4(core) {
            out.push_str("<IP>");
        } else if is_hex_hash(core) {
            out.push_str("<HEX>");
        } else if is_number(core) {
            out.push_str("<NUM>");
        } else {
            out.push_str(core);
        }
        out.push_str(suffix);
    }

    out
}

fn split_punctuation(s: &str) -> (&str, &str, &str) {
    let is_delim = |c: char| matches!(c, ',' | ';' | ':' | '(' | ')' | '[' | ']' | '{' | '}' | '\'' | '"');
    let start = s
        .char_indices()
        .find(|&(_, c)| !is_delim(c))
        .map(|(i, _)| i)
        .unwrap_or(s.len());
    let rest = &s[start..];
    let end = rest
        .char_indices()
        .rev()
        .find(|&(_, c)| !is_delim(c) && c != '.')
        .map(|(i, c)| i + c.len_utf8())
        .unwrap_or(0);
    (&s[..start], &rest[..end], &rest[end..])
}

fn is_uuid(s: &str) -> bool {
    let bytes = s.as_bytes();
    if bytes.len() != 36 {
        return false;
    }
    for (i, &b) in bytes.iter().enumerate() {
        if matches!(i, 8 | 13 | 18 | 23) {
            if b != b'-' {
                return false;
            }
        } else if !b.is_ascii_hexdigit() {
            return false;
        }
    }
    true
}

fn is_ipv4(s: &str) -> bool {
    let mut parts = s.split('.');
    let mut count = 0;
    for part in &mut parts {
        count += 1;
        if count > 4 || part.is_empty() || part.len() > 3 {
            return false;
        }
        if part.parse::<u8>().is_err() {
            return false;
        }
    }
    count == 4
}

fn is_hex_hash(s: &str) -> bool {
    let trimmed = s.strip_prefix("0x").or_else(|| s.strip_prefix("0X")).unwrap_or(s);
    if trimmed.len() < 8 {
        return false;
    }
    let has_alpha = trimmed.bytes().any(|b| matches!(b, b'a'..=b'f' | b'A'..=b'F'));
    has_alpha && trimmed.bytes().all(|b| b.is_ascii_hexdigit())
}

fn is_number(s: &str) -> bool {
    let s = s.strip_prefix('-').unwrap_or(s);
    if s.is_empty() {
        return false;
    }
    let mut seen_dot = false;
    let mut has_digit = false;
    for b in s.bytes() {
        if b.is_ascii_digit() {
            has_digit = true;
        } else if b == b'.' && !seen_dot {
            seen_dot = true;
        } else {
            return false;
        }
    }
    has_digit
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clusters_dynamic_tokens() {
        let a = "Request 550e8400-e29b-41d4-a716-446655440000 from 10.0.4.12 failed after 342 ms (hash 0xdeadbeef)";
        let b = "Request 123e4567-e89b-12d3-a456-426614174000 from 192.168.1.99 failed after 19 ms (hash 0xcafebabe)";
        assert_eq!(normalize_signature(a), normalize_signature(b));
        assert_eq!(
            normalize_signature(a),
            "Request <UUID> from <IP> failed after <NUM> ms (hash <HEX>)"
        );
    }

    #[test]
    fn preserves_plain_words() {
        assert_eq!(
            normalize_signature("Database connection refused"),
            "Database connection refused"
        );
    }
}
