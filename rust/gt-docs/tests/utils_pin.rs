//! The helpers gt-docs copies from gt-utils (a napi shell cannot link utils-rs a second time) answer exactly as the
//! originals do, over a spread of topics and URLs.

use gt_docs::{topic_tokens, url_join};
use gt_utils::port;

const TOPICS: &[&str] = &[
    "hooks",
    "useState hook",
    "React Server Components",
    "use client directive",
    "@tanstack/react-query",
    "next/image",
    "app.router",
    "fs.promises.readFile",
    "getServerSideProps",
    "useEffect cleanup",
    "v2 migration",
    "3.0",
    "v15",
    "Node.js streams",
    "api-routes",
    "css grid",
    "CSS-in-JS",
    "OAuth2 PKCE flow",
    "HTTP/2",
    "io.Reader",
    "std::sync::Arc",
    "pandas.DataFrame.merge",
    "a",
    "ab",
    "ABC",
    "",
    "  spaced   out  ",
    "camelCaseThing",
    "PascalCaseThing",
    "snake_case_name",
    "kebab-case-name",
    "dotted.name.here",
    "trailing.dots...",
    "@scope/pkg",
    "ünïcode tópic",
    "日本語 トピック",
    "emoji 🙂 topic",
    "React.useCallback",
    "vite.config.ts",
    "tsconfig.json",
    "lib.js",
    "Next.js",
];

const URLS: &[&str] = &[
    "https://react.dev/reference/react",
    "https://react.dev/",
    "https://zod.dev/api",
    "https://docs.example.com/v2/guide/",
    "https://example.com",
    "https://example.com:8080/docs/intro?x=1#top",
    "http://localhost:3000/docs",
    "https://developer.mozilla.org/en-US/docs/Web/API/fetch",
    "https://sub.mozilla.org/x",
    "https://evilmozilla.org/x",
    "https://github.com/o/r/blob/main/a.md",
    "not a url",
    "",
    "ftp://x.dev/docs",
    "https://x.dev//double//slash/",
    "https://x.dev/docs/../up",
    "https://x.dev/%2e%2e/enc",
    "https://EXAMPLE.com/Mixed/Case",
    "https://x.dev/a/b/c/d/e/f/g",
];

const PATHS: &[&str] = &[
    "", "/", "guide", "/guide", "guide/", "a/b", "/a/b/", "../x", "./y", "x y", "%41", "?q=1",
    "#h", "ü",
];

#[test]
fn topic_tokens_match_utils_rs() {
    for topic in TOPICS {
        let tokens: Vec<String> = topic.split_whitespace().map(str::to_string).collect();
        assert_eq!(
            topic_tokens::expand_topic_tokens(&tokens),
            port::expand_topic_tokens(tokens.clone()).expect("utils-rs"),
            "{topic:?}"
        );
        assert_eq!(
            topic_tokens::topic_identifiers(topic),
            port::topic_identifiers(topic.to_string()).expect("utils-rs"),
            "{topic:?}"
        );
        assert_eq!(
            topic_tokens::identifier_stems(topic),
            port::identifier_stems(topic.to_string()).expect("utils-rs"),
            "{topic:?}"
        );
    }
}

#[test]
fn url_helpers_match_utils_rs() {
    for url in URLS {
        for host in ["mozilla.org", "github.com", "example.com", "x.dev", ""] {
            assert_eq!(
                url_join::is_host_or_subdomain(url, host),
                port::is_host_or_subdomain(url.to_string(), host.to_string()).expect("utils-rs"),
                "{url:?} {host:?}"
            );
        }
        assert_eq!(
            url_join::docs_base_segment(url),
            port::docs_base_segment(url.to_string()).expect("utils-rs"),
            "{url:?}"
        );
        for path in PATHS {
            assert_eq!(
                url_join::join_doc_path(url, path),
                port::join_doc_path(url.to_string(), path.to_string()).expect("utils-rs"),
                "{url:?} {path:?}"
            );
        }
    }
}
