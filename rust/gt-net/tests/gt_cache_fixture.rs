//! Every entry of rust/fixtures/gt-cache, read through the Rust cache, against what the original
//! DiskCache returns for the same entry (tests/data/gt-cache-expected.json, made by tools/gen-gt-cache-expected.mjs).

use gt_net::disk_cache::{DiskCache, key_hash};
use serde_json::Value;
use std::path::Path;

const MAX_STALE_MS: f64 = 1000.0;

fn copy_fixture(into: &Path) -> usize {
    let from = Path::new(env!("CARGO_MANIFEST_DIR")).join("../fixtures/gt-cache");
    let mut copied = 0;
    for entry in std::fs::read_dir(from).expect("fixture dir") {
        let entry = entry.expect("dir entry");
        std::fs::copy(entry.path(), into.join(entry.file_name())).expect("copy");
        copied += 1;
    }
    copied
}

fn expected() -> Vec<Value> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/gt-cache-expected.json");
    let text = std::fs::read_to_string(path).expect("expected list");
    serde_json::from_str::<Vec<Value>>(&text).expect("expected json")
}

#[tokio::test]
async fn every_fixture_entry_reads_like_the_original() {
    let dir = tempfile::tempdir().expect("tempdir");
    let copied = copy_fixture(dir.path());
    let cache = DiskCache::new(dir.path());
    let rows = expected();
    assert_eq!(copied, 70);
    assert_eq!(rows.len(), copied);
    let (mut keyed, mut hits) = (0, 0);
    for row in &rows {
        let hash = row["hash"].as_str().expect("hash");
        let path = dir.path().join(format!("{hash}.json"));
        let hit = cache.read_path(&path, MAX_STALE_MS).await;
        if let Some(key) = row["key"].as_str() {
            keyed += 1;
            assert_eq!(key_hash(key), hash, "key derivation for {hash}");
            assert_eq!(cache.key_to_path(key), path);
            let by_key = cache.get_revalidating(key, MAX_STALE_MS).await;
            assert_eq!(
                by_key.as_ref().map(|h| &h.data),
                hit.as_ref().map(|h| &h.data)
            );
        }
        assert_eq!(row["hit"].as_bool(), Some(hit.is_some()), "hit for {hash}");
        let Some(hit) = hit else { continue };
        hits += 1;
        assert_eq!(
            Some(hit.data.as_str()),
            row["data"].as_str(),
            "data for {hash}"
        );
        assert_eq!(
            Some(hit.expires_at),
            row["expiresAt"].as_f64(),
            "expiresAt for {hash}"
        );
        assert_eq!(
            Some(hit.data.chars().map(char::len_utf16).sum::<usize>() as u64),
            row["dataLen"].as_u64()
        );
    }
    assert_eq!((keyed, hits), (57, 70));
}
