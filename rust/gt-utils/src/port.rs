//! The Rust port of `src/utils/`. Exports are compact (rustfmt skipped) so this file stays small;
//! the logic lives in `port/*.rs` and gt-core. After changing a signature, run `rust-anything refresh`.

#![forbid(unsafe_code)]

const SERVER_VERSION: &str = gt_core::SERVER_VERSION;

mod bm25;
mod cache_api;
mod env_int;
mod extract;
mod guard;
mod html_md;
mod html_page;
mod inject;
mod lockfile;
pub mod path_guard;
mod quality;
#[cfg(test)]
mod re_fold_tests;
#[cfg(test)]
#[path = "port/re_speed_tests.rs"]
mod re_speed_tests;
mod result_guarantee;
mod sanitize;
mod sections;
mod tokens;
mod urls;
#[cfg(test)]
mod utils_hardening_tests;
mod version_band;
mod version_check;
mod watermark;
mod watermark_key;
mod year;

use gt_core::{entities, jsval, s16, tokenize};

/// Port of `decodeHtmlEntities` (`src/utils/decode-entities.ts:59`).
#[rustfmt::skip]
pub fn decode_html_entities(text: String) -> Result<serde_json::Value, String> { Ok(s16::out(&entities::decode_html_entities(&s16::u(&text))?)) }
/// Port of `decodeCfEmail` (`src/utils/decode-entities.ts:94`).
#[rustfmt::skip]
pub fn decode_cf_email(hex: String) -> Result<String, String> { Ok(s16::string(&entities::decode_cf_email(&s16::u(&hex)))) }
/// Port of `decodeCloudflareEmails` (`src/utils/decode-entities.ts:115`).
#[rustfmt::skip]
pub fn decode_cloudflare_emails(html: String) -> Result<String, String> { Ok(s16::string(&entities::decode_cloudflare_emails(&s16::u(&html)))) }
/// Port of `stripCloudflareEmailMarkdown` (`src/utils/decode-entities.ts:138`).
#[rustfmt::skip]
pub fn strip_cloudflare_email_markdown(md: String) -> Result<String, String> { Ok(s16::string(&entities::strip_cloudflare_email_markdown(&s16::u(&md)))) }
/// Port of `extractRelevantContent` (`src/utils/extract.ts:15`).
#[rustfmt::skip]
pub fn extract_relevant_content(content: String, topic: String, token_limit: serde_json::Value) -> Result<serde_json::Value, String> { let limit = if crate::js::is_undefined(&token_limit) { extract::default_token_limit()? } else { jsval::to_number(Some(&token_limit)) }; Ok(extract::extract(&content, &topic, limit)) }
/// Port of `normalizeQueryYear` (`src/utils/extract.ts:128`).
#[rustfmt::skip]
pub fn normalize_query_year(query: String) -> Result<serde_json::Value, String> { Ok(s16::out(&year::normalize_query_year(&s16::u(&query)))) }
/// Port of `isExtractionAttempt` (`src/utils/guard.ts:116`).
#[rustfmt::skip]
pub fn is_extraction_attempt(query: String) -> Result<bool, String> { Ok(guard::is_extraction_attempt(&s16::u(&query))) }
/// Port of `withNotice` (`src/utils/guard.ts:136`).
#[rustfmt::skip]
pub fn with_notice(text: String) -> Result<serde_json::Value, String> { Ok(s16::out(&guard::with_notice(&s16::u(&text))?)) }
/// Port of `markupDensity` (`src/utils/html-to-md.ts:131`).
#[rustfmt::skip]
pub fn markup_density(text: String) -> Result<f64, String> { Ok(html_page::markup_density(&s16::u(&text))) }
/// Port of `visibleTextLength` (`src/utils/html-to-md.ts:137`).
#[rustfmt::skip]
pub fn visible_text_length(html: String) -> Result<f64, String> { Ok(html_page::visible_text_length(&s16::u(&html)) as f64) }
/// Port of `looksLikeHtml` (`src/utils/html-to-md.ts:159`).
#[rustfmt::skip]
pub fn looks_like_html(text: String, content_type: Option<String>) -> Result<bool, String> { let kind = s16::u(content_type.as_deref().unwrap_or("")); Ok(html_page::looks_like_html(&s16::u(&text), &kind)) }
/// Port of `convertHtmlToMarkdown` (`src/utils/html-to-md.ts:169`).
#[rustfmt::skip]
pub fn convert_html_to_markdown(html: String) -> Result<serde_json::Value, String> { Ok(s16::out(&html_page::convert_html_to_markdown(&s16::u(&html))?)) }
/// Port of `redactInjections` (`src/utils/injection-scan.ts:77`).
#[rustfmt::skip]
pub fn redact_injections(text: String) -> Result<String, String> { Ok(s16::string(&inject::redact(&s16::u(&text)))) }
/// Port of `detectVersionFromLockfile` (`src/utils/lockfile.ts:14`).
#[rustfmt::skip]
pub async fn detect_version_from_lockfile(project_path: String, package_name: String) -> Result<serde_json::Value, String> { tokio::task::spawn_blocking(move || lockfile::detect_version(&project_path, &package_name)).await.map_err(|e| e.to_string()) }
/// Port of `detectAllVersions` (`src/utils/lockfile.ts:84`).
#[rustfmt::skip]
pub async fn detect_all_versions(project_path: String, package_names: Vec<String>) -> Result<serde_json::Value, String> { tokio::task::spawn_blocking(move || lockfile::detect_all(&project_path, &package_names)).await.map_err(|e| e.to_string()) }
/// Port of `parseNotebook` (`src/utils/notebook.ts:52`).
#[rustfmt::skip]
pub fn parse_notebook(raw: String) -> Result<serde_json::Value, String> { Ok(gt_core::notebook::parse_notebook(&raw).map_or(serde_json::Value::Null, |c| serde_json::Value::Array(c.iter().map(|s| s16::out(s)).collect()))) }
/// Port of `computeQualityScore` (`src/utils/quality.ts:43`).
#[rustfmt::skip]
pub fn compute_quality_score(content: String, topic: String, source_type: String, target_versions: Option<Vec<String>>) -> Result<serde_json::Value, String> { quality::compute_quality_score(&content, &topic, &source_type, target_versions.as_deref()) }
/// Port of `filterReleasesByVersion` (`src/utils/release-filter.ts:9`).
#[rustfmt::skip]
pub fn filter_releases_by_version(raw: String, from_version: Option<String>, to_version: Option<String>) -> Result<String, String> { Ok(version_band::filter_releases(&raw, from_version.as_deref(), to_version.as_deref())) }
/// Port of `buildFallbackResponse` (`src/utils/result-guarantee.ts:24`).
#[rustfmt::skip]
pub fn build_fallback_response(ctx: serde_json::Value) -> Result<serde_json::Value, String> { Ok(s16::out(&result_guarantee::build_fallback_response(&ctx)?)) }
/// Port of `guaranteeText` (`src/utils/result-guarantee.ts:65`).
#[rustfmt::skip]
pub fn guarantee_text(candidate: serde_json::Value, fallback: serde_json::Value, min_length: serde_json::Value) -> Result<serde_json::Value, String> { result_guarantee::guarantee_text(&candidate, &fallback, Some(&min_length)) }
/// Port of `stripMdxResidue` (`src/utils/sanitize.ts:61`).
#[rustfmt::skip]
pub fn strip_mdx_residue(text: String) -> Result<String, String> { Ok(s16::string(&sanitize::strip_mdx_residue(&s16::u(&text)))) }
/// Port of `sanitizeContent` (`src/utils/sanitize.ts:88`).
#[rustfmt::skip]
pub fn sanitize_content(content: String) -> Result<serde_json::Value, String> { Ok(s16::out(&sanitize::sanitize_content(&s16::u(&content))?)) }
/// Port of `sanitizeInline` (`src/utils/sanitize.ts:153`).
#[rustfmt::skip]
pub fn sanitize_inline(text: String, max: Option<f64>) -> Result<serde_json::Value, String> { Ok(s16::out(&sanitize::sanitize_inline(&s16::u(&text), max.unwrap_or(300.0))?)) }
/// Port of `parseSections` (`src/utils/sections.ts:24`).
#[rustfmt::skip]
pub fn parse_sections(content: String) -> Result<Vec<serde_json::Value>, String> { Ok(cache_api::parse(&content)) }
/// Port of `tokenize` (`src/utils/tokenize.ts:3`).
#[rustfmt::skip]
pub fn tokenize(text: String) -> Result<Vec<String>, String> { Ok(tokenize::tokenize_str(&text)) }
/// Port of `tokenVariants` (`src/utils/tokenize.ts:15`).
#[rustfmt::skip]
pub fn token_variants(token: String) -> Result<Vec<String>, String> { Ok(tokens::token_variants(&token)) }
/// Port of `expandTopicTokens` (`src/utils/tokenize.ts:20`).
#[rustfmt::skip]
pub fn expand_topic_tokens(tokens: Vec<String>) -> Result<Vec<String>, String> { Ok(tokens::expand_topic_tokens(&tokens)) }
/// Port of `topicIdentifiers` (`src/utils/tokenize.ts:33`).
#[rustfmt::skip]
pub fn topic_identifiers(topic: String) -> Result<Vec<String>, String> { Ok(tokens::topic_identifiers(&topic)) }
/// Port of `identifierStems` (`src/utils/tokenize.ts:50`).
#[rustfmt::skip]
pub fn identifier_stems(topic: String) -> Result<Vec<String>, String> { Ok(tokens::identifier_stems(&topic)) }
/// Port of `substantiveTokens` (`src/utils/tokenize.ts:56`).
#[rustfmt::skip]
pub fn substantive_tokens(topic: String) -> Result<Vec<String>, String> { Ok(tokens::substantive_tokens(&topic)) }
/// Port of `isHostOrSubdomain` (`src/utils/url-host.ts:2`).
#[rustfmt::skip]
pub fn is_host_or_subdomain(url: String, host: String) -> Result<bool, String> { Ok(urls::is_host_or_subdomain(&url, &host)) }
/// Port of `docsBaseSegment` (`src/utils/url-join.ts:32`).
#[rustfmt::skip]
pub fn docs_base_segment(docs_url: String) -> Result<String, String> { Ok(urls::docs_base_segment(&docs_url)) }
/// Port of `joinDocPath` (`src/utils/url-join.ts:45`).
#[rustfmt::skip]
pub fn join_doc_path(docs_url: String, path: String) -> Result<Vec<String>, String> { Ok(urls::join_doc_path(&docs_url, &path)) }
/// Port of `joinDocPaths` (`src/utils/url-join.ts:69`).
#[rustfmt::skip]
pub fn join_doc_paths(docs_url: String, paths: Vec<String>) -> Result<Vec<String>, String> { Ok(urls::join_doc_paths(&docs_url, &paths)) }
/// Port of `parseMajor` (`src/utils/version-band.ts:7`).
#[rustfmt::skip]
pub fn parse_major(version: Option<String>) -> Result<Option<f64>, String> { Ok(version_band::parse_major(version.as_deref())) }
/// Port of `sliceVersionBand` (`src/utils/version-band.ts:44`).
#[rustfmt::skip]
pub fn slice_version_band(content: String, from_version: Option<String>, to_version: Option<String>) -> Result<String, String> { Ok(version_band::slice_version_band(&content, from_version.as_deref(), to_version.as_deref())) }
/// Port of `isNewerVersion` (`src/utils/version-check.ts:32`).
#[rustfmt::skip]
pub fn is_newer_version(latest: String, current: String) -> Result<bool, String> { Ok(version_band::is_newer(&latest, &current)) }
/// Port of `checkForUpdate` (`src/utils/version-check.ts:42`).
#[rustfmt::skip]
pub async fn check_for_update() -> Result<Option<String>, String> { let latest = tokio::task::spawn_blocking(version_check::latest_version) .await .map_err(|e| e.to_string())??; Ok(latest.filter(|v| version_band::is_newer(v, SERVER_VERSION))) }
/// Port of `getUpdateNoticeForResponse` (`src/utils/version-check.ts:57`).
#[rustfmt::skip]
pub fn get_update_notice_for_response() -> Result<String, String> { Ok(String::new()) }
/// Port of `formatUpdateNotice` (`src/utils/version-check.ts:62`).
#[rustfmt::skip]
pub fn format_update_notice(latest_version: String) -> Result<String, String> { Ok(format!("[UPDATE AVAILABLE] GroundTruth v{latest_version} is out (you have v{SERVER_VERSION}). Run: npx @groundtruth-mcp/gt-mcp@latest" )) }
/// Port of `getInstallId` (`src/utils/watermark.ts:46`).
#[rustfmt::skip]
pub fn get_install_id() -> Result<String, String> { watermark::install_id() }
/// Port of `detectWatermark` (`src/utils/watermark.ts:111`).
#[rustfmt::skip]
pub fn detect_watermark(text: String) -> Result<serde_json::Value, String> { let (found, install_id, nonce) = watermark::detect(&s16::u(&text)); Ok(serde_json::json!({ "found": found, "installId": install_id, "nonce": nonce })) }
/// Port of `responseIntegrityToken` (`src/utils/watermark.ts:145`).
#[rustfmt::skip]
pub fn response_integrity_token(text: String) -> Result<String, String> { Ok(watermark::integrity_token(&s16::u(&text))) }
