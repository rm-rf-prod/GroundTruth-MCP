use crate::lru_cache::*;

const NOW: f64 = 1_000_000.0;

fn cache(max: usize, chars: usize) -> LruCache<String> {
    LruCache::new(max, chars)
}

#[test]
fn a_hit_reports_its_expiry_and_becomes_the_newest() {
    let mut c = cache(2, usize::MAX);
    c.set_at("a", "1".into(), 100.0, NOW);
    c.set_at("b", "2".into(), 100.0, NOW);
    assert_eq!(
        c.get_at("a", NOW, 0.0),
        Some(Hit {
            data: "1".into(),
            expires_at: NOW + 100.0
        })
    );
    c.set_at("c", "3".into(), 100.0, NOW);
    assert!(c.get_at("b", NOW, 0.0).is_none());
    assert!(c.get_at("a", NOW, 0.0).is_some());
}

#[test]
fn stale_entries_are_served_inside_the_window_and_dropped_after_it() {
    let mut c = cache(5, usize::MAX);
    c.set_at("k", "v".into(), 100.0, NOW);
    assert!(c.get_at("k", NOW + 100.0 + 50.0, 50.0).is_some());
    assert!(c.get_at("k", NOW + 100.0 + 51.0, 50.0).is_none());
    assert_eq!(c.size(), 0);
}

#[test]
fn the_character_budget_counts_utf16_units_and_evicts_oldest_first() {
    let mut c = cache(10, 6);
    c.set_at("a", "aaa".into(), 1000.0, NOW);
    c.set_at("b", "bbb".into(), 1000.0, NOW);
    c.set_at("c", "c".into(), 1000.0, NOW);
    assert!(c.get_at("a", NOW, 0.0).is_none());
    assert!(c.get_at("b", NOW, 0.0).is_some());
    c.set_at("d", "\u{1F600}\u{1F600}".into(), 1000.0, NOW);
    assert!(c.get_at("b", NOW, 0.0).is_none());
    assert!(c.get_at("d", NOW, 0.0).is_some());
}

#[test]
fn a_value_over_the_budget_is_not_stored_and_drops_the_old_one() {
    let mut c = cache(10, 4);
    c.set_at("a", "ok".into(), 1000.0, NOW);
    c.set_at("a", "too long".into(), 1000.0, NOW);
    assert_eq!(c.size(), 0);
}

#[test]
fn replacing_a_key_frees_its_budget_and_does_not_evict_others() {
    let mut c = cache(2, 10);
    c.set_at("a", "12345".into(), 1000.0, NOW);
    c.set_at("b", "12345".into(), 1000.0, NOW);
    c.set_at("a", "123456".into(), 1000.0, NOW);
    assert!(c.get_at("b", NOW, 0.0).is_none());
    assert!(c.get_at("a", NOW, 0.0).is_some());
    c.clear();
    assert_eq!(c.size(), 0);
}

#[test]
fn shared_caches_use_the_default_ttl() {
    let shared: SharedLru<String> = SharedLru::new(3, usize::MAX);
    shared.set("k", "v".into());
    assert_eq!(shared.get("k").as_deref(), Some("v"));
    assert!(shared.has("k"));
    let hit = shared.get_revalidating("k", 0.0).unwrap();
    assert!(hit.expires_at > crate::clock::now_ms());
    shared.set_ttl("gone", "x".into(), -10_000_000.0);
    assert!(shared.get_revalidating("gone", 0.0).is_none());
    assert_eq!(shared.size(), 1);
}
