//! JS bindings for `src/services/search/`: generated from the signatures in `port.rs` by rust-anything.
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

/// `buildDirectDocsUrls`.
#[napi(js_name = "buildDirectDocsUrls")]
pub fn build_direct_docs_urls(query: String) -> napi::Result<String> {
    run(move || {
        let out = port::build_direct_docs_urls(query)?;
        crate::js::to_json(&out)
    })
}

/// `buildJinaFallbackUrls`.
#[napi(js_name = "buildJinaFallbackUrls")]
pub fn build_jina_fallback_urls(query: String) -> napi::Result<String> {
    run(move || {
        let out = port::build_jina_fallback_urls(query)?;
        crate::js::to_json(&out)
    })
}

/// `absorb`.
#[napi(js_name = "absorb")]
pub fn absorb(fetched: String, results: String, limit: f64) -> napi::Result<String> {
    run(move || {
        let fetched = crate::js::from_json(&fetched)?;
        let mut results = crate::js::from_json(&results)?;
        let (ret, error): (serde_json::Value, Option<String>) =
            match port::absorb(fetched, &mut results, limit) {
                Ok(_) => (crate::js::undefined(), None),
                Err(e) => (crate::js::undefined(), Some(e)),
            };
        let mut after = serde_json::Map::new();
        after.insert(
            "1".to_string(),
            serde_json::to_value(&results).map_err(|e| e.to_string())?,
        );
        crate::js::to_json(
            &serde_json::json!({ "ret": ret, "after": after, "error": error, "stdout": String::new() }),
        )
    })
}

/// `findTopicUrls`.
#[napi(js_name = "findTopicUrls")]
pub fn find_topic_urls(query: String) -> napi::Result<String> {
    run(move || {
        let out = port::find_topic_urls(query)?;
        crate::js::to_json(&out)
    })
}

/// `extractHrefUrls`.
#[napi(js_name = "extractHrefUrls")]
pub fn extract_href_urls(html: String) -> napi::Result<Vec<String>> {
    run(move || {
        let out = port::extract_href_urls(html)?;
        Ok(out)
    })
}

/// `extractUrlsFromHtml`.
#[napi(js_name = "extractUrlsFromHtml")]
pub fn extract_urls_from_html(html: String) -> napi::Result<Vec<String>> {
    run(move || {
        let out = port::extract_urls_from_html(html)?;
        Ok(out)
    })
}

/// `extractDDGUrls`.
#[napi(js_name = "extractDDGUrls")]
pub fn extract_ddg_urls(html: String) -> napi::Result<Vec<String>> {
    run(move || {
        let out = port::extract_ddg_urls(html)?;
        Ok(out)
    })
}

/// `isAuthoritativeUrl`.
#[napi(js_name = "isAuthoritativeUrl")]
pub fn is_authoritative_url(url: String) -> napi::Result<bool> {
    run(move || {
        let out = port::is_authoritative_url(url)?;
        Ok(out)
    })
}

/// `scoreDocUrl`.
#[napi(js_name = "scoreDocUrl")]
pub fn score_doc_url(url: String, query: String) -> napi::Result<f64> {
    run(move || {
        let out = port::score_doc_url(url, query)?;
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

static S_BUILD_DIRECT_DOCS_URLS_OUT: wire::Schema = wire::Schema::List(&wire::Schema::Obj(&[
    ("url", wire::Schema::Str16),
    ("name", wire::Schema::Str16),
]));

/// `buildDirectDocsUrls` over the binary wire.
#[napi(js_name = "buildDirectDocsUrlsWire")]
pub fn build_direct_docs_urls_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let query: String = r.string16()?;
        let out = &port::build_direct_docs_urls(query)?;
        w.tag(1);
        w.count(out.len());
        for x0 in out.iter() {
            wire::write_value(w, x0, S_BUILD_DIRECT_DOCS_URLS_OUT.inner())?;
        }
        Ok(())
    })
}

static S_BUILD_JINA_FALLBACK_URLS_OUT: wire::Schema = wire::Schema::List(&wire::Schema::Obj(&[
    ("url", wire::Schema::Str16),
    ("name", wire::Schema::Str16),
]));

/// `buildJinaFallbackUrls` over the binary wire.
#[napi(js_name = "buildJinaFallbackUrlsWire")]
pub fn build_jina_fallback_urls_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let query: String = r.string16()?;
        let out = &port::build_jina_fallback_urls(query)?;
        w.tag(1);
        w.count(out.len());
        for x0 in out.iter() {
            wire::write_value(w, x0, S_BUILD_JINA_FALLBACK_URLS_OUT.inner())?;
        }
        Ok(())
    })
}

static S_FIND_TOPIC_URLS_OUT: wire::Schema = wire::Schema::List(&wire::Schema::Obj(&[
    ("urls", wire::Schema::List(&wire::Schema::Str16)),
    ("name", wire::Schema::Str16),
]));

/// `findTopicUrls` over the binary wire.
#[napi(js_name = "findTopicUrlsWire")]
pub fn find_topic_urls_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let query: String = r.string16()?;
        let out = &port::find_topic_urls(query)?;
        w.tag(1);
        w.count(out.len());
        for x0 in out.iter() {
            wire::write_value(w, x0, S_FIND_TOPIC_URLS_OUT.inner())?;
        }
        Ok(())
    })
}

/// `extractHrefUrls` over the binary wire.
#[napi(js_name = "extractHrefUrlsWire")]
pub fn extract_href_urls_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let html: String = r.string16()?;
        let out = &port::extract_href_urls(html)?;
        w.tag(1);
        w.count(out.len());
        for x0 in out.iter() {
            w.string16(x0);
        }
        Ok(())
    })
}

/// `extractUrlsFromHtml` over the binary wire.
#[napi(js_name = "extractUrlsFromHtmlWire")]
pub fn extract_urls_from_html_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let html: String = r.string16()?;
        let out = &port::extract_urls_from_html(html)?;
        w.tag(1);
        w.count(out.len());
        for x0 in out.iter() {
            w.string16(x0);
        }
        Ok(())
    })
}

/// `extractDDGUrls` over the binary wire.
#[napi(js_name = "extractDDGUrlsWire")]
pub fn extract_ddg_urls_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let html: String = r.string16()?;
        let out = &port::extract_ddg_urls(html)?;
        w.tag(1);
        w.count(out.len());
        for x0 in out.iter() {
            w.string16(x0);
        }
        Ok(())
    })
}

/// `isAuthoritativeUrl` over the binary wire.
#[napi(js_name = "isAuthoritativeUrlWire")]
pub fn is_authoritative_url_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let url: String = r.string16()?;
        let out = &port::is_authoritative_url(url)?;
        w.bool(*out);
        Ok(())
    })
}

/// `scoreDocUrl` over the binary wire.
#[napi(js_name = "scoreDocUrlWire")]
pub fn score_doc_url_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let url: String = r.string16()?;
        let query: String = r.string16()?;
        let out = &port::score_doc_url(url, query)?;
        w.f64(*out);
        Ok(())
    })
}
