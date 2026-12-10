//! Helpers the stub tests share: a stub per test on its own loopback address, and the hosts that point at it.

#![allow(dead_code, reason = "each test binary uses a different part")]

use gt_docs::testkit;
use gt_net::stub::{Reply, Seen, Stub};
use gt_svc::hosts::Hosts;

/// A stub answering through `handler`, the hosts that point at it, and the Jina stub (a failed direct fetch falls back to it).
pub async fn setup(handler: impl Fn(&Seen) -> Reply + Send + Sync + 'static) -> (Stub, Hosts) {
    testkit::jina().await;
    let stub = testkit::stub(handler).await;
    let hosts = Hosts::at(&format!("http://{}", stub.addr), testkit::hosts(&stub));
    (stub, hosts)
}

/// A JSON reply.
pub fn json(body: &serde_json::Value) -> Reply {
    Reply::ok(&body.to_string()).header("Content-Type", "application/json")
}

/// How many requests the stub saw whose path starts with `prefix`.
pub fn count(stub: &Stub, prefix: &str) -> usize {
    stub.seen().iter().filter(|s| s.path.starts_with(prefix)).count()
}

/// A query no other test uses, so the in-memory answer caches never answer for another test.
pub fn unique(tag: &str) -> String {
    format!("{tag} {}", std::process::id() ^ 0x5eed)
}
