use super::*;
use std::cmp::Ordering;

fn ids(list: &[&Value]) -> Vec<String> {
    list.iter()
        .map(|e| e["id"].as_str().unwrap_or_default().to_owned())
        .collect()
}

#[test]
fn lookups_find_the_entries_the_original_tests_name() {
    assert_eq!(
        lookup_by_id("vercel/next.js").map(|e| e["name"].clone()),
        Some("Next.js".into())
    );
    assert!(lookup_by_id("does/not-exist").is_none());
    assert!(lookup_by_id("VERCEL/NEXT.JS").is_none());
    assert_eq!(
        lookup_by_alias("REACT").map(|e| e["id"].clone()),
        Some("facebook/react".into())
    );
    assert_eq!(
        lookup_by_alias("next").map(|e| e["name"].clone()),
        Some("Next.js".into())
    );
    assert_eq!(
        lookup_by_alias("nextjs").map(|e| e["name"].clone()),
        Some("Next.js".into())
    );
    assert_eq!(
        lookup_by_alias("tailwindcss").map(|e| e["name"].clone()),
        Some("Tailwind CSS".into())
    );
    assert!(lookup_by_alias("absolutely-unknown-lib-xyz").is_none());
    assert_eq!(
        lookup_by_alias("junit 5").map(|e| e["id"].clone()),
        Some("junit-team/junit5".into())
    );
}

#[test]
fn every_registry_id_looks_itself_up() {
    for e in gt_registry::entries() {
        let id = e["id"].as_str().unwrap_or_default();
        assert_eq!(lookup_by_id(id), Some(e), "{id}");
    }
}

#[test]
fn an_exact_name_comes_first() {
    let r = fuzzy_search("React", None, None);
    assert_eq!(r[0]["name"], "React");
    assert_eq!(r.len(), 5);
}

#[test]
fn limit_and_min_score_follow_slice_and_comparison() {
    assert!(fuzzy_search("js", Some(3.0), None).len() <= 3);
    assert!(fuzzy_search("zzzzzzzzzzzzzzzzz", None, None).is_empty());
    assert!(ids(&fuzzy_search("vue", None, None)).contains(&"vuejs/vue".to_owned()));
    assert!(fuzzy_search("bundler", Some(1.0), Some(20.0)).is_empty());
    assert_eq!(
        ids(&fuzzy_search("vite", Some(1.0), Some(20.0))),
        ["vitejs/vite"]
    );
    assert!(fuzzy_search("react", Some(f64::NAN), None).is_empty());
    assert!(fuzzy_search("react", None, Some(f64::NAN)).is_empty());
    assert_eq!(fuzzy_search("react", Some(2.9), None).len(), 2);
    assert_eq!(
        fuzzy_search("react", Some(f64::INFINITY), Some(0.0)).len(),
        gt_registry::entries().len()
    );
    assert_eq!(
        fuzzy_search("", Some(f64::INFINITY), None).len(),
        gt_registry::entries().len()
    );
    assert_eq!(
        fuzzy_search("", Some(-1.0), None).len(),
        gt_registry::entries().len() - 1
    );
    assert_eq!(fuzzy_search("", Some(-1e9), None).len(), 0);
    assert_eq!(fuzzy_search("", Some(-0.5), None).len(), 0);
}

#[test]
fn slice_len_is_array_slice() {
    assert_eq!(slice_len(10, 3.7), 3);
    assert_eq!(slice_len(10, -3.0), 7);
    assert_eq!(slice_len(10, -30.0), 0);
    assert_eq!(slice_len(10, f64::INFINITY), 10);
    assert_eq!(slice_len(10, f64::NEG_INFINITY), 0);
    assert_eq!(slice_len(10, f64::NAN), 0);
    assert_eq!(slice_len(10, -0.0), 0);
}

#[test]
fn results_are_ordered_by_score_then_name_length_then_id() {
    let all = fuzzy_search("js", Some(f64::INFINITY), None);
    let keyed: Vec<(i64, usize, String)> = all
        .iter()
        .map(|e| {
            let row = ROWS
                .iter()
                .find(|r| r.entry == *e)
                .map(|r| (score(r, "js"), r.name_len));
            let (s, n) = row.unwrap_or_default();
            (-s, n, e["id"].as_str().unwrap_or_default().to_owned())
        })
        .collect();
    for w in keyed.windows(2) {
        let by_key = w[0].0.cmp(&w[1].0).then(w[0].1.cmp(&w[1].1));
        assert!(by_key != Ordering::Greater);
        if by_key == Ordering::Equal {
            assert_eq!(locale_compare(&w[0].2, &w[1].2), Ordering::Less);
        }
    }
    assert!(keyed.len() > 100);
}

#[test]
fn a_unicode_query_lowercases_like_js() {
    assert!(fuzzy_search("\u{130}", None, None).is_empty());
    assert!(!fuzzy_search("REACT", None, None).is_empty());
}
