//! Compiled patterns whose source is built at run time (a topic token), kept so a repeated one compiles once.

use super::rx::Rx;
use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};

/// Entries kept; a full cache starts over, so memory stays bounded whatever the callers ask for.
const MAX_ENTRIES: usize = 512;

type Compiled = HashMap<(String, String), Arc<Rx>>;

static CACHE: Mutex<Option<Compiled>> = Mutex::new(None);

/// `new RegExp(source, flags)`, compiled once per distinct pair.
pub fn cached(source: &str, flags: &str) -> Result<Arc<Rx>, String> {
    let key = (source.to_owned(), flags.to_owned());
    if let Some(found) = CACHE
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .as_ref()
        .and_then(|m| m.get(&key))
    {
        return Ok(Arc::clone(found));
    }
    let rx = Arc::new(Rx::try_new(source, flags)?);
    let mut guard = CACHE.lock().unwrap_or_else(PoisonError::into_inner);
    let map = guard.get_or_insert_with(HashMap::new);
    if map.len() >= MAX_ENTRIES {
        map.clear();
    }
    map.insert(key, Arc::clone(&rx));
    Ok(rx)
}
