use super::*;

fn s(x: &str) -> String {
    x.to_owned()
}

#[test]
fn noise_keeps_casing_and_the_can_i_use_idiom() {
    assert_eq!(
        remove_noise(s("  Please use gt for React ")).unwrap(),
        "for React"
    );
    assert_eq!(strip_noise(s("can i use Grid")).unwrap(), "can i use grid");
    assert_eq!(
        remove_noise(s("browser-use react-use")).unwrap(),
        "browser-use react-use"
    );
    assert_eq!(remove_noise(s("")).unwrap(), "");
}

#[test]
fn project_level_invocation() {
    assert!(is_project_level_invocation(s("use gt")).unwrap());
    assert!(is_project_level_invocation(s("scan my code")).unwrap());
    assert!(!is_project_level_invocation(s("react hooks")).unwrap());
}

#[test]
fn migration_versions_both_shapes() {
    let v = |t: &str| extract_migration_versions(s(t)).unwrap().to_string();
    assert_eq!(
        v("upgrade next from v14.2 to 15"),
        r#"{"from":"14.2","to":"15"}"#
    );
    assert_eq!(v("react 18->19"), r#"{"from":"18","to":"19"}"#);
    assert_eq!(v("react hooks"), "{}");
}

#[test]
fn topic_markers_in_order() {
    let t = |x: &str| extract_topic(s(x)).unwrap();
    assert_eq!(
        t("docs about tailwind v4 container queries"),
        Some(s("tailwind v4 container queries"))
    );
    assert_eq!(
        t("regarding vue-router guards"),
        Some(s("vue-router guards"))
    );
    assert_eq!(t("say 'zod refine' please"), Some(s("zod refine")));
    assert_eq!(t("hooks"), None);
}

#[test]
fn residual_topic_drops_library_words_and_filler() {
    let r = |q: &str, p: &[&str]| residual_topic(s(q), p.iter().map(|x| s(x)).collect()).unwrap();
    assert_eq!(
        r("how do I clean up subscription useEffect", &[]),
        Some(s("clean up subscription useEffect"))
    );
    assert_eq!(
        r("react hooks best practices", &["best practices"]),
        Some(s("react hooks"))
    );
    assert_eq!(r("in the", &[]), None);
    let long = "word ".repeat(80);
    assert!(r(&long, &[]).unwrap().chars().count() <= 200);
}

#[test]
fn tokenize_splits_and_trims_edges() {
    assert_eq!(
        tokenize(s("(react) [vue], @scope/pkg. c++")).unwrap(),
        ["react", "vue", "@scope/pkg", "c++"]
    );
    assert!(tokenize(s(&"a".repeat(61))).unwrap().is_empty());
}

#[test]
fn resolve_name_exact_normalised_and_versioned() {
    let id = |n: &str| {
        resolve_name(s(n))
            .unwrap()
            .map(|e| e["id"].as_str().unwrap_or_default().to_owned())
    };
    assert_eq!(id("React"), Some(s("facebook/react")));
    assert_eq!(id("next js"), Some(s("vercel/next.js")));
    assert_eq!(id("vue3"), Some(s("vuejs/vue")));
    assert_eq!(id("constructor"), None);
    assert_eq!(id(""), None);
}

#[test]
fn routing_table_has_eleven_backticked_rows() {
    let t = render_routing_table().unwrap();
    assert_eq!(t.lines().filter(|l| l.starts_with("| `")).count(), 11);
}
