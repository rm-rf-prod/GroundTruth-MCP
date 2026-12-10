//! `src/services/http/single-flight.ts`: one task per key at a time. Concurrent callers join it, and it
//! runs detached, so the caller that happened to start it cannot cancel it for the others.

use futures::FutureExt;
use futures::future::{BoxFuture, Shared};
use std::collections::HashMap;
use std::future::Future;
use std::sync::{Mutex, PoisonError};

type Flight<T> = (u64, Shared<BoxFuture<'static, T>>);

/// The tasks in flight by key; one map per kind of work.
pub struct FlightMap<T: Clone> {
    flights: Mutex<HashMap<String, Flight<T>>>,
    next_id: Mutex<u64>,
}

impl<T: Clone> Default for FlightMap<T> {
    fn default() -> Self {
        FlightMap {
            flights: Mutex::new(HashMap::new()),
            next_id: Mutex::new(0),
        }
    }
}

impl<T: Clone> FlightMap<T> {
    pub fn new() -> Self {
        FlightMap::default()
    }

    pub fn len(&self) -> usize {
        self.flights
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

/// Takes the flight out of the map when its task ends, also when the task panics (a stuck entry would answer
/// the default for that key forever).
struct Landing<T: Clone + 'static> {
    map: &'static FlightMap<T>,
    key: String,
    id: u64,
}

impl<T: Clone> Drop for Landing<T> {
    fn drop(&mut self) {
        let mut flights = self
            .map
            .flights
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        if flights
            .get(&self.key)
            .is_some_and(|(current, _)| *current == self.id)
        {
            flights.remove(&self.key);
        }
    }
}

/// `singleFlight(map, key, fn)`. A task that panics answers `T::default()` (no content) to everyone waiting.
pub async fn single_flight<T, F, Fut>(map: &'static FlightMap<T>, key: &str, f: F) -> T
where
    T: Clone + Default + Send + Sync + 'static,
    F: FnOnce() -> Fut,
    Fut: Future<Output = T> + Send + 'static,
{
    let shared = {
        let mut flights = map.flights.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some((_, running)) = flights.get(key) {
            running.clone()
        } else {
            let id = {
                let mut next = map.next_id.lock().unwrap_or_else(PoisonError::into_inner);
                *next += 1;
                *next
            };
            let work = f();
            let landing = Landing {
                map,
                key: key.to_string(),
                id,
            };
            let task = tokio::spawn(async move {
                let _landing = landing;
                work.await
            });
            let shared: Shared<BoxFuture<'static, T>> =
                async move { task.await.unwrap_or_default() }
                    .boxed()
                    .shared();
            flights.insert(key.to_string(), (id, shared.clone()));
            shared
        }
    };
    shared.await
}
