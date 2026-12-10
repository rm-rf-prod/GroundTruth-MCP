//! JS bindings for `src/utils/`: generated from the signatures in `port.rs` by rust-anything.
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

#[allow(dead_code)]
async fn run_async<T>(f: impl std::future::Future<Output = Result<T, String>>) -> napi::Result<T> {
    use futures::FutureExt as _;
    match std::panic::AssertUnwindSafe(f).catch_unwind().await {
        Ok(result) => result.map_err(napi::Error::from_reason),
        Err(payload) => Err(napi::Error::from_reason(format!(
            "Rust panic: {}",
            panic_message(&*payload)
        ))),
    }
}

/// `decodeHtmlEntities`.
#[napi(js_name = "decodeHtmlEntities")]
pub fn decode_html_entities(text: String) -> napi::Result<String> {
    run(move || {
        let out = port::decode_html_entities(text)?;
        crate::js::to_json(&out)
    })
}

/// `decodeCfEmail`.
#[napi(js_name = "decodeCfEmail")]
pub fn decode_cf_email(hex: String) -> napi::Result<String> {
    run(move || {
        let out = port::decode_cf_email(hex)?;
        Ok(out)
    })
}

/// `decodeCloudflareEmails`.
#[napi(js_name = "decodeCloudflareEmails")]
pub fn decode_cloudflare_emails(html: String) -> napi::Result<String> {
    run(move || {
        let out = port::decode_cloudflare_emails(html)?;
        Ok(out)
    })
}

/// `stripCloudflareEmailMarkdown`.
#[napi(js_name = "stripCloudflareEmailMarkdown")]
pub fn strip_cloudflare_email_markdown(md: String) -> napi::Result<String> {
    run(move || {
        let out = port::strip_cloudflare_email_markdown(md)?;
        Ok(out)
    })
}

/// `extractRelevantContent`.
#[napi(js_name = "extractRelevantContent")]
pub fn extract_relevant_content(
    content: String,
    topic: String,
    token_limit: String,
) -> napi::Result<String> {
    run(move || {
        let token_limit = crate::js::from_json(&token_limit)?;
        let out = port::extract_relevant_content(content, topic, token_limit)?;
        crate::js::to_json(&out)
    })
}

/// `normalizeQueryYear`.
#[napi(js_name = "normalizeQueryYear")]
pub fn normalize_query_year(query: String) -> napi::Result<String> {
    run(move || {
        let out = port::normalize_query_year(query)?;
        crate::js::to_json(&out)
    })
}

/// `isExtractionAttempt`.
#[napi(js_name = "isExtractionAttempt")]
pub fn is_extraction_attempt(query: String) -> napi::Result<bool> {
    run(move || {
        let out = port::is_extraction_attempt(query)?;
        Ok(out)
    })
}

/// `withNotice`.
#[napi(js_name = "withNotice")]
pub fn with_notice(text: String) -> napi::Result<String> {
    run(move || {
        let out = port::with_notice(text)?;
        crate::js::to_json(&out)
    })
}

/// `markupDensity`.
#[napi(js_name = "markupDensity")]
pub fn markup_density(text: String) -> napi::Result<f64> {
    run(move || {
        let out = port::markup_density(text)?;
        Ok(out)
    })
}

/// `visibleTextLength`.
#[napi(js_name = "visibleTextLength")]
pub fn visible_text_length(html: String) -> napi::Result<f64> {
    run(move || {
        let out = port::visible_text_length(html)?;
        Ok(out)
    })
}

/// `looksLikeHtml`.
#[napi(js_name = "looksLikeHtml")]
pub fn looks_like_html(text: String, content_type: Option<String>) -> napi::Result<bool> {
    run(move || {
        let out = port::looks_like_html(text, content_type)?;
        Ok(out)
    })
}

/// `convertHtmlToMarkdown`.
#[napi(js_name = "convertHtmlToMarkdown")]
pub fn convert_html_to_markdown(html: String) -> napi::Result<String> {
    run(move || {
        let out = port::convert_html_to_markdown(html)?;
        crate::js::to_json(&out)
    })
}

/// `redactInjections`.
#[napi(js_name = "redactInjections")]
pub fn redact_injections(text: String) -> napi::Result<String> {
    run(move || {
        let out = port::redact_injections(text)?;
        Ok(out)
    })
}

/// `detectVersionFromLockfile`.
#[napi(js_name = "detectVersionFromLockfile")]
pub async fn detect_version_from_lockfile(
    project_path: String,
    package_name: String,
) -> napi::Result<String> {
    run_async(async move {
        let out = port::detect_version_from_lockfile(project_path, package_name).await?;
        crate::js::to_json(&out)
    })
    .await
}

/// `detectAllVersions`.
#[napi(js_name = "detectAllVersions")]
pub async fn detect_all_versions(
    project_path: String,
    package_names: Vec<String>,
) -> napi::Result<String> {
    run_async(async move {
        let out = port::detect_all_versions(project_path, package_names).await?;
        crate::js::to_json(&out)
    })
    .await
}

/// `parseNotebook`.
#[napi(js_name = "parseNotebook")]
pub fn parse_notebook(raw: String) -> napi::Result<String> {
    run(move || {
        let out = port::parse_notebook(raw)?;
        crate::js::to_json(&out)
    })
}

/// `computeQualityScore`.
#[napi(js_name = "computeQualityScore")]
pub fn compute_quality_score(
    content: String,
    topic: String,
    source_type: String,
    target_versions: String,
) -> napi::Result<String> {
    run(move || {
        let target_versions = crate::js::from_json(&target_versions)?;
        let out = port::compute_quality_score(content, topic, source_type, target_versions)?;
        crate::js::to_json(&out)
    })
}

/// `filterReleasesByVersion`.
#[napi(js_name = "filterReleasesByVersion")]
pub fn filter_releases_by_version(
    raw: String,
    from_version: Option<String>,
    to_version: Option<String>,
) -> napi::Result<String> {
    run(move || {
        let out = port::filter_releases_by_version(raw, from_version, to_version)?;
        Ok(out)
    })
}

/// `buildFallbackResponse`.
#[napi(js_name = "buildFallbackResponse")]
pub fn build_fallback_response(ctx: String) -> napi::Result<String> {
    run(move || {
        let ctx = crate::js::from_json(&ctx)?;
        let out = port::build_fallback_response(ctx)?;
        crate::js::to_json(&out)
    })
}

/// `guaranteeText`.
#[napi(js_name = "guaranteeText")]
pub fn guarantee_text(
    candidate: String,
    fallback: String,
    min_length: String,
) -> napi::Result<String> {
    run(move || {
        let candidate = crate::js::from_json(&candidate)?;
        let fallback = crate::js::from_json(&fallback)?;
        let min_length = crate::js::from_json(&min_length)?;
        let out = port::guarantee_text(candidate, fallback, min_length)?;
        crate::js::to_json(&out)
    })
}

/// `stripMdxResidue`.
#[napi(js_name = "stripMdxResidue")]
pub fn strip_mdx_residue(text: String) -> napi::Result<String> {
    run(move || {
        let out = port::strip_mdx_residue(text)?;
        Ok(out)
    })
}

/// `sanitizeContent`.
#[napi(js_name = "sanitizeContent")]
pub fn sanitize_content(content: String) -> napi::Result<String> {
    run(move || {
        let out = port::sanitize_content(content)?;
        crate::js::to_json(&out)
    })
}

/// `sanitizeInline`.
#[napi(js_name = "sanitizeInline")]
pub fn sanitize_inline(text: String, max: Option<f64>) -> napi::Result<String> {
    run(move || {
        let out = port::sanitize_inline(text, max)?;
        crate::js::to_json(&out)
    })
}

/// `parseSections`.
#[napi(js_name = "parseSections")]
pub fn parse_sections(content: String) -> napi::Result<String> {
    run(move || {
        let out = port::parse_sections(content)?;
        crate::js::to_json(&out)
    })
}

/// `tokenize`.
#[napi(js_name = "tokenize")]
pub fn tokenize(text: String) -> napi::Result<Vec<String>> {
    run(move || {
        let out = port::tokenize(text)?;
        Ok(out)
    })
}

/// `tokenVariants`.
#[napi(js_name = "tokenVariants")]
pub fn token_variants(token: String) -> napi::Result<Vec<String>> {
    run(move || {
        let out = port::token_variants(token)?;
        Ok(out)
    })
}

/// `expandTopicTokens`.
#[napi(js_name = "expandTopicTokens")]
pub fn expand_topic_tokens(tokens: Vec<String>) -> napi::Result<Vec<String>> {
    run(move || {
        let out = port::expand_topic_tokens(tokens)?;
        Ok(out)
    })
}

/// `topicIdentifiers`.
#[napi(js_name = "topicIdentifiers")]
pub fn topic_identifiers(topic: String) -> napi::Result<Vec<String>> {
    run(move || {
        let out = port::topic_identifiers(topic)?;
        Ok(out)
    })
}

/// `identifierStems`.
#[napi(js_name = "identifierStems")]
pub fn identifier_stems(topic: String) -> napi::Result<Vec<String>> {
    run(move || {
        let out = port::identifier_stems(topic)?;
        Ok(out)
    })
}

/// `substantiveTokens`.
#[napi(js_name = "substantiveTokens")]
pub fn substantive_tokens(topic: String) -> napi::Result<Vec<String>> {
    run(move || {
        let out = port::substantive_tokens(topic)?;
        Ok(out)
    })
}

/// `isHostOrSubdomain`.
#[napi(js_name = "isHostOrSubdomain")]
pub fn is_host_or_subdomain(url: String, host: String) -> napi::Result<bool> {
    run(move || {
        let out = port::is_host_or_subdomain(url, host)?;
        Ok(out)
    })
}

/// `docsBaseSegment`.
#[napi(js_name = "docsBaseSegment")]
pub fn docs_base_segment(docs_url: String) -> napi::Result<String> {
    run(move || {
        let out = port::docs_base_segment(docs_url)?;
        Ok(out)
    })
}

/// `joinDocPath`.
#[napi(js_name = "joinDocPath")]
pub fn join_doc_path(docs_url: String, path: String) -> napi::Result<Vec<String>> {
    run(move || {
        let out = port::join_doc_path(docs_url, path)?;
        Ok(out)
    })
}

/// `joinDocPaths`.
#[napi(js_name = "joinDocPaths")]
pub fn join_doc_paths(docs_url: String, paths: Vec<String>) -> napi::Result<Vec<String>> {
    run(move || {
        let out = port::join_doc_paths(docs_url, paths)?;
        Ok(out)
    })
}

/// `parseMajor`.
#[napi(js_name = "parseMajor")]
pub fn parse_major(
    version: Option<String>,
) -> napi::Result<napi::bindgen_prelude::Either<f64, ()>> {
    run(move || {
        let out = port::parse_major(version)?;
        Ok(out.map_or(
            napi::bindgen_prelude::Either::B(()),
            napi::bindgen_prelude::Either::A,
        ))
    })
}

/// `sliceVersionBand`.
#[napi(js_name = "sliceVersionBand")]
pub fn slice_version_band(
    content: String,
    from_version: Option<String>,
    to_version: Option<String>,
) -> napi::Result<String> {
    run(move || {
        let out = port::slice_version_band(content, from_version, to_version)?;
        Ok(out)
    })
}

/// `isNewerVersion`.
#[napi(js_name = "isNewerVersion")]
pub fn is_newer_version(latest: String, current: String) -> napi::Result<bool> {
    run(move || {
        let out = port::is_newer_version(latest, current)?;
        Ok(out)
    })
}

/// `checkForUpdate`.
#[napi(js_name = "checkForUpdate")]
pub async fn check_for_update() -> napi::Result<Option<String>> {
    run_async(async move {
        let out = port::check_for_update().await?;
        Ok(out)
    })
    .await
}

/// `getUpdateNoticeForResponse`.
#[napi(js_name = "getUpdateNoticeForResponse")]
pub fn get_update_notice_for_response() -> napi::Result<String> {
    run(move || {
        let out = port::get_update_notice_for_response()?;
        Ok(out)
    })
}

/// `formatUpdateNotice`.
#[napi(js_name = "formatUpdateNotice")]
pub fn format_update_notice(latest_version: String) -> napi::Result<String> {
    run(move || {
        let out = port::format_update_notice(latest_version)?;
        Ok(out)
    })
}

/// `getInstallId`.
#[napi(js_name = "getInstallId")]
pub fn get_install_id() -> napi::Result<String> {
    run(move || {
        let out = port::get_install_id()?;
        Ok(out)
    })
}

/// `detectWatermark`.
#[napi(js_name = "detectWatermark")]
pub fn detect_watermark(text: String) -> napi::Result<String> {
    run(move || {
        let out = port::detect_watermark(text)?;
        crate::js::to_json(&out)
    })
}

/// `responseIntegrityToken`.
#[napi(js_name = "responseIntegrityToken")]
pub fn response_integrity_token(text: String) -> napi::Result<String> {
    run(move || {
        let out = port::response_integrity_token(text)?;
        Ok(out)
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

static S_DECODE_HTML_ENTITIES_OUT: wire::Schema = wire::Schema::Str16;

/// `decodeHtmlEntities` over the binary wire.
#[napi(js_name = "decodeHtmlEntitiesWire")]
pub fn decode_html_entities_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let text: String = r.string16()?;
        let out = &port::decode_html_entities(text)?;
        wire::write_value(w, out, &S_DECODE_HTML_ENTITIES_OUT)?;
        Ok(())
    })
}

/// `decodeCfEmail` over the binary wire.
#[napi(js_name = "decodeCfEmailWire")]
pub fn decode_cf_email_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let hex: String = r.string16()?;
        let out = &port::decode_cf_email(hex)?;
        w.string16(out);
        Ok(())
    })
}

/// `decodeCloudflareEmails` over the binary wire.
#[napi(js_name = "decodeCloudflareEmailsWire")]
pub fn decode_cloudflare_emails_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let html: String = r.string16()?;
        let out = &port::decode_cloudflare_emails(html)?;
        w.string16(out);
        Ok(())
    })
}

/// `stripCloudflareEmailMarkdown` over the binary wire.
#[napi(js_name = "stripCloudflareEmailMarkdownWire")]
pub fn strip_cloudflare_email_markdown_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let md: String = r.string16()?;
        let out = &port::strip_cloudflare_email_markdown(md)?;
        w.string16(out);
        Ok(())
    })
}

static S_EXTRACT_RELEVANT_CONTENT_2: wire::Schema = wire::Schema::Dyn;
static S_EXTRACT_RELEVANT_CONTENT_OUT: wire::Schema = wire::Schema::Obj(&[
    ("text", wire::Schema::Str16),
    ("truncated", wire::Schema::Bool),
]);

/// `extractRelevantContent` over the binary wire.
#[napi(js_name = "extractRelevantContentWire")]
pub fn extract_relevant_content_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let content: String = r.string16()?;
        let topic: String = r.string16()?;
        let token_limit: serde_json::Value = wire::read_value(r, &S_EXTRACT_RELEVANT_CONTENT_2)?;
        let out = &port::extract_relevant_content(content, topic, token_limit)?;
        wire::write_value(w, out, &S_EXTRACT_RELEVANT_CONTENT_OUT)?;
        Ok(())
    })
}

static S_NORMALIZE_QUERY_YEAR_OUT: wire::Schema = wire::Schema::Str16;

/// `normalizeQueryYear` over the binary wire.
#[napi(js_name = "normalizeQueryYearWire")]
pub fn normalize_query_year_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let query: String = r.string16()?;
        let out = &port::normalize_query_year(query)?;
        wire::write_value(w, out, &S_NORMALIZE_QUERY_YEAR_OUT)?;
        Ok(())
    })
}

/// `isExtractionAttempt` over the binary wire.
#[napi(js_name = "isExtractionAttemptWire")]
pub fn is_extraction_attempt_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let query: String = r.string16()?;
        let out = &port::is_extraction_attempt(query)?;
        w.bool(*out);
        Ok(())
    })
}

static S_WITH_NOTICE_OUT: wire::Schema = wire::Schema::Str16;

/// `withNotice` over the binary wire.
#[napi(js_name = "withNoticeWire")]
pub fn with_notice_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let text: String = r.string16()?;
        let out = &port::with_notice(text)?;
        wire::write_value(w, out, &S_WITH_NOTICE_OUT)?;
        Ok(())
    })
}

/// `markupDensity` over the binary wire.
#[napi(js_name = "markupDensityWire")]
pub fn markup_density_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let text: String = r.string16()?;
        let out = &port::markup_density(text)?;
        w.f64(*out);
        Ok(())
    })
}

/// `visibleTextLength` over the binary wire.
#[napi(js_name = "visibleTextLengthWire")]
pub fn visible_text_length_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let html: String = r.string16()?;
        let out = &port::visible_text_length(html)?;
        w.f64(*out);
        Ok(())
    })
}

/// `looksLikeHtml` over the binary wire.
#[napi(js_name = "looksLikeHtmlWire")]
pub fn looks_like_html_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let text: String = r.string16()?;
        let content_type: Option<String> = r.opt_js(|r| r.string16())?;
        let out = &port::looks_like_html(text, content_type)?;
        w.bool(*out);
        Ok(())
    })
}

static S_CONVERT_HTML_TO_MARKDOWN_OUT: wire::Schema = wire::Schema::Str16;

/// `convertHtmlToMarkdown` over the binary wire.
#[napi(js_name = "convertHtmlToMarkdownWire")]
pub fn convert_html_to_markdown_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let html: String = r.string16()?;
        let out = &port::convert_html_to_markdown(html)?;
        wire::write_value(w, out, &S_CONVERT_HTML_TO_MARKDOWN_OUT)?;
        Ok(())
    })
}

/// `redactInjections` over the binary wire.
#[napi(js_name = "redactInjectionsWire")]
pub fn redact_injections_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let text: String = r.string16()?;
        let out = &port::redact_injections(text)?;
        w.string16(out);
        Ok(())
    })
}

static S_PARSE_NOTEBOOK_OUT: wire::Schema =
    wire::Schema::OptJs(&wire::Schema::List(&wire::Schema::Str16));

/// `parseNotebook` over the binary wire.
#[napi(js_name = "parseNotebookWire")]
pub fn parse_notebook_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let raw: String = r.string16()?;
        let out = &port::parse_notebook(raw)?;
        wire::write_value(w, out, &S_PARSE_NOTEBOOK_OUT)?;
        Ok(())
    })
}

static S_COMPUTE_QUALITY_SCORE_OUT: wire::Schema = wire::Schema::Obj(&[
    ("score", wire::Schema::Num),
    ("hints", wire::Schema::List(&wire::Schema::Str16)),
]);

/// `computeQualityScore` over the binary wire.
#[napi(js_name = "computeQualityScoreWire")]
pub fn compute_quality_score_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let content: String = r.string16()?;
        let topic: String = r.string16()?;
        let source_type: String = r.string16()?;
        let target_versions: Option<Vec<String>> = r.opt_js(|r| r.list(|r| r.string16()))?;
        let out = &port::compute_quality_score(content, topic, source_type, target_versions)?;
        wire::write_value(w, out, &S_COMPUTE_QUALITY_SCORE_OUT)?;
        Ok(())
    })
}

/// `filterReleasesByVersion` over the binary wire.
#[napi(js_name = "filterReleasesByVersionWire")]
pub fn filter_releases_by_version_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let raw: String = r.string16()?;
        let from_version: Option<String> = r.opt_js(|r| r.string16())?;
        let to_version: Option<String> = r.opt_js(|r| r.string16())?;
        let out = &port::filter_releases_by_version(raw, from_version, to_version)?;
        w.string16(out);
        Ok(())
    })
}

static S_BUILD_FALLBACK_RESPONSE_0: wire::Schema = wire::Schema::Dyn;
static S_BUILD_FALLBACK_RESPONSE_OUT: wire::Schema = wire::Schema::Str16;

/// `buildFallbackResponse` over the binary wire.
#[napi(js_name = "buildFallbackResponseWire")]
pub fn build_fallback_response_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let ctx: serde_json::Value = wire::read_value(r, &S_BUILD_FALLBACK_RESPONSE_0)?;
        let out = &port::build_fallback_response(ctx)?;
        wire::write_value(w, out, &S_BUILD_FALLBACK_RESPONSE_OUT)?;
        Ok(())
    })
}

static S_GUARANTEE_TEXT_0: wire::Schema = wire::Schema::Dyn;
static S_GUARANTEE_TEXT_1: wire::Schema = wire::Schema::Dyn;
static S_GUARANTEE_TEXT_2: wire::Schema = wire::Schema::Dyn;
static S_GUARANTEE_TEXT_OUT: wire::Schema = wire::Schema::Str16;

/// `guaranteeText` over the binary wire.
#[napi(js_name = "guaranteeTextWire")]
pub fn guarantee_text_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let candidate: serde_json::Value = wire::read_value(r, &S_GUARANTEE_TEXT_0)?;
        let fallback: serde_json::Value = wire::read_value(r, &S_GUARANTEE_TEXT_1)?;
        let min_length: serde_json::Value = wire::read_value(r, &S_GUARANTEE_TEXT_2)?;
        let out = &port::guarantee_text(candidate, fallback, min_length)?;
        wire::write_value(w, out, &S_GUARANTEE_TEXT_OUT)?;
        Ok(())
    })
}

/// `stripMdxResidue` over the binary wire.
#[napi(js_name = "stripMdxResidueWire")]
pub fn strip_mdx_residue_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let text: String = r.string16()?;
        let out = &port::strip_mdx_residue(text)?;
        w.string16(out);
        Ok(())
    })
}

static S_SANITIZE_CONTENT_OUT: wire::Schema = wire::Schema::Str16;

/// `sanitizeContent` over the binary wire.
#[napi(js_name = "sanitizeContentWire")]
pub fn sanitize_content_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let content: String = r.string16()?;
        let out = &port::sanitize_content(content)?;
        wire::write_value(w, out, &S_SANITIZE_CONTENT_OUT)?;
        Ok(())
    })
}

static S_SANITIZE_INLINE_OUT: wire::Schema = wire::Schema::Str16;

/// `sanitizeInline` over the binary wire.
#[napi(js_name = "sanitizeInlineWire")]
pub fn sanitize_inline_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let text: String = r.string16()?;
        let max: Option<f64> = r.opt_js(|r| r.f64())?;
        let out = &port::sanitize_inline(text, max)?;
        wire::write_value(w, out, &S_SANITIZE_INLINE_OUT)?;
        Ok(())
    })
}

static S_PARSE_SECTIONS_OUT: wire::Schema = wire::Schema::List(&wire::Schema::Obj(&[
    ("heading", wire::Schema::Str16),
    ("content", wire::Schema::Str16),
    ("level", wire::Schema::Num),
    ("score", wire::Schema::Num),
]));

/// `parseSections` over the binary wire.
#[napi(js_name = "parseSectionsWire")]
pub fn parse_sections_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let content: String = r.string16()?;
        let out = &port::parse_sections(content)?;
        w.tag(1);
        w.count(out.len());
        for x0 in out.iter() {
            wire::write_value(w, x0, S_PARSE_SECTIONS_OUT.inner())?;
        }
        Ok(())
    })
}

/// `tokenize` over the binary wire.
#[napi(js_name = "tokenizeWire")]
pub fn tokenize_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let text: String = r.string16()?;
        let out = &port::tokenize(text)?;
        w.tag(1);
        w.count(out.len());
        for x0 in out.iter() {
            w.string16(x0);
        }
        Ok(())
    })
}

/// `tokenVariants` over the binary wire.
#[napi(js_name = "tokenVariantsWire")]
pub fn token_variants_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let token: String = r.string16()?;
        let out = &port::token_variants(token)?;
        w.tag(1);
        w.count(out.len());
        for x0 in out.iter() {
            w.string16(x0);
        }
        Ok(())
    })
}

/// `expandTopicTokens` over the binary wire.
#[napi(js_name = "expandTopicTokensWire")]
pub fn expand_topic_tokens_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let tokens: Vec<String> = r.list(|r| r.string16())?;
        let out = &port::expand_topic_tokens(tokens)?;
        w.tag(1);
        w.count(out.len());
        for x0 in out.iter() {
            w.string16(x0);
        }
        Ok(())
    })
}

/// `topicIdentifiers` over the binary wire.
#[napi(js_name = "topicIdentifiersWire")]
pub fn topic_identifiers_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let topic: String = r.string16()?;
        let out = &port::topic_identifiers(topic)?;
        w.tag(1);
        w.count(out.len());
        for x0 in out.iter() {
            w.string16(x0);
        }
        Ok(())
    })
}

/// `identifierStems` over the binary wire.
#[napi(js_name = "identifierStemsWire")]
pub fn identifier_stems_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let topic: String = r.string16()?;
        let out = &port::identifier_stems(topic)?;
        w.tag(1);
        w.count(out.len());
        for x0 in out.iter() {
            w.string16(x0);
        }
        Ok(())
    })
}

/// `substantiveTokens` over the binary wire.
#[napi(js_name = "substantiveTokensWire")]
pub fn substantive_tokens_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let topic: String = r.string16()?;
        let out = &port::substantive_tokens(topic)?;
        w.tag(1);
        w.count(out.len());
        for x0 in out.iter() {
            w.string16(x0);
        }
        Ok(())
    })
}

/// `isHostOrSubdomain` over the binary wire.
#[napi(js_name = "isHostOrSubdomainWire")]
pub fn is_host_or_subdomain_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let url: String = r.string16()?;
        let host: String = r.string16()?;
        let out = &port::is_host_or_subdomain(url, host)?;
        w.bool(*out);
        Ok(())
    })
}

/// `docsBaseSegment` over the binary wire.
#[napi(js_name = "docsBaseSegmentWire")]
pub fn docs_base_segment_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let docs_url: String = r.string16()?;
        let out = &port::docs_base_segment(docs_url)?;
        w.string16(out);
        Ok(())
    })
}

/// `joinDocPath` over the binary wire.
#[napi(js_name = "joinDocPathWire")]
pub fn join_doc_path_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let docs_url: String = r.string16()?;
        let path: String = r.string16()?;
        let out = &port::join_doc_path(docs_url, path)?;
        w.tag(1);
        w.count(out.len());
        for x0 in out.iter() {
            w.string16(x0);
        }
        Ok(())
    })
}

/// `joinDocPaths` over the binary wire.
#[napi(js_name = "joinDocPathsWire")]
pub fn join_doc_paths_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let docs_url: String = r.string16()?;
        let paths: Vec<String> = r.list(|r| r.string16())?;
        let out = &port::join_doc_paths(docs_url, paths)?;
        w.tag(1);
        w.count(out.len());
        for x0 in out.iter() {
            w.string16(x0);
        }
        Ok(())
    })
}

/// `parseMajor` over the binary wire.
#[napi(js_name = "parseMajorWire")]
pub fn parse_major_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let version: Option<String> = r.opt_js(|r| r.string16())?;
        let out = &port::parse_major(version)?;
        match out {
            Some(x0) => {
                w.tag(1);
                w.f64(*x0);
            }
            None => w.tag(0),
        }
        Ok(())
    })
}

/// `sliceVersionBand` over the binary wire.
#[napi(js_name = "sliceVersionBandWire")]
pub fn slice_version_band_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let content: String = r.string16()?;
        let from_version: Option<String> = r.opt_js(|r| r.string16())?;
        let to_version: Option<String> = r.opt_js(|r| r.string16())?;
        let out = &port::slice_version_band(content, from_version, to_version)?;
        w.string16(out);
        Ok(())
    })
}

/// `isNewerVersion` over the binary wire.
#[napi(js_name = "isNewerVersionWire")]
pub fn is_newer_version_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let latest: String = r.string16()?;
        let current: String = r.string16()?;
        let out = &port::is_newer_version(latest, current)?;
        w.bool(*out);
        Ok(())
    })
}

/// `getUpdateNoticeForResponse` over the binary wire.
#[napi(js_name = "getUpdateNoticeForResponseWire")]
pub fn get_update_notice_for_response_wire() -> napi::Result<f64> {
    wire_io(|_r, w| {
        let out = &port::get_update_notice_for_response()?;
        w.string16(out);
        Ok(())
    })
}

/// `formatUpdateNotice` over the binary wire.
#[napi(js_name = "formatUpdateNoticeWire")]
pub fn format_update_notice_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let latest_version: String = r.string16()?;
        let out = &port::format_update_notice(latest_version)?;
        w.string16(out);
        Ok(())
    })
}

/// `getInstallId` over the binary wire.
#[napi(js_name = "getInstallIdWire")]
pub fn get_install_id_wire() -> napi::Result<f64> {
    wire_io(|_r, w| {
        let out = &port::get_install_id()?;
        w.string16(out);
        Ok(())
    })
}

static S_DETECT_WATERMARK_OUT: wire::Schema = wire::Schema::Obj(&[
    ("found", wire::Schema::Bool),
    ("installId", wire::Schema::Str16),
    ("nonce", wire::Schema::Str16),
]);

/// `detectWatermark` over the binary wire.
#[napi(js_name = "detectWatermarkWire")]
pub fn detect_watermark_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let text: String = r.string16()?;
        let out = &port::detect_watermark(text)?;
        wire::write_value(w, out, &S_DETECT_WATERMARK_OUT)?;
        Ok(())
    })
}

/// `responseIntegrityToken` over the binary wire.
#[napi(js_name = "responseIntegrityTokenWire")]
pub fn response_integrity_token_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let text: String = r.string16()?;
        let out = &port::response_integrity_token(text)?;
        w.string16(out);
        Ok(())
    })
}
