//! Request headers as Node's `IncomingMessage.headers` presents them: lowercase names, a repeated header joined
//! with ", " except the ones Node keeps only the first value of.

/// Node drops later duplicates of these.
const FIRST_WINS: [&str; 18] = [
    "age",
    "authorization",
    "content-length",
    "content-type",
    "etag",
    "expires",
    "from",
    "host",
    "if-modified-since",
    "if-unmodified-since",
    "last-modified",
    "location",
    "max-forwards",
    "proxy-authorization",
    "referer",
    "retry-after",
    "server",
    "user-agent",
];

#[derive(Default, Clone, Debug)]
pub struct Headers(Vec<(String, String)>);

impl Headers {
    pub fn new(pairs: impl IntoIterator<Item = (String, String)>) -> Self {
        Headers(pairs.into_iter().map(|(k, v)| (k.to_ascii_lowercase(), v)).collect())
    }

    pub fn get(&self, name: &str) -> Option<String> {
        let mut values = self.0.iter().filter(|(k, _)| k == name).map(|(_, v)| v.as_str());
        let first = values.next()?;
        if FIRST_WINS.contains(&name) {
            return Some(first.to_string());
        }
        Some(std::iter::once(first).chain(values).collect::<Vec<_>>().join(", "))
    }
}

#[cfg(test)]
mod tests {
    use super::Headers;

    #[test]
    fn duplicates_follow_node() {
        let h = Headers::new([
            ("Origin".into(), "a".into()),
            ("origin".into(), "b".into()),
            ("Host".into(), "x".into()),
            ("host".into(), "y".into()),
        ]);
        assert_eq!(h.get("origin").as_deref(), Some("a, b"));
        assert_eq!(h.get("host").as_deref(), Some("x"));
        assert_eq!(h.get("accept"), None);
    }
}
