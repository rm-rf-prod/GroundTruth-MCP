//! Shared by the tests of gt-docs (`test-support` only): every test gets its own stub on its own loopback address (own circuit
//! breaker, own host semaphore) and the disk cache goes to a temp dir, never to the user's.

use crate::hosts::Hosts;
use gt_net::stub::{Reply, Seen, Stub};
use std::collections::HashMap;
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::{Mutex, OnceLock, PoisonError};

static CACHE_DIR: OnceLock<tempfile::TempDir> = OnceLock::new();
static NEXT_ADDRESS: AtomicU8 = AtomicU8::new(2);

/// Fixes the disk cache directory before anything touches it.
pub fn init() {
    let dir = CACHE_DIR.get_or_init(|| tempfile::tempdir().expect("temp dir"));
    gt_net::constants::set_disk_cache_dir_for_tests(dir.path().to_str().expect("utf-8 path"));
}

/// A stub on a loopback address no other test of this binary uses.
pub async fn stub(handler: impl Fn(&Seen) -> Reply + Send + Sync + 'static) -> Stub {
    init();
    let n = NEXT_ADDRESS.fetch_add(1, Ordering::SeqCst);
    Stub::start_on(&format!("127.0.0.{n}"), handler).await
}

/// The fixed hosts, all pointing at `stub` (the real devdocs, which only ever reaches Jina).
pub fn hosts(stub: &Stub) -> Hosts {
    let base = format!("http://{}", stub.addr);
    Hosts {
        github_raw: format!("{base}/raw"),
        github_api: format!("{base}/api"),
        npm: format!("{base}/npm"),
        pypi: format!("{base}/pypi"),
        devdocs: "https://devdocs.io".to_string(),
        bcd: format!("{base}/bcd/"),
    }
}

/// A body of `n` characters that no content guard calls garbage.
pub fn prose(label: &str, n: usize) -> String {
    let mut text = format!("# {label}\n\n");
    let mut i = 0;
    while text.len() < n {
        text.push_str(&format!(
            "Paragraph {i} of {label} explains how the documented feature behaves in practice.\n\n"
        ));
        i += 1;
    }
    text
}

type Pages = Mutex<HashMap<String, Reply>>;

static JINA_SEEN: Mutex<Vec<String>> = Mutex::new(Vec::new());

/// The page URLs the Jina stub was asked for so far.
pub fn jina_requests() -> Vec<String> {
    JINA_SEEN
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .clone()
}

/// One Jina stub for the whole test binary: the Jina base is process-global, so tests register the page URL they
/// use (always a unique one) and the stub answers it; anything else gets a body too short to count. It lives on a
/// runtime of its own, since the runtime of the test that started it ends with that test.
pub async fn jina() -> &'static Pages {
    static PAGES: OnceLock<Pages> = OnceLock::new();
    static STARTED: OnceLock<()> = OnceLock::new();
    let pages = PAGES.get_or_init(|| Mutex::new(HashMap::new()));
    STARTED.get_or_init(|| {
        let (ready, started) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let runtime = tokio::runtime::Builder::new_multi_thread()
                .worker_threads(1)
                .enable_all()
                .build()
                .expect("runtime");
            runtime.block_on(async move {
                let stub = self::stub(|seen| {
                    let wanted = seen.path.trim_start_matches('/').to_string();
                    JINA_SEEN
                        .lock()
                        .unwrap_or_else(PoisonError::into_inner)
                        .push(wanted.clone());
                    let pages = PAGES.get().expect("pages");
                    let pages = pages.lock().unwrap_or_else(PoisonError::into_inner);
                    pages
                        .get(&wanted)
                        .cloned()
                        .unwrap_or_else(|| Reply::ok("none"))
                })
                .await;
                gt_net::testing::set_jina_base(Some(&format!("http://{}", stub.addr)));
                ready.send(()).expect("the test is waiting");
                std::future::pending::<()>().await;
            });
        });
        started.recv().expect("the Jina stub started");
    });
    pages
}

/// Registers the answer Jina gives for `url`.
pub async fn jina_page(url: &str, body: &str) {
    jina()
        .await
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .insert(url.to_string(), Reply::ok(body));
}

/// Waits until `check` holds (background work finished), at most five seconds.
pub async fn eventually(mut check: impl FnMut() -> bool) {
    for _ in 0..100 {
        if check() {
            return;
        }
        tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    }
    panic!("the background work did not finish");
}
