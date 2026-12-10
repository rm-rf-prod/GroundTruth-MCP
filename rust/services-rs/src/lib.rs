//! JS bindings for `src/services/`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

use napi_derive::napi;

pub mod js;
pub mod port;
pub mod wire;

#[allow(unused_imports)]
use serde_json::Value;
pub mod utf16;

fn panic_message(payload: &(dyn std::any::Any + Send)) -> String {
    payload
        .downcast_ref::<&str>()
        .map(|s| (*s).to_string())
        .or_else(|| payload.downcast_ref::<String>().cloned())
        .unwrap_or_else(|| "unknown panic".into())
}

#[allow(dead_code)]
fn run<T>(f: impl FnOnce() -> Result<T, String>) -> napi::Result<T> {
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
        Ok(result) => result.map_err(napi::Error::from_reason),
        Err(payload) => Err(napi::Error::from_reason(format!(
            "Rust panic: {}",
            panic_message(&*payload)
        ))),
    }
}

/// `extractDomain`.
#[napi(js_name = "extractDomain")]
pub fn extract_domain(url: String) -> napi::Result<String> {
    run(move || {
        let out = port::extract_domain(url)?;
        Ok(out)
    })
}

/// `isHtmlBlob`.
#[napi(js_name = "isHtmlBlob")]
pub fn is_html_blob(content: String) -> napi::Result<bool> {
    run(move || {
        let out = port::is_html_blob(content)?;
        Ok(out)
    })
}

/// `isErrorPage`.
#[napi(js_name = "isErrorPage")]
pub fn is_error_page(content: String) -> napi::Result<bool> {
    run(move || {
        let out = port::is_error_page(content)?;
        Ok(out)
    })
}

/// `isLoginWall`.
#[napi(js_name = "isLoginWall")]
pub fn is_login_wall(content: String) -> napi::Result<bool> {
    run(move || {
        let out = port::is_login_wall(content)?;
        Ok(out)
    })
}

/// `isCloudflareChallenge`.
#[napi(js_name = "isCloudflareChallenge")]
pub fn is_cloudflare_challenge(content: String) -> napi::Result<bool> {
    run(move || {
        let out = port::is_cloudflare_challenge(content)?;
        Ok(out)
    })
}

/// `isRateLimitPage`.
#[napi(js_name = "isRateLimitPage")]
pub fn is_rate_limit_page(content: String) -> napi::Result<bool> {
    run(move || {
        let out = port::is_rate_limit_page(content)?;
        Ok(out)
    })
}

/// `isMarketingPage`.
#[napi(js_name = "isMarketingPage")]
pub fn is_marketing_page(content: String) -> napi::Result<bool> {
    run(move || {
        let out = port::is_marketing_page(content)?;
        Ok(out)
    })
}

/// `isEmptySPAShell`.
#[napi(js_name = "isEmptySPAShell")]
pub fn is_empty_spa_shell(content: String) -> napi::Result<bool> {
    run(move || {
        let out = port::is_empty_spa_shell(content)?;
        Ok(out)
    })
}

/// `isGarbageContent`.
#[napi(js_name = "isGarbageContent")]
pub fn is_garbage_content(content: String) -> napi::Result<String> {
    run(move || {
        let out = port::is_garbage_content(content)?;
        crate::js::to_json(&out)
    })
}

/// `assemblePages`.
#[napi(js_name = "assemblePages")]
pub fn assemble_pages(pages: String) -> napi::Result<String> {
    run(move || {
        let pages = crate::js::from_json(&pages)?;
        let out = port::assemble_pages(pages)?;
        Ok(out)
    })
}

/// `splitTopics`.
#[napi(js_name = "splitTopics")]
pub fn split_topics(topic: String) -> napi::Result<Vec<String>> {
    run(move || {
        let out = port::split_topics(topic)?;
        Ok(out)
    })
}

/// `isGitHubHost`.
#[napi(js_name = "isGitHubHost")]
pub fn is_git_hub_host(url: String) -> napi::Result<bool> {
    run(move || {
        let out = port::is_git_hub_host(url)?;
        Ok(out)
    })
}

/// `hasDotSegment`.
#[napi(js_name = "hasDotSegment")]
pub fn has_dot_segment(path: String) -> napi::Result<bool> {
    run(move || {
        let out = port::has_dot_segment(path)?;
        Ok(out)
    })
}

/// `gitHubDocFile`.
#[napi(js_name = "gitHubDocFile")]
pub fn git_hub_doc_file(url: String) -> napi::Result<String> {
    run(move || {
        let out = port::git_hub_doc_file(url)?;
        crate::js::to_json(&out)
    })
}

/// `scoreTopicRelevance`.
#[napi(js_name = "scoreTopicRelevance")]
pub fn score_topic_relevance(content: String, topic: String) -> napi::Result<f64> {
    run(move || {
        let out = port::score_topic_relevance(content, topic)?;
        Ok(out)
    })
}

/// `hasTopicIdentifiers`.
#[napi(js_name = "hasTopicIdentifiers")]
pub fn has_topic_identifiers(content: String, topic: String) -> napi::Result<bool> {
    run(move || {
        let out = port::has_topic_identifiers(content, topic)?;
        Ok(out)
    })
}

/// `extractInternalLinks`.
#[napi(js_name = "extractInternalLinks")]
pub fn extract_internal_links(content: String, base_url: String) -> napi::Result<String> {
    run(move || {
        let out = port::extract_internal_links(content, base_url)?;
        crate::js::to_json(&out)
    })
}

/// `rankLinksForTopic`.
#[napi(js_name = "rankLinksForTopic")]
pub fn rank_links_for_topic(links: String, topic: String) -> napi::Result<String> {
    run(move || {
        let links = crate::js::from_json(&links)?;
        let out = port::rank_links_for_topic(links, topic)?;
        crate::js::to_json(&out)
    })
}

/// `buildTopicUrls`.
#[napi(js_name = "buildTopicUrls")]
pub fn build_topic_urls(
    docs_url: String,
    topic: String,
    url_patterns: String,
) -> napi::Result<Vec<String>> {
    run(move || {
        let url_patterns = crate::js::from_json(&url_patterns)?;
        let out = port::build_topic_urls(docs_url, topic, url_patterns)?;
        Ok(out)
    })
}

/// `isIndexContent`.
#[napi(js_name = "isIndexContent")]
pub fn is_index_content(content: String) -> napi::Result<bool> {
    run(move || {
        let out = port::is_index_content(content)?;
        Ok(out)
    })
}

/// `rankIndexLinks`.
#[napi(js_name = "rankIndexLinks")]
pub fn rank_index_links(
    content: String,
    topic: String,
    base_url: Option<String>,
    docs_url: Option<String>,
) -> napi::Result<Vec<String>> {
    run(move || {
        let out = port::rank_index_links(content, topic, base_url, docs_url)?;
        Ok(out)
    })
}

/// `formatBaseline`.
#[napi(js_name = "formatBaseline")]
pub fn format_baseline(baseline: String) -> napi::Result<String> {
    run(move || {
        let baseline = crate::js::from_json(&baseline)?;
        let out = port::format_baseline(baseline)?;
        Ok(out)
    })
}

/// `detectIntent`.
#[napi(js_name = "detectIntent")]
pub fn detect_intent(arg0: String) -> napi::Result<String> {
    run(move || {
        let arg0 = crate::js::from_json(&arg0)?;
        let out = port::detect_intent(arg0)?;
        crate::js::to_json(&out)
    })
}

// ---- the binary wire ------------------------------------------------------------------------

type WireBuffers = (
    napi::bindgen_prelude::Uint8Array,
    napi::bindgen_prelude::Uint8Array,
    napi::bindgen_prelude::Uint32Array,
);

thread_local! {
    static WIRE: std::cell::RefCell<Option<WireBuffers>> = const { std::cell::RefCell::new(None) };
    static PENDING: std::cell::RefCell<Vec<u8>> = const { std::cell::RefCell::new(Vec::new()) };
    static SCRATCH: std::cell::RefCell<Vec<u8>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// Registers the argument, result and argument-length buffers `index.cjs` uses.
#[napi(js_name = "rustAnythingWireInit")]
pub fn rust_anything_wire_init(
    input: napi::bindgen_prelude::Uint8Array,
    output: napi::bindgen_prelude::Uint8Array,
    mut len: napi::bindgen_prelude::Uint32Array,
) {
    WIRE.with(|w| {
        let mut w = w.borrow_mut();
        if let Some((_, _, old)) = w.as_mut() {
            // SAFETY: the call is synchronous; JS does not touch `wLen` until it returns.
            let old = unsafe { old.as_mut() };
            if let Some(owner) = old.get_mut(1) {
                *owner = 0;
            }
        }
        // SAFETY: the call is synchronous; JS does not touch `wLen` until it returns.
        if let Some(owner) = unsafe { len.as_mut() }.get_mut(1) {
            *owner = 1;
        }
        *w = Some((input, output, len));
    });
}

/// Copies a result that did not fit into the (now larger) result buffer.
#[napi(js_name = "rustAnythingWireFlush")]
pub fn rust_anything_wire_flush() -> f64 {
    let bytes = PENDING.with(|p| std::mem::take(&mut *p.borrow_mut()));
    WIRE.with(|w| {
        let mut w = w.borrow_mut();
        let Some((_, output, _)) = w.as_mut() else {
            return -1.0;
        };
        // SAFETY: the call is synchronous; JS does not touch `output` until it returns.
        let out = unsafe { output.as_mut() };
        let n = bytes.len().min(out.len());
        out[..n].copy_from_slice(&bytes[..n]);
        n as f64
    })
}

/// Reads the argument bytes (`wLen[0]` of them), runs `f`, and writes its result; a negative
/// return is the size of a result that did not fit, kept for `rustAnythingWireFlush`.
fn wire_io(
    f: impl FnOnce(&mut wire::Reader, &mut wire::Writer) -> Result<(), String>,
) -> napi::Result<f64> {
    WIRE.with(|cell| {
        let mut guard = cell.borrow_mut();
        let Some((input, output, len)) = guard.as_mut() else {
            return Err(napi::Error::from_reason(
                "rust-anything: the wire buffers are not registered",
            ));
        };
        let len = (len.first().copied().unwrap_or(0) as usize).min(input.len());
        let mut w = wire::Writer(SCRATCH.with(|s| std::mem::take(&mut *s.borrow_mut())));
        w.0.clear();
        let result = run(|| f(&mut wire::Reader::new(&input[..len]), &mut w));
        let keep = |w: wire::Writer| SCRATCH.with(|s| *s.borrow_mut() = w.0);
        match result {
            // A result of another shape than the TS type: JS runs the call through JSON.
            Err(e) if e.reason.starts_with(wire::MISMATCH) => {
                keep(w);
                return Ok(f64::NAN);
            }
            Err(e) => {
                keep(w);
                let mut m = wire::Writer::default();
                m.string16(&e.reason);
                // SAFETY: the call is synchronous; JS does not touch `output` until it returns.
                let out = unsafe { output.as_mut() };
                if m.0.len() > out.len() {
                    return Err(e);
                }
                out[..m.0.len()].copy_from_slice(&m.0);
                return Ok(f64::INFINITY);
            }
            Ok(()) => {}
        }
        // SAFETY: the call is synchronous; JS does not touch `output` until it returns.
        let out = unsafe { output.as_mut() };
        let n = w.0.len();
        if n > out.len() {
            PENDING.with(|p| *p.borrow_mut() = w.0);
            return Ok(-(n as f64));
        }
        out[..n].copy_from_slice(&w.0);
        keep(w);
        Ok(n as f64)
    })
}

/// `extractDomain` over the binary wire.
#[napi(js_name = "extractDomainWire")]
pub fn extract_domain_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let url: String = r.string16()?;
        let out = &port::extract_domain(url)?;
        w.string16(out);
        Ok(())
    })
}

/// `isHtmlBlob` over the binary wire.
#[napi(js_name = "isHtmlBlobWire")]
pub fn is_html_blob_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let content: String = r.string16()?;
        let out = &port::is_html_blob(content)?;
        w.bool(*out);
        Ok(())
    })
}

/// `isErrorPage` over the binary wire.
#[napi(js_name = "isErrorPageWire")]
pub fn is_error_page_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let content: String = r.string16()?;
        let out = &port::is_error_page(content)?;
        w.bool(*out);
        Ok(())
    })
}

/// `isLoginWall` over the binary wire.
#[napi(js_name = "isLoginWallWire")]
pub fn is_login_wall_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let content: String = r.string16()?;
        let out = &port::is_login_wall(content)?;
        w.bool(*out);
        Ok(())
    })
}

/// `isCloudflareChallenge` over the binary wire.
#[napi(js_name = "isCloudflareChallengeWire")]
pub fn is_cloudflare_challenge_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let content: String = r.string16()?;
        let out = &port::is_cloudflare_challenge(content)?;
        w.bool(*out);
        Ok(())
    })
}

/// `isRateLimitPage` over the binary wire.
#[napi(js_name = "isRateLimitPageWire")]
pub fn is_rate_limit_page_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let content: String = r.string16()?;
        let out = &port::is_rate_limit_page(content)?;
        w.bool(*out);
        Ok(())
    })
}

/// `isMarketingPage` over the binary wire.
#[napi(js_name = "isMarketingPageWire")]
pub fn is_marketing_page_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let content: String = r.string16()?;
        let out = &port::is_marketing_page(content)?;
        w.bool(*out);
        Ok(())
    })
}

/// `isEmptySPAShell` over the binary wire.
#[napi(js_name = "isEmptySPAShellWire")]
pub fn is_empty_spa_shell_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let content: String = r.string16()?;
        let out = &port::is_empty_spa_shell(content)?;
        w.bool(*out);
        Ok(())
    })
}

static S_IS_GARBAGE_CONTENT_OUT: wire::Schema = wire::Schema::Obj(&[
    ("garbage", wire::Schema::Bool),
    ("reason", wire::Schema::Str16),
]);

/// `isGarbageContent` over the binary wire.
#[napi(js_name = "isGarbageContentWire")]
pub fn is_garbage_content_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let content: String = r.string16()?;
        let out = &port::is_garbage_content(content)?;
        wire::write_value(w, out, &S_IS_GARBAGE_CONTENT_OUT)?;
        Ok(())
    })
}

static S_ASSEMBLE_PAGES_0: wire::Schema = wire::Schema::Dyn;

/// `assemblePages` over the binary wire.
#[napi(js_name = "assemblePagesWire")]
pub fn assemble_pages_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let pages: serde_json::Value = wire::read_value(r, &S_ASSEMBLE_PAGES_0)?;
        let out = &port::assemble_pages(pages)?;
        w.string16(out);
        Ok(())
    })
}

/// `splitTopics` over the binary wire.
#[napi(js_name = "splitTopicsWire")]
pub fn split_topics_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let topic: String = r.string16()?;
        let out = &port::split_topics(topic)?;
        w.tag(1);
        w.count(out.len());
        for x0 in out.iter() {
            w.string16(x0);
        }
        Ok(())
    })
}

/// `isGitHubHost` over the binary wire.
#[napi(js_name = "isGitHubHostWire")]
pub fn is_git_hub_host_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let url: String = r.string16()?;
        let out = &port::is_git_hub_host(url)?;
        w.bool(*out);
        Ok(())
    })
}

/// `hasDotSegment` over the binary wire.
#[napi(js_name = "hasDotSegmentWire")]
pub fn has_dot_segment_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let path: String = r.string16()?;
        let out = &port::has_dot_segment(path)?;
        w.bool(*out);
        Ok(())
    })
}

static S_GIT_HUB_DOC_FILE_OUT: wire::Schema = wire::Schema::OptJs(&wire::Schema::Obj(&[
    ("repoUrl", wire::Schema::Str16),
    ("path", wire::Schema::Str16),
]));

/// `gitHubDocFile` over the binary wire.
#[napi(js_name = "gitHubDocFileWire")]
pub fn git_hub_doc_file_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let url: String = r.string16()?;
        let out = &port::git_hub_doc_file(url)?;
        match out {
            Some(x0) => {
                w.tag(1);
                wire::write_value(w, x0, S_GIT_HUB_DOC_FILE_OUT.inner())?;
            }
            None => w.tag(2),
        }
        Ok(())
    })
}

/// `scoreTopicRelevance` over the binary wire.
#[napi(js_name = "scoreTopicRelevanceWire")]
pub fn score_topic_relevance_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let content: String = r.string16()?;
        let topic: String = r.string16()?;
        let out = &port::score_topic_relevance(content, topic)?;
        w.f64(*out);
        Ok(())
    })
}

/// `hasTopicIdentifiers` over the binary wire.
#[napi(js_name = "hasTopicIdentifiersWire")]
pub fn has_topic_identifiers_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let content: String = r.string16()?;
        let topic: String = r.string16()?;
        let out = &port::has_topic_identifiers(content, topic)?;
        w.bool(*out);
        Ok(())
    })
}

static S_EXTRACT_INTERNAL_LINKS_OUT: wire::Schema = wire::Schema::List(&wire::Schema::Obj(&[
    ("url", wire::Schema::Str16),
    ("text", wire::Schema::Str16),
]));

/// `extractInternalLinks` over the binary wire.
#[napi(js_name = "extractInternalLinksWire")]
pub fn extract_internal_links_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let content: String = r.string16()?;
        let base_url: String = r.string16()?;
        let out = &port::extract_internal_links(content, base_url)?;
        w.tag(1);
        w.count(out.len());
        for x0 in out.iter() {
            wire::write_value(w, x0, S_EXTRACT_INTERNAL_LINKS_OUT.inner())?;
        }
        Ok(())
    })
}

static S_RANK_LINKS_FOR_TOPIC_0: wire::Schema = wire::Schema::Dyn;
static S_RANK_LINKS_FOR_TOPIC_OUT: wire::Schema = wire::Schema::List(&wire::Schema::Obj(&[
    ("url", wire::Schema::Str16),
    ("text", wire::Schema::Str16),
    ("score", wire::Schema::Num),
]));

/// `rankLinksForTopic` over the binary wire.
#[napi(js_name = "rankLinksForTopicWire")]
pub fn rank_links_for_topic_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let links: serde_json::Value = wire::read_value(r, &S_RANK_LINKS_FOR_TOPIC_0)?;
        let topic: String = r.string16()?;
        let out = &port::rank_links_for_topic(links, topic)?;
        w.tag(1);
        w.count(out.len());
        for x0 in out.iter() {
            wire::write_value(w, x0, S_RANK_LINKS_FOR_TOPIC_OUT.inner())?;
        }
        Ok(())
    })
}

/// `buildTopicUrls` over the binary wire.
#[napi(js_name = "buildTopicUrlsWire")]
pub fn build_topic_urls_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let docs_url: String = r.string16()?;
        let topic: String = r.string16()?;
        let url_patterns: Option<Vec<String>> = r.opt_js(|r| r.list(|r| r.string16()))?;
        let out = &port::build_topic_urls(docs_url, topic, url_patterns)?;
        w.tag(1);
        w.count(out.len());
        for x0 in out.iter() {
            w.string16(x0);
        }
        Ok(())
    })
}

/// `isIndexContent` over the binary wire.
#[napi(js_name = "isIndexContentWire")]
pub fn is_index_content_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let content: String = r.string16()?;
        let out = &port::is_index_content(content)?;
        w.bool(*out);
        Ok(())
    })
}

/// `rankIndexLinks` over the binary wire.
#[napi(js_name = "rankIndexLinksWire")]
pub fn rank_index_links_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let content: String = r.string16()?;
        let topic: String = r.string16()?;
        let base_url: Option<String> = r.opt_js(|r| r.string16())?;
        let docs_url: Option<String> = r.opt_js(|r| r.string16())?;
        let out = &port::rank_index_links(content, topic, base_url, docs_url)?;
        w.tag(1);
        w.count(out.len());
        for x0 in out.iter() {
            w.string16(x0);
        }
        Ok(())
    })
}

static S_FORMAT_BASELINE_0: wire::Schema = wire::Schema::Dyn;

/// `formatBaseline` over the binary wire.
#[napi(js_name = "formatBaselineWire")]
pub fn format_baseline_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let baseline: serde_json::Value = wire::read_value(r, &S_FORMAT_BASELINE_0)?;
        let out = &port::format_baseline(baseline)?;
        w.string16(out);
        Ok(())
    })
}

static S_DETECT_INTENT_0: wire::Schema = wire::Schema::Dyn;
static S_DETECT_INTENT_OUT: wire::Schema = wire::Schema::Obj(&[
    ("tool", wire::Schema::Str16),
    ("args", wire::Schema::Map16(&wire::Schema::Dyn)),
    ("reason", wire::Schema::Str16),
    ("confidence", wire::Schema::Num),
]);

/// `detectIntent` over the binary wire.
#[napi(js_name = "detectIntentWire")]
pub fn detect_intent_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let arg0: serde_json::Value = wire::read_value(r, &S_DETECT_INTENT_0)?;
        let out = &port::detect_intent(arg0)?;
        wire::write_value(w, out, &S_DETECT_INTENT_OUT)?;
        Ok(())
    })
}
