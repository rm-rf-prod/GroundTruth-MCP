//! Integration test (kept out of src so the shipped crate includes none of its own sources).
//! The regex literals of the original's AUDIT_PATTERNS, compared with the re macro call sites here:
//! the same sources and flags in the same order (data/audit_regex_sites.json is written by
//! tools/gen-sources.mjs from the TypeScript syntax tree), each compiling on the linear matcher.

use gt_core::rx::Rx;

const FILES: [&str; 4] = [
    include_str!("../src/audit/cases_a.rs"),
    include_str!("../src/audit/cases_b.rs"),
    include_str!("../src/audit/cases_c.rs"),
    include_str!("../src/audit/cases_d.rs"),
];

/// The `(source, flags)` of every macro call in `src`, in order, and how many calls there are.
fn scan(src: &str) -> (Vec<(String, String)>, usize) {
    let (mut found, mut calls, mut rest) = (Vec::new(), 0, src);
    while let Some(at) = rest.find("re!(") {
        calls += 1;
        rest = &rest[at + 4..];
        let Some(body) = rest.trim_start().strip_prefix("r##\"") else {
            continue;
        };
        let Some(end) = body.find("\"##") else {
            continue;
        };
        let source = body[..end].to_owned();
        rest = body[end + 3..].trim_start();
        let mut flags = String::new();
        if let Some(after) = rest.strip_prefix(',') {
            let quoted = after.trim_start().strip_prefix('"');
            flags = quoted
                .and_then(|q| q.find('"').map(|e| q[..e].to_owned()))
                .unwrap_or_default();
        }
        found.push((source, flags));
    }
    (found, calls)
}

#[test]
fn every_call_site_is_written_as_a_raw_literal() {
    for f in FILES {
        let (found, calls) = scan(f);
        assert_eq!(found.len(), calls);
    }
}

#[test]
fn the_sources_are_the_originals_regex_literals_in_order() {
    let want: Vec<(String, String)> =
        serde_json::from_str(include_str!("../data/audit_regex_sites.json"))
            .expect("audit_regex_sites.json parses");
    let got: Vec<(String, String)> = FILES.iter().flat_map(|f| scan(f).0).collect();
    assert_eq!(got.len(), 144);
    assert_eq!(got.len(), want.len());
    for (i, (g, w)) in got.iter().zip(&want).enumerate() {
        assert_eq!(g, w, "regex site {i}");
    }
}

#[test]
fn every_regex_compiles() {
    for (i, (source, flags)) in FILES.iter().flat_map(|f| scan(f).0).enumerate() {
        assert!(
            Rx::try_new(&source, &flags).is_ok(),
            "regex site {i}: {source}"
        );
    }
}

#[test]
fn the_scanner_reads_flags_and_wrapped_calls() {
    let (found, calls) =
        scan("a(re!(r##\"x\\d\"##, \"i\")) b(re!(\n  r##\"y\"##,\n  \"i\"\n)) c(re!(r##\"z\"##))");
    assert_eq!(calls, 3);
    assert_eq!(
        found,
        [
            ("x\\d".into(), "i".into()),
            ("y".into(), "i".into()),
            ("z".into(), String::new())
        ]
    );
}
