//! JS bindings for `src/utils/html/`: generated from the signatures in `port.rs` by rust-anything.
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

/// `stripNoisyElements`.
#[napi(js_name = "stripNoisyElements")]
pub fn strip_noisy_elements(html: String) -> napi::Result<String> {
    run(move || {
        let out = port::strip_noisy_elements(html)?;
        crate::js::to_json(&out)
    })
}

/// `extractMainContent`.
#[napi(js_name = "extractMainContent")]
pub fn extract_main_content(html: String) -> napi::Result<String> {
    run(move || {
        let out = port::extract_main_content(html)?;
        crate::js::to_json(&out)
    })
}

/// `stripTags`.
#[napi(js_name = "stripTags")]
pub fn strip_tags(html: String) -> napi::Result<String> {
    run(move || {
        let out = port::strip_tags(html)?;
        crate::js::to_json(&out)
    })
}

/// `normalizeHref`.
#[napi(js_name = "normalizeHref")]
pub fn normalize_href(raw_href: String) -> napi::Result<String> {
    run(move || {
        let out = port::normalize_href(raw_href)?;
        crate::js::to_json(&out)
    })
}

/// `isSafeHref`.
#[napi(js_name = "isSafeHref")]
pub fn is_safe_href(normalized: String) -> napi::Result<bool> {
    run(move || {
        let out = port::is_safe_href(normalized)?;
        Ok(out)
    })
}

/// `convertTable`.
#[napi(js_name = "convertTable")]
pub fn convert_table(table_html: String) -> napi::Result<String> {
    run(move || {
        let out = port::convert_table(table_html)?;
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

static S_STRIP_NOISY_ELEMENTS_OUT: wire::Schema = wire::Schema::Str16;

/// `stripNoisyElements` over the binary wire.
#[napi(js_name = "stripNoisyElementsWire")]
pub fn strip_noisy_elements_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let html: String = r.string16()?;
        let out = &port::strip_noisy_elements(html)?;
        wire::write_value(w, out, &S_STRIP_NOISY_ELEMENTS_OUT)?;
        Ok(())
    })
}

static S_EXTRACT_MAIN_CONTENT_OUT: wire::Schema = wire::Schema::Str16;

/// `extractMainContent` over the binary wire.
#[napi(js_name = "extractMainContentWire")]
pub fn extract_main_content_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let html: String = r.string16()?;
        let out = &port::extract_main_content(html)?;
        wire::write_value(w, out, &S_EXTRACT_MAIN_CONTENT_OUT)?;
        Ok(())
    })
}

static S_STRIP_TAGS_OUT: wire::Schema = wire::Schema::Str16;

/// `stripTags` over the binary wire.
#[napi(js_name = "stripTagsWire")]
pub fn strip_tags_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let html: String = r.string16()?;
        let out = &port::strip_tags(html)?;
        wire::write_value(w, out, &S_STRIP_TAGS_OUT)?;
        Ok(())
    })
}

static S_NORMALIZE_HREF_OUT: wire::Schema = wire::Schema::Str16;

/// `normalizeHref` over the binary wire.
#[napi(js_name = "normalizeHrefWire")]
pub fn normalize_href_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let raw_href: String = r.string16()?;
        let out = &port::normalize_href(raw_href)?;
        wire::write_value(w, out, &S_NORMALIZE_HREF_OUT)?;
        Ok(())
    })
}

/// `isSafeHref` over the binary wire.
#[napi(js_name = "isSafeHrefWire")]
pub fn is_safe_href_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let normalized: String = r.string16()?;
        let out = &port::is_safe_href(normalized)?;
        w.bool(*out);
        Ok(())
    })
}

static S_CONVERT_TABLE_OUT: wire::Schema = wire::Schema::Str16;

/// `convertTable` over the binary wire.
#[napi(js_name = "convertTableWire")]
pub fn convert_table_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let table_html: String = r.string16()?;
        let out = &port::convert_table(table_html)?;
        wire::write_value(w, out, &S_CONVERT_TABLE_OUT)?;
        Ok(())
    })
}
