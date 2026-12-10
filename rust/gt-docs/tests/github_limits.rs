//! `src/services/github.ts` against a local stub: the rate-limit pause and the negative cache of the API.

use gt_docs::github::GitHubApi;
use gt_docs::testkit::{hosts, stub};
use gt_net::stub::Reply;

#[tokio::test]
async fn a_spent_rate_limit_pauses_every_api_call_of_that_instance() {
    let s = stub(|_| Reply::status(403).header("x-ratelimit-remaining", "0")).await;
    let h = hosts(&s);
    let api = GitHubApi::new(&h);
    assert_eq!(
        api.api_get(&format!("{}/repos/o/r8/readme", h.github_api), &[])
            .await
            .expect("answer"),
        None
    );
    assert_eq!(s.seen().len(), 1);
    assert_eq!(
        api.api_get(&format!("{}/repos/o/r8/other", h.github_api), &[])
            .await
            .expect("answer"),
        None
    );
    assert_eq!(
        s.seen().len(),
        1,
        "the pause kept the second call off the wire"
    );
    let fresh = GitHubApi::new(&h);
    fresh
        .api_get(&format!("{}/repos/o/r8/third", h.github_api), &[])
        .await
        .expect("answer");
    assert_eq!(s.seen().len(), 2, "another instance has its own pause");
}

#[tokio::test]
async fn a_403_without_a_rate_limit_hint_does_not_pause() {
    let s = stub(|_| Reply::status(403)).await;
    let h = hosts(&s);
    let api = GitHubApi::new(&h);
    api.api_get(&format!("{}/repos/o/r9/a", h.github_api), &[])
        .await
        .expect("answer");
    api.api_get(&format!("{}/repos/o/r9/b", h.github_api), &[])
        .await
        .expect("answer");
    assert_eq!(s.seen().len(), 2);
}

#[tokio::test]
async fn a_404_is_remembered_and_the_second_call_stays_off_the_wire() {
    let s = stub(|_| Reply::status(404)).await;
    let h = hosts(&s);
    let url = format!("{}/repos/o/r10/readme", h.github_api);
    let api = GitHubApi::new(&h);
    assert_eq!(api.api_get(&url, &[]).await.expect("answer"), None);
    assert_eq!(api.api_get(&url, &[]).await.expect("answer"), None);
    assert_eq!(s.seen().len(), 1);
}

#[tokio::test]
async fn a_retry_after_header_pauses_a_429() {
    let s = stub(|_| Reply::status(429).header("retry-after", "30")).await;
    let h = hosts(&s);
    let api = GitHubApi::new(&h);
    api.api_get(&format!("{}/repos/o/r11/a", h.github_api), &[])
        .await
        .expect("answer");
    api.api_get(&format!("{}/repos/o/r11/b", h.github_api), &[])
        .await
        .expect("answer");
    assert_eq!(s.seen().len(), 1);
}
