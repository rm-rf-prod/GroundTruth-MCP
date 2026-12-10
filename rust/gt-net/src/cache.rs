//! `src/services/cache.ts`: the shared cache instances.

use crate::disk_cache::DiskCache;
use crate::lru_cache::SharedLru;
use crate::types::{LibraryMatch, LlmsProbe};
use std::sync::LazyLock;

static DOC_CACHE: LazyLock<SharedLru<String>> = LazyLock::new(|| SharedLru::new(200, 32_000_000));
static RESOLVE_CACHE: LazyLock<SharedLru<LibraryMatch>> =
    LazyLock::new(|| SharedLru::new(500, usize::MAX));
static LLMS_PROBE_CACHE: LazyLock<SharedLru<LlmsProbe>> =
    LazyLock::new(|| SharedLru::new(500, usize::MAX));
static DISK_DOC_CACHE: LazyLock<DiskCache> =
    LazyLock::new(|| DiskCache::new(crate::constants::disk_cache_dir()));

/// `docCache`: documentation text, 200 entries, 32 million characters.
pub fn doc_cache() -> &'static SharedLru<String> {
    &DOC_CACHE
}

/// `resolveCache`.
pub fn resolve_cache() -> &'static SharedLru<LibraryMatch> {
    &RESOLVE_CACHE
}

/// `llmsProbeCache`.
pub fn llms_probe_cache() -> &'static SharedLru<LlmsProbe> {
    &LLMS_PROBE_CACHE
}

/// `diskDocCache`: persists across runs, in GT_CACHE_DIR (default `~/.gt-mcp-cache`).
pub fn disk_doc_cache() -> &'static DiskCache {
    &DISK_DOC_CACHE
}
