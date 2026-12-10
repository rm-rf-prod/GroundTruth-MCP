use crate::docs_resolve::{
    Resolved, is_valid_package_name, resolve_docs_target, resolve_library_from_id,
};

fn message(id: &str) -> String {
    match resolve_docs_target(id, None) {
        Resolved::Message(m) => m,
        Resolved::Target(t) => panic!("{id} resolved to {t:?}"),
    }
}

fn target(id: &str) -> crate::docs_resolve::DocsTarget {
    match resolve_docs_target(id, None) {
        Resolved::Target(t) => t,
        Resolved::Message(m) => panic!("{id}: {m}"),
    }
}

#[test]
fn package_names_follow_the_original_bounds() {
    for good in ["left-pad", "@scope/pkg", "a.b_c", "UPPER", &"x".repeat(214)] {
        assert!(is_valid_package_name(good), "{good}");
    }
    for bad in [
        "",
        "a..b",
        "a//b",
        "@a/b/c",
        "bad name",
        "a/b/c",
        &"x".repeat(215),
    ] {
        assert!(!is_valid_package_name(bad), "{bad}");
    }
}

#[test]
fn unusable_identifiers_become_messages() {
    assert_eq!(
        message("npm:../evil"),
        "Invalid npm package name: \"../evil\"."
    );
    assert_eq!(
        message("pypi:bad name"),
        "Invalid PyPI package name: \"bad name\"."
    );
    assert_eq!(message("Bad Name"), "Invalid library name: \"Bad Name\".");
    assert_eq!(
        message("http://localhost/x"),
        "URL not allowed: must be a public HTTPS address."
    );
    assert_eq!(
        message("127.0.0.1"),
        "URL not allowed: \"127.0.0.1\" resolves to a private/internal target. Must be a public host."
    );
}

#[test]
fn identifiers_without_an_entry_map_to_their_pages() {
    assert_eq!(
        target("npm:left-pad").docs_url,
        "https://www.npmjs.com/package/left-pad"
    );
    assert_eq!(
        target("pypi:requests").docs_url,
        "https://pypi.org/project/requests"
    );
    assert_eq!(target("left-pad").display_name, "left-pad");
    let dotted = target("docs.example.com");
    assert_eq!(
        (dotted.docs_url.as_str(), dotted.display_name.as_str()),
        ("https://docs.example.com", "docs.example.com")
    );
    let url = target("https://example.com/docs");
    assert_eq!(
        (url.docs_url.as_str(), url.display_name.as_str()),
        ("https://example.com/docs", "example.com")
    );
    assert!(
        url.github_url.is_none() && url.llms_txt_url.is_none() && url.llms_full_txt_url.is_none()
    );
}

#[test]
fn a_registry_entry_wins_over_the_identifier() {
    let entry = resolve_library_from_id("nextjs").expect("alias of a registry entry");
    assert_eq!(
        resolve_library_from_id(entry.id()).map(|e| e.id()),
        Some(entry.id())
    );
    let Resolved::Target(t) = resolve_docs_target("nextjs", Some(entry)) else {
        panic!("entry target")
    };
    assert_eq!(
        (t.display_name.as_str(), t.docs_url.as_str()),
        (entry.name(), entry.docs_url())
    );
    assert!(resolve_library_from_id("no-such-library").is_none());
}
