use crate::clock::now_ms;
use crate::disk_cache::{DiskCache, key_hash, read_entry};
use std::fs;
use std::time::{Duration, SystemTime};

fn cache() -> (tempfile::TempDir, DiskCache) {
    let dir = tempfile::tempdir().expect("tempdir");
    let cache = DiskCache::new(dir.path());
    (dir, cache)
}

fn put(cache: &DiskCache, key: &str, content: &str) {
    fs::create_dir_all(cache.dir()).expect("dir");
    fs::write(cache.key_to_path(key), content).expect("write");
}

#[test]
fn key_hash_is_sha256_of_the_utf8_key() {
    let hash = key_hash("abc");
    assert_eq!(hash.len(), 64);
    assert!(hash.starts_with("ba7816bf8f01cfea414140de5dae2223"));
    assert!(key_hash("grüße").starts_with(&key_hash("grüße")[..8]));
    assert_ne!(key_hash("a"), key_hash("b"));
}

#[test]
fn read_entry_wants_a_string_data_and_a_number_expiry() {
    assert_eq!(
        read_entry(r#"{"data":"x","expiresAt":5}"#),
        Some(("x".to_string(), 5.0))
    );
    assert_eq!(
        read_entry(r#"{"data":"x","expiresAt":5,"contentHash":"h"}"#),
        Some(("x".to_string(), 5.0))
    );
    for bad in [
        "null",
        "[]",
        "7",
        r#"{"data":1,"expiresAt":1}"#,
        r#"{"data":"x"}"#,
        r#"{"data":"x","expiresAt":"1"}"#,
        "{",
        "",
    ] {
        assert_eq!(read_entry(bad), None, "{bad}");
    }
}

#[tokio::test]
async fn set_then_get_round_trips_in_the_original_file_shape() {
    let (_dir, cache) = cache();
    cache
        .set("k", "line\n\u{1f600} \"quoted\"".to_string(), 60_000.0)
        .await;
    assert_eq!(
        cache.get("k").await.as_deref(),
        Some("line\n\u{1f600} \"quoted\"")
    );
    let text = fs::read_to_string(cache.key_to_path("k")).expect("file");
    assert!(text.starts_with(r#"{"data":"line\n"#), "{text}");
    let (_, expires) = read_entry(&text).expect("entry");
    assert!((expires - (now_ms() + 60_000.0)).abs() < 5_000.0);
    assert_eq!(cache.get("missing").await, None);
}

#[tokio::test]
async fn expired_entries_are_removed_unless_inside_the_stale_window() {
    let (_dir, cache) = cache();
    put(
        &cache,
        "old",
        &format!(r#"{{"data":"v","expiresAt":{}}}"#, now_ms() - 10_000.0),
    );
    let stale = cache
        .get_revalidating("old", 60_000.0)
        .await
        .expect("within window");
    assert_eq!(stale.data, "v");
    assert!(stale.expires_at < now_ms());
    assert!(cache.key_to_path("old").exists());
    assert!(cache.get_revalidating("old", 5_000.0).await.is_none());
    assert!(!cache.key_to_path("old").exists());
}

#[tokio::test]
async fn corrupt_entries_are_removed_on_read() {
    let (_dir, cache) = cache();
    for (key, content) in [
        ("a", "{"),
        ("b", "[]"),
        ("c", r#"{"data":3,"expiresAt":1}"#),
    ] {
        put(&cache, key, content);
        assert_eq!(cache.get(key).await, None, "{key}");
        assert!(!cache.key_to_path(key).exists(), "{key}");
    }
}

#[tokio::test]
async fn has_checks_expiry_without_removing() {
    let (_dir, cache) = cache();
    put(
        &cache,
        "live",
        &format!(r#"{{"data":1,"expiresAt":{}}}"#, now_ms() + 60_000.0),
    );
    put(&cache, "dead", r#"{"data":"x","expiresAt":1}"#);
    put(&cache, "bad", "[]");
    assert!(cache.has("live").await);
    assert!(!cache.has("dead").await);
    assert!(!cache.has("bad").await);
    assert!(!cache.has("none").await);
    assert!(cache.key_to_path("dead").exists());
}

#[tokio::test]
async fn prune_drops_the_oldest_over_the_cap_and_only_old_temp_files() {
    let (_dir, cache) = cache();
    for (i, key) in ["a", "b", "c", "d"].iter().enumerate() {
        put(&cache, key, r#"{"data":"x","expiresAt":9999999999999}"#);
        let file = fs::File::options()
            .write(true)
            .open(cache.key_to_path(key))
            .expect("open");
        file.set_modified(SystemTime::now() - Duration::from_secs(100 - i as u64))
            .expect("mtime");
    }
    let old_tmp = cache.dir().join("x.json.aa.tmp");
    let new_tmp = cache.dir().join("y.json.bb.tmp");
    fs::write(&old_tmp, "t").expect("tmp");
    fs::write(&new_tmp, "t").expect("tmp");
    fs::File::options()
        .write(true)
        .open(&old_tmp)
        .expect("open")
        .set_modified(SystemTime::now() - Duration::from_secs(3600))
        .expect("mtime");
    assert_eq!(cache.prune(2).await, 3);
    assert!(!old_tmp.exists() && new_tmp.exists());
    assert!(!cache.key_to_path("a").exists() && !cache.key_to_path("b").exists());
    assert!(cache.key_to_path("c").exists() && cache.key_to_path("d").exists());
    assert_eq!(cache.prune(2).await, 0);
}

#[tokio::test]
async fn detached_writes_finish_before_flush_returns() {
    let (_dir, cache) = cache();
    for i in 0..20 {
        cache.set_detached(&format!("k{i}"), format!("v{i}"), 60_000.0);
    }
    DiskCache::flush().await;
    for i in 0..20 {
        assert_eq!(cache.get(&format!("k{i}")).await, Some(format!("v{i}")));
    }
}

#[tokio::test]
async fn a_write_into_a_missing_parent_fails_quietly() {
    let dir = tempfile::tempdir().expect("tempdir");
    let blocker = dir.path().join("file");
    fs::write(&blocker, "x").expect("file");
    let cache = DiskCache::new(blocker.join("sub"));
    cache.set("k", "v".to_string(), 1_000.0).await;
    assert_eq!(cache.get("k").await, None);
    assert!(!cache.has("k").await);
    assert_eq!(cache.prune(1).await, 0);
}
