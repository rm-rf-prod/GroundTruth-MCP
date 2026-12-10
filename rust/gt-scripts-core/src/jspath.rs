//! node:path (posix): join, normalize, resolve and extname, on strings, as Node computes them.

fn normalize_segments(path: &str, allow_above_root: bool) -> String {
    let mut out: Vec<&str> = Vec::new();
    for seg in path.split('/') {
        match seg {
            "" | "." => {}
            ".." => {
                if out.last().is_some_and(|l| *l != "..") {
                    out.pop();
                } else if allow_above_root {
                    out.push("..");
                }
            }
            s => out.push(s),
        }
    }
    out.join("/")
}

/// path.normalize.
pub fn normalize(path: &str) -> String {
    if path.is_empty() {
        return ".".into();
    }
    let absolute = path.starts_with('/');
    let trailing = path.ends_with('/');
    let mut body = normalize_segments(path, !absolute);
    if body.is_empty() {
        return match (absolute, trailing) {
            (true, _) => "/".into(),
            (false, true) => "./".into(),
            (false, false) => ".".into(),
        };
    }
    if trailing {
        body.push('/');
    }
    if absolute { format!("/{body}") } else { body }
}

/// path.join.
pub fn join(parts: &[&str]) -> String {
    let joined: Vec<&str> = parts.iter().copied().filter(|p| !p.is_empty()).collect();
    if joined.is_empty() {
        return ".".into();
    }
    normalize(&joined.join("/"))
}

/// path.resolve(base, rel) for an absolute `base`.
pub fn resolve(base: &str, rel: &str) -> String {
    let full = if rel.starts_with('/') {
        rel.to_owned()
    } else {
        format!("{base}/{rel}")
    };
    let body = normalize_segments(&full, false);
    format!("/{body}")
}

/// path.extname.
pub fn extname(path: &str) -> String {
    let b = path.as_bytes();
    let (mut start_dot, mut start_part, mut end) = (None, 0usize, None);
    let (mut matched_slash, mut pre_dot) = (true, 0i8);
    for i in (0..b.len()).rev() {
        let c = b[i];
        if c == b'/' {
            if !matched_slash {
                start_part = i + 1;
                break;
            }
            continue;
        }
        if end.is_none() {
            matched_slash = false;
            end = Some(i + 1);
        }
        if c == b'.' {
            if start_dot.is_none() {
                start_dot = Some(i);
            } else if pre_dot != 1 {
                pre_dot = 1;
            }
        } else if start_dot.is_some() {
            pre_dot = -1;
        }
    }
    match (start_dot, end) {
        (Some(d), Some(e))
            if pre_dot != 0 && !(pre_dot == 1 && d + 1 == e && d == start_part + 1) =>
        {
            path[d..e].to_owned()
        }
        _ => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn join_and_normalize_follow_node() {
        assert_eq!(join(&[".", "package.json"]), "package.json");
        assert_eq!(join(&["src", "a", "..", "b.ts"]), "src/b.ts");
        assert_eq!(join(&["/r", "x//y/"]), "/r/x/y/");
        assert_eq!(join(&["", ""]), ".");
        assert_eq!(join(&["..", "x"]), "../x");
        assert_eq!(normalize("./"), "./");
        assert_eq!(normalize("/.."), "/");
        assert_eq!(resolve("/r", "a/../../b"), "/b");
        assert_eq!(
            resolve("/r", "docs/private/registry.ts"),
            "/r/docs/private/registry.ts"
        );
    }

    #[test]
    fn extname_follows_node() {
        for (name, want) in [
            ("a.ts", ".ts"),
            (".gitignore", ""),
            ("a.b.md", ".md"),
            ("a.", "."),
            ("..", ""),
            ("...", "."),
            ("a", ""),
            (".a.json", ".json"),
            ("x/y.z/w", ""),
            ("a..", "."),
        ] {
            assert_eq!(extname(name), want, "{name}");
        }
    }
}
