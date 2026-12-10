//! `fetch_with_timeout` redirects, taken by hand: the hop limit, credentials, cookies and blocked targets.

use gt_net::http::request::fetch_with_timeout;
use gt_net::logger_capture::captured_lines;
use gt_net::stub::{Reply, Stub};

const TEXT: &str = "The quick brown fox jumps over the lazy dog, twice over.";

#[tokio::test]
async fn follows_redirects_by_hand_and_stops_after_five() {
    let stub = Stub::start(|seen| match seen.path.as_str() {
        "/end" => Reply::ok(TEXT),
        "/loop" => Reply::status(302).header("Location", "/loop"),
        path => {
            let hop: u32 = path.trim_start_matches("/r").parse().unwrap_or(0);
            let next = if hop >= 5 {
                "/end".to_string()
            } else {
                format!("/r{}", hop + 1)
            };
            Reply::status(302).header("Location", &next)
        }
    })
    .await;
    let mut ok = fetch_with_timeout(&stub.url("/r1"), 5000.0, &[])
        .await
        .expect("five hops");
    assert_eq!(ok.text().await.expect("text"), TEXT);
    let err = fetch_with_timeout(&stub.url("/loop"), 5000.0, &[])
        .await
        .err()
        .expect("loop");
    assert_eq!(
        err.message(),
        format!("Too many redirects for {}", stub.url("/loop"))
    );
}

#[tokio::test]
async fn credentials_never_follow_a_redirect_to_another_origin() {
    let other = Stub::start_on("127.0.0.2", |_| Reply::ok(TEXT)).await;
    let target = other.url("/x");
    let first = Stub::start(move |seen| match seen.path.as_str() {
        "/away" => Reply::status(302).header("Location", &target),
        "/same" => Reply::status(302).header("Location", "/there"),
        _ => Reply::ok(TEXT),
    })
    .await;
    let auth = [("Authorization", "Bearer secret")];
    fetch_with_timeout(&first.url("/away"), 5000.0, &auth)
        .await
        .expect("away")
        .discard();
    fetch_with_timeout(&first.url("/same"), 5000.0, &auth)
        .await
        .expect("same")
        .discard();
    assert_eq!(
        first.seen()[0].header("authorization"),
        Some("Bearer secret")
    );
    assert_eq!(other.seen()[0].header("authorization"), None);
    assert_eq!(
        first.seen()[2].header("authorization"),
        Some("Bearer secret")
    );
}

#[tokio::test]
async fn a_same_url_redirect_echoes_its_challenge_cookie_once() {
    let stub = Stub::start(|seen| match seen.header("cookie") {
        Some("milvus_challenge=abc") => Reply::ok(TEXT),
        _ => Reply::status(302)
            .header(
                "Location",
                &format!("http://{}/c", seen.header("host").unwrap_or("")),
            )
            .header("Set-Cookie", "milvus_challenge=abc; Path=/; HttpOnly"),
    })
    .await;
    let mut res = fetch_with_timeout(&stub.url("/c"), 5000.0, &[])
        .await
        .expect("fetch");
    assert_eq!(res.text().await.expect("text"), TEXT);
    assert_eq!(
        stub.seen()[1].header("cookie"),
        Some("milvus_challenge=abc")
    );
}

#[tokio::test]
async fn a_redirect_without_a_location_comes_back_as_it_is() {
    let stub = Stub::start(|_| Reply {
        status: 302,
        body: b"moved".to_vec(),
        ..Reply::default()
    })
    .await;
    let mut res = fetch_with_timeout(&stub.url("/m"), 5000.0, &[])
        .await
        .expect("fetch");
    assert_eq!(res.status, 302);
    assert_eq!(res.text().await.expect("body"), "moved");
}

#[tokio::test]
async fn a_blocked_redirect_target_returns_the_redirect_and_is_logged() {
    let stub = Stub::start(|_| {
        Reply::status(302).header("Location", "http://169.254.169.254/latest/meta-data/")
    })
    .await;
    let url = stub.url("/to-metadata");
    let res = fetch_with_timeout(&url, 5000.0, &[]).await.expect("fetch");
    assert_eq!(res.status, 302);
    let lines = captured_lines("169.254.169.254/latest/meta-data/");
    assert_eq!(
        lines,
        [
            "[warn] fetchWithTimeout.ssrf_redirect_blocked url=http://169.254.169.254/latest/meta-data/ error=Private/internal URL not allowed: 169.254.169.254"
        ]
    );
}

#[tokio::test]
async fn urls_with_credentials_and_literal_private_hosts_never_connect() {
    let err = fetch_with_timeout("http://user:pw@127.0.0.1:9/", 5000.0, &[])
        .await
        .err()
        .expect("credentials");
    assert_eq!(
        (err.name(), err.message()),
        (
            "TypeError",
            "Request cannot be constructed from a URL that includes credentials: http://user:pw@127.0.0.1:9/"
        )
    );
    let err = fetch_with_timeout("http://169.254.169.254/", 5000.0, &[])
        .await
        .err()
        .expect("metadata");
    assert_eq!((err.name(), err.message()), ("TypeError", "fetch failed"));
    assert_eq!(
        err.cause(),
        Some("SSRF blocked: 169.254.169.254 resolves to private/blocked IP")
    );
    let err = fetch_with_timeout("http://[fd00::1]/", 5000.0, &[])
        .await
        .err()
        .expect("ula");
    assert_eq!(err.message(), "fetch failed");
    let err = fetch_with_timeout("not a url", 5000.0, &[])
        .await
        .err()
        .expect("invalid");
    assert_eq!((err.name(), err.message()), ("TypeError", "Invalid URL"));
}
