//! scripts/enrich-registry.mjs and scripts/apply-enrichment.mjs.

use crate::harness::Pair;

const REGISTRY: &str = r#"export const R = [
  {
    id: "next",
    name: "Next.js",
    docsUrl: "https://nextjs.org/docs",
  },
  {
    id: "react",
    docsUrl: "https://react.dev/",
    bestPracticesPaths: ["/x"],
  },
  {
    id: "mdn/css",
    docsUrl: "https://nextjs.org/",
  },
  {
    id: "odd",
    docsUrl: "not a url",
  },
  {
    id: "nodocs",
    name: "N",
  },
  {
    id: "svelte",
    docsUrl: "https://svelte.dev/docs",
    urlPatterns: ["/p"],
  },
  {
    id: "other",
    docsUrl: "https://unknown.example.org/",
  },
];
"#;

#[test]
fn enrich_registry_adds_the_missing_tables() {
    let (a, _) = Pair::once(
        &[("docs/private/registry.ts", REGISTRY)],
        "enrich-registry",
        &[],
        &[],
    );
    assert!(
        a.stdout.starts_with("Added bestPracticesPaths to "),
        "{}",
        a.stdout
    );
}

#[test]
fn enrich_registry_follows_the_replace_rules_of_js() {
    let dollars = REGISTRY.replace("name: \"Next.js\"", "name: \"cost $$5 $& $1 $'\"");
    Pair::once(
        &[("docs/private/registry.ts", dollars.as_str())],
        "enrich-registry",
        &[],
        &[],
    );
    let crlf = REGISTRY.replace('\n', "\r\n");
    Pair::once(
        &[("docs/private/registry.ts", crlf.as_str())],
        "enrich-registry",
        &[],
        &[],
    );
    let same_block_twice = format!("{REGISTRY}{REGISTRY}");
    Pair::once(
        &[("docs/private/registry.ts", same_block_twice.as_str())],
        "enrich-registry",
        &[],
        &[],
    );
}

#[test]
fn enrich_registry_edge_files() {
    Pair::once(
        &[("docs/private/registry.ts", "")],
        "enrich-registry",
        &[],
        &[],
    );
    Pair::once(&[], "enrich-registry", &[], &[]);
    let two = "  {\n    id: \"a\",\n    docsUrl: \"https://react.dev/x\",\n  },\n  {\n    id: \"b\",\n    docsUrl: \"https://nextjs.org/y\"\n  }\n";
    Pair::once(
        &[("docs/private/registry.ts", two)],
        "enrich-registry",
        &[],
        &[],
    );
}

fn data() -> String {
    r#"{"next": {"bestPracticesPaths": ["/x", "/y"], "urlPatterns": ["/p/{slug}"]}, "react": {"urlPatterns": ["/n"]}, "svelte": {"bestPracticesPaths": ["/z"], "urlPatterns": ["/q"]}, "n.xt": {"urlPatterns": ["/r"]}, "zz": {"urlPatterns": ["/q"]}, "other": {}}"#.to_owned()
}

fn apply(data: &str, arg: &[&str]) -> (String, String) {
    let pair = Pair::new(&[
        ("docs/private/registry.ts", REGISTRY),
        ("data.json", data),
        ("data.txt", "{}"),
        ("dir.json/x", ""),
    ]);
    let mut p = pair;
    p.orig.subs.push((
        "node scripts/apply-enrichment.mjs".to_owned(),
        "gt-scripts apply-enrichment".to_owned(),
    ));
    let (a, _) = p.run("apply-enrichment", arg, &[]);
    (a.stdout, p.port.read("docs/private/registry.ts"))
}

#[test]
fn apply_enrichment_adds_per_entry() {
    let (out, got) = apply(&data(), &["data.json"]);
    assert!(out.starts_with("Applied: "), "{out}");
    assert!(got.contains("bestPracticesPaths: [\"/x\",\"/y\"]"), "{got}");
}

#[test]
fn apply_enrichment_odd_json() {
    for json in [
        "{}",
        "[]",
        "null",
        "7",
        "\"ab\"",
        "[null]",
        "{\"next\": null}",
        "{\"next\": 5}",
        "{\"next\": {\"urlPatterns\": 1}}",
        "{",
        "",
        "{\"a\": {\"urlPatterns\": [\"/x\\u0000\"]}}",
        "-0",
        "1e400",
        "-1e400",
        "[-0]",
        "[1e400]",
        "{\"next\": -0}",
        "{\"next\": 1e400}",
        "{\"next\": {\"urlPatterns\": -0}}",
        "{\"next\": {\"urlPatterns\": 1e400}}",
        "{\"next\": {\"bestPracticesPaths\": -1e400, \"urlPatterns\": [1e400, -0]}}",
    ] {
        apply(json, &["data.json"]);
    }
}

#[test]
fn apply_enrichment_checks_its_argument_first() {
    for arg in [
        vec![],
        vec![""],
        vec!["/etc/x.json"],
        vec!["nope.json"],
        vec!["data.txt"],
        vec!["dir.json"],
        vec!["../x.json"],
        vec!["a b.json"],
        vec!["%2e%2e%2fx.json"],
        vec!["C:a.json"],
        vec!["//x.json"],
        vec!["%5C%5Cx.json"],
        vec!["data.json%00"],
        vec!["data.JSON"],
        vec!["data.json", "extra"],
    ] {
        apply(&data(), &arg);
    }
}

#[test]
fn apply_enrichment_with_a_missing_registry() {
    let pair = Pair::new(&[("data.json", "{}")]);
    pair.run("apply-enrichment", &["data.json"], &[]);
}
