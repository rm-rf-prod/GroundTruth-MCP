//! Port of Node's `util.parseArgs` (strict, with positionals and `--no-` negation as the CLI uses it).

use serde_json::{Map, Value};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Bool,
    Str,
    StrMulti,
}

pub struct Opt {
    pub name: String,
    pub short: Option<char>,
    pub kind: Kind,
}

pub struct Config<'a> {
    pub options: &'a [Opt],
    pub allow_positionals: bool,
    pub allow_negative: bool,
}

pub struct Parsed {
    pub values: Map<String, Value>,
    pub positionals: Vec<String>,
}

struct Token {
    name: String,
    raw: String,
    value: Option<String>,
    inline: bool,
}

enum Item {
    Opt(Token),
    Pos(String),
    Terminator,
}

fn js_quote(s: &str) -> String {
    gt_net::json_out::stringify(&Value::String(s.to_string()))
}

fn check(c: &Config, t: &Token) -> Result<(), String> {
    let Some(opt) = find(c, &t.name) else {
        let hint = if c.allow_positionals {
            format!(
                ". To specify a positional argument starting with a '-', place it at the end of the command after '--', as in '-- {}",
                js_quote(&t.raw)
            )
        } else {
            String::new()
        };
        return Err(format!("Unknown option '{}'{hint}", t.raw));
    };
    let both = opt.short.map_or(format!("--{}", t.name), |s| format!("-{s}, --{}", t.name));
    if opt.kind != Kind::Bool && t.value.is_none() {
        return Err(format!("Option '{both} <value>' argument missing"));
    }
    if opt.kind == Kind::Bool && t.value.is_some() {
        return Err(format!("Option '{both}' does not take an argument"));
    }
    if !t.inline && t.value.as_deref().is_some_and(|v| v.chars().count() > 1 && v.starts_with('-')) {
        let example = if t.raw.starts_with("--") { format!("'{}=-XYZ'", t.raw) } else { format!("'--{}=-XYZ' or '{}-XYZ'", t.name, t.raw) };
        return Err(format!(
            "Option '{0}' argument is ambiguous.\nDid you forget to specify the option argument for '{0}'?\nTo specify an option argument starting with a dash use {example}.",
            t.raw
        ));
    }
    Ok(())
}

pub fn parse_args(args: &[String], c: &Config) -> Result<Parsed, String> {
    let mut values = Map::new();
    let mut positionals = Vec::new();
    for item in tokenize(args, c) {
        match item {
            Item::Terminator => {}
            Item::Pos(p) => {
                if !c.allow_positionals {
                    return Err(format!("Unexpected argument '{p}'. This command does not take positional arguments"));
                }
                positionals.push(p);
            }
            Item::Opt(mut t) => {
                let mut negated = false;
                if c.allow_negative
                    && let Some(rest) = t.name.strip_prefix("no-")
                    && kind_of(c, rest) == Some(Kind::Bool)
                    && kind_of(c, &t.name).is_none()
                {
                    t.name = rest.to_string();
                    negated = true;
                }
                check(c, &t)?;
                let Some(kind) = kind_of(c, &t.name) else {
                    continue;
                };
                match (kind, t.value) {
                    (Kind::Bool, _) => {
                        values.insert(t.name, Value::Bool(!negated));
                    }
                    (Kind::Str, Some(v)) => {
                        values.insert(t.name, Value::String(v));
                    }
                    (Kind::StrMulti, Some(v)) => {
                        let entry = values.entry(t.name).or_insert_with(|| Value::Array(Vec::new()));
                        if let Value::Array(a) = entry {
                            a.push(Value::String(v));
                        }
                    }
                    _ => {}
                }
            }
        }
    }
    Ok(Parsed { values, positionals })
}

mod tokenize;

use tokenize::{find, kind_of, tokenize};
#[cfg(test)]
mod tests;
