//! `src/services/resolve/llms-probe.ts`: finds a site's llms.txt and llms-full.txt.

use futures::future::join_all;
use gt_core::json_js::parse;
use gt_core::rx::{Rx, fixed};
use gt_core::s16::u;
use gt_net::cache::{disk_doc_cache, llms_probe_cache};
use gt_net::guard::assert_public_url;
use gt_net::http::body::{discard_body, response_header};
use gt_net::http::negative_cache::{is_known_missing, remember_missing};
use gt_net::http::request::fetch_with_timeout;
use gt_net::http::single_flight::{FlightMap, single_flight};
use gt_net::json_out::stringify;
use gt_net::types::LlmsProbe;
use serde_json::{Map, Value};
use std::sync::LazyLock;
use url::Url;

/// Probe answers (negatives included) change rarely; persisting them spares every new process the round trips.
const PROBE_TTL_MS: f64 = 24.0 * 60.0 * 60.0 * 1000.0;

static IN_FLIGHT: LazyLock<FlightMap<LlmsProbe>> = LazyLock::new(FlightMap::new);
static HTML: LazyLock<Rx> = LazyLock::new(|| fixed("html", "i"));

/// Strips the fragment (#readme), the query (?utm) and trailing slashes, which break `{homepage}/llms.txt`
/// style concatenation. `None` for text that is not a URL.
fn normalize_homepage_for_probe(homepage: &str) -> Option<String> {
    let mut parsed = Url::parse(homepage).ok()?;
    parsed.set_fragment(None);
    parsed.set_query(None);
    if !parsed.cannot_be_a_base() && parsed.path().len() > 1 {
        let trimmed = parsed.path().trim_end_matches('/').to_string();
        parsed.set_path(&trimmed);
    }
    let text = parsed.to_string();
    Some(text.strip_suffix('/').unwrap_or(&text).to_string())
}

/// "unknown" = offline, timeout, 403/429/5xx: no answer about the file, so never persisted.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Probe {
    Found,
    Missing,
    Unknown,
}

/// HEAD-like existence check: the body (llms-full.txt can be megabytes) is never downloaded.
async fn exists(url: &str) -> Probe {
    if is_known_missing(url) {
        return Probe::Missing;
    }
    let Ok(mut res) = fetch_with_timeout(url, 5000.0, &[]).await else {
        return Probe::Unknown;
    };
    discard_body(&mut res);
    if res.status == 404 || res.status == 410 {
        remember_missing(url);
        return Probe::Missing;
    }
    if !res.ok() {
        return Probe::Unknown;
    }
    // A redirect onto an HTML page (radix-ui.com does this) is not an llms.txt.
    let kind = response_header(&res, "content-type").unwrap_or_default();
    if HTML.test(&u(&kind)) {
        Probe::Missing
    } else {
        Probe::Found
    }
}

/// A cached probe: any JSON object (an array or a scalar is not one). Fields that are not strings are dropped.
fn parse_probe(raw: Option<&str>) -> Option<LlmsProbe> {
    let parsed = parse(raw.filter(|text| !text.is_empty())?)?;
    let Value::Object(fields) = &*parsed else {
        return None;
    };
    let text = |key: &str| fields.get(key).and_then(Value::as_str).map(str::to_string);
    Some(LlmsProbe {
        llms_txt_url: text("llmsTxtUrl"),
        llms_full_txt_url: text("llmsFullTxtUrl"),
    })
}

/// `probeLlmsTxt`: the llms.txt and llms-full.txt URLs a docs site serves, `{}` when it has none.
pub async fn probe_llms_txt(homepage: &str) -> LlmsProbe {
    let Some(base) = normalize_homepage_for_probe(homepage) else {
        return LlmsProbe::default();
    };
    if assert_public_url(&base).is_err() {
        return LlmsProbe::default();
    }
    let Ok(parsed) = Url::parse(&base) else {
        return LlmsProbe::default();
    };
    // A repo page has no llms.txt, and github.com/llms.txt is GitHub's own product index.
    if parsed.host_str() == Some("github.com") {
        return LlmsProbe::default();
    }
    let origin = parsed.origin().ascii_serialization();
    // Key on the full normalized base path, not just the origin: two libraries on the same host
    // (docs.example.com/react vs /vue) must not share a probe result.
    let cache_key = format!("llms-probe:{base}");
    if let Some(hit) = llms_probe_cache().get(&cache_key) {
        return hit;
    }
    if let Some(hit) = parse_probe(disk_doc_cache().get(&cache_key).await.as_deref()) {
        llms_probe_cache().set(&cache_key, hit.clone());
        return hit;
    }
    // Detached: a cancelled call must not abort the probes into a cached {} for everyone.
    let key = cache_key.clone();
    single_flight(&IN_FLIGHT, &key, move || {
        probe_network(base, origin, cache_key)
    })
    .await
}

async fn probe_network(base: String, origin: String, cache_key: String) -> LlmsProbe {
    // Docs-scoped first, then the site-wide spots (firebase.google.com serves /docs/llms.txt and 404s at the
    // root). Never `{base}/docs/`: for a /docs docsUrl that is /docs/docs/llms.txt. One parallel round.
    let mut bases = vec![base];
    for candidate in [format!("{origin}/docs"), origin] {
        if !bases.contains(&candidate) {
            bases.push(candidate);
        }
    }
    let found = join_all(bases.iter().map(|b| async move {
        let (full_url, txt_url) = (format!("{b}/llms-full.txt"), format!("{b}/llms.txt"));
        let (full, txt) = futures::join!(exists(&full_url), exists(&txt_url));
        (b, full, txt)
    }))
    .await;
    let hit_at = found
        .iter()
        .position(|(_, full, txt)| *full == Probe::Found || *txt == Probe::Found);
    let mut result = LlmsProbe::default();
    let mut json = Map::new();
    if let Some(&(b, full, txt)) = hit_at.and_then(|i| found.get(i)) {
        if full == Probe::Found {
            result.llms_full_txt_url = Some(format!("{b}/llms-full.txt"));
        }
        if txt == Probe::Found {
            result.llms_txt_url = Some(format!("{b}/llms.txt"));
        }
    }
    if let Some(url) = &result.llms_full_txt_url {
        json.insert("llmsFullTxtUrl".into(), Value::String(url.clone()));
    }
    if let Some(url) = &result.llms_txt_url {
        json.insert("llmsTxtUrl".into(), Value::String(url.clone()));
    }
    llms_probe_cache().set(&cache_key, result.clone());
    // Persist only an answer a retry could not change: every probe at or before the chosen base must have been
    // definitive. Otherwise memory-only, as before.
    let decided = hit_at.map_or(found.len(), |i| i + 1);
    if found
        .iter()
        .take(decided)
        .all(|(_, full, txt)| *full != Probe::Unknown && *txt != Probe::Unknown)
    {
        disk_doc_cache().set_detached(&cache_key, stringify(&Value::Object(json)), PROBE_TTL_MS);
    }
    result
}
