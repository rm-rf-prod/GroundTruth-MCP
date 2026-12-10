use crate::snippets_report::render_no_index;
use crate::snippets_resolve::{SnippetResolved, resolve_snippet_target};

fn message(id: &str) -> String {
    match resolve_snippet_target(id) {
        SnippetResolved::Message(m) => m,
        SnippetResolved::Target(t) => panic!("{id} resolved to {t:?}"),
    }
}

#[test]
fn no_index_text_has_no_notice_and_no_structured_content() {
    let r = render_no_index("Zod");
    assert!(r.get("structuredContent").is_none());
    let text = r["content"][0]["text"].as_str().expect("text");
    assert!(
        text.starts_with("No snippets indexed for \"Zod\".\n\n**What to try next:**"),
        "{text}"
    );
    assert!(text.ends_with("- Re-run with refresh:true if the cache may be stale"));
}

#[test]
fn identifiers_resolve_like_gt_get_docs() {
    assert_eq!(message("npm:../x"), "Invalid npm package name: \"../x\".");
    assert_eq!(message("pypi:a b"), "Invalid PyPI package name: \"a b\".");
    assert_eq!(
        message("http://localhost/"),
        "URL not allowed: must be a public HTTPS address."
    );
    assert_eq!(
        message("nothing-here"),
        "Could not resolve \"nothing-here\". Run gt_resolve_library first."
    );
    let SnippetResolved::Target(t) = resolve_snippet_target("npm:left-pad") else {
        panic!("npm target")
    };
    assert_eq!(
        (
            t.library.as_str(),
            t.docs_url.as_str(),
            t.display_name.as_str()
        ),
        (
            "npm:left-pad",
            "https://www.npmjs.com/package/left-pad",
            "left-pad"
        )
    );
    let SnippetResolved::Target(t) = resolve_snippet_target("https://example.com/a") else {
        panic!("url target")
    };
    assert_eq!(
        (t.library.as_str(), t.display_name.as_str()),
        ("https://example.com/a", "example.com")
    );
    let SnippetResolved::Target(entry) = resolve_snippet_target("nextjs") else {
        panic!("registry target")
    };
    assert_ne!(entry.library, "nextjs");
}
