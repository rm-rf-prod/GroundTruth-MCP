//! `isJsonContentType` of the SDK: the media type of a Content-Type header, parameters ignored.

fn is_token(c: char) -> bool {
    c.is_ascii_alphanumeric() || "!#$%&'*+.^_`|~-".contains(c)
}

fn skip_spaces(s: &str) -> &str {
    s.trim_start_matches(' ')
}

fn token_len(s: &str) -> usize {
    s.chars().take_while(|c| is_token(*c)).count()
}

fn is_latin1(c: char) -> bool {
    ('\u{20}'..='\u{ff}').contains(&c)
}

fn is_qdtext(c: char) -> bool {
    c == '\u{b}' || (is_latin1(c) && !matches!(c, '"' | '\\' | '\u{7f}'))
}

/// Byte length of the quoted string at the start of `s`.
fn quoted_len(s: &str) -> Option<usize> {
    let mut chars = s.char_indices().skip(1);
    while let Some((i, c)) = chars.next() {
        if c == '"' {
            return Some(i + 1);
        }
        if c == '\\' {
            let (_, escaped) = chars.next()?;
            if escaped != '\u{b}' && !is_latin1(escaped) {
                return None;
            }
        } else if !is_qdtext(c) {
            return None;
        }
    }
    None
}

/// The `content-type` package's parameter grammar: `; name=value` repeated, spaces only around the parts.
fn params_ok(mut s: &str) -> bool {
    while !s.is_empty() {
        let Some(rest) = s.strip_prefix(';') else {
            return false;
        };
        let rest = skip_spaces(rest);
        let n = token_len(rest);
        if n == 0 {
            return false;
        }
        let Some(rest) = skip_spaces(&rest[n..]).strip_prefix('=') else {
            return false;
        };
        let rest = skip_spaces(rest);
        let used = if rest.starts_with('"') { quoted_len(rest) } else { Some(token_len(rest)).filter(|n| *n > 0) };
        let Some(used) = used else { return false };
        s = skip_spaces(&rest[used..]);
    }
    true
}

fn strict_type(header: &str) -> Option<String> {
    let (ty, params) = match header.find(';') {
        Some(i) => (header[..i].trim(), Some(&header[i..])),
        None => (header.trim(), None),
    };
    let (main, sub) = ty.split_once('/')?;
    let valid = |p: &str| !p.is_empty() && p.chars().all(is_token);
    if !valid(main) || !valid(sub) || params.is_some_and(|p| !params_ok(p)) {
        return None;
    }
    Some(ty.to_lowercase())
}

fn essence(header: &str) -> Option<String> {
    strict_type(header).or_else(|| {
        let e = header.split(';').next().unwrap_or_default().trim().to_lowercase();
        let tail: String = header.chars().skip(e.chars().count()).collect();
        if e.is_empty() || tail.contains(',') { None } else { Some(e) }
    })
}

pub fn is_json_content_type(header: Option<&str>) -> bool {
    let Some(header) = header.filter(|h| !h.is_empty()) else {
        return false;
    };
    header == "application/json" || essence(header).as_deref() == Some("application/json")
}

#[cfg(test)]
mod tests {
    use super::is_json_content_type as json;

    #[test]
    fn media_types() {
        assert!(json(Some("application/json")));
        assert!(json(Some("application/json; charset=utf-8")));
        assert!(json(Some("APPLICATION/JSON")));
        assert!(json(Some("application/json;charset=\"a,b\"")));
        assert!(json(Some("application/json; q=1;")));
        assert!(!json(Some("application/json; q=1, x")));
        assert!(!json(Some("application/vnd.api+json")));
        assert!(!json(Some("text/plain")));
        assert!(!json(Some("application/json, text/plain")));
        assert!(!json(Some("")));
        assert!(!json(None));
    }
}
