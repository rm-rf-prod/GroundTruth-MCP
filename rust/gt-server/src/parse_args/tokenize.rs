//! The first pass of `util.parseArgs`: argv to tokens.

use super::{Config, Item, Kind, Opt, Token};

pub(super) fn find<'a>(c: &'a Config, name: &str) -> Option<&'a Opt> {
    c.options.iter().find(|o| o.name == name)
}

pub(super) fn long_for_short(c: &Config, short: char) -> String {
    c.options.iter().find(|o| o.short == Some(short)).map_or_else(|| short.to_string(), |o| o.name.clone())
}

pub(super) fn kind_of(c: &Config, name: &str) -> Option<Kind> {
    find(c, name).map(|o| o.kind)
}

pub(super) fn tokenize(args: &[String], c: &Config) -> Vec<Item> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < args.len() {
        let arg = &args[i];
        let next = args.get(i + 1);
        let chars: Vec<char> = arg.chars().collect();
        i += 1;
        if arg == "--" {
            out.push(Item::Terminator);
            out.extend(args[i..].iter().map(|a| Item::Pos(a.clone())));
            return out;
        }
        let short_start = chars.len() >= 2 && chars[0] == '-' && chars[1] != '-';
        if short_start && chars.len() == 2 {
            let name = long_for_short(c, chars[1]);
            let mut value = None;
            if kind_of(c, &name).is_some_and(|k| k != Kind::Bool)
                && let Some(n) = next
            {
                value = Some(n.clone());
                i += 1;
            }
            out.push(Item::Opt(Token { name, raw: arg.clone(), inline: false, value }));
            continue;
        }
        if short_start {
            let first = long_for_short(c, chars[1]);
            if kind_of(c, &first).is_some_and(|k| k != Kind::Bool) {
                let value: String = chars[2..].iter().collect();
                out.push(Item::Opt(Token { name: first, raw: format!("-{}", chars[1]), value: Some(value), inline: true }));
            } else {
                for ch in &chars[1..] {
                    out.push(Item::Opt(Token { name: long_for_short(c, *ch), raw: format!("-{ch}"), value: None, inline: false }));
                }
            }
            continue;
        }
        if arg.starts_with("--") && chars.len() > 2 {
            if arg.find('=') == Some(2) {
                out.push(Item::Opt(Token { name: arg[2..].to_string(), raw: arg.clone(), value: None, inline: false }));
                continue;
            }
            if let Some(eq) = arg.find('=').filter(|e| *e > 2) {
                out.push(Item::Opt(Token {
                    name: arg[2..eq].to_string(),
                    raw: format!("--{}", &arg[2..eq]),
                    value: Some(arg[eq + 1..].to_string()),
                    inline: true,
                }));
                continue;
            }
            if !arg.contains('=') {
                let name = arg[2..].to_string();
                let mut value = None;
                if kind_of(c, &name).is_some_and(|k| k != Kind::Bool)
                    && let Some(n) = next
                {
                    value = Some(n.clone());
                    i += 1;
                }
                out.push(Item::Opt(Token { name, raw: arg.clone(), inline: false, value }));
                continue;
            }
        }
        out.push(Item::Pos(arg.clone()));
    }
    out
}
