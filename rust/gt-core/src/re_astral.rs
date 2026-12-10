//! Without the u flag an astral character in a pattern is its two code units.

/// Outside a class the pair is kept as one atom-pair (`\uD83D(?:)\uDE00`, so a quantifier
/// binds to the low unit as in V8); inside a class each unit is a member of the class.
pub fn split_astral(source: &str, unicode: bool) -> Result<String, String> {
    if unicode || source.chars().all(|c| u32::from(c) <= 0xFFFF) {
        return Ok(source.to_owned());
    }
    let (mut out, mut class, mut escaped) = (String::new(), false, false);
    for c in source.chars() {
        let mut units = [0u16; 2];
        let encoded = c.encode_utf16(&mut units);
        if encoded.len() == 1 {
            match (escaped, c) {
                (true, _) => escaped = false,
                (false, '\\') => escaped = true,
                (false, '[') => class = true,
                (false, ']') => class = false,
                _ => {}
            }
            out.push(c);
        } else if escaped {
            return Err("SyntaxError: Invalid escape".into());
        } else if class {
            out.push_str(&format!("\\u{:04X}\\u{:04X}", encoded[0], encoded[1]));
        } else {
            out.push_str(&format!("\\u{:04X}(?:)\\u{:04X}", encoded[0], encoded[1]));
        }
    }
    Ok(out)
}
