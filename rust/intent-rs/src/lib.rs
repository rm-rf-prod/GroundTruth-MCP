//! JS bindings for `src/services/intent/`: generated from the signatures in `port.rs` by rust-anything.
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

/// `removeNoise`.
#[napi(js_name = "removeNoise")]
pub fn remove_noise(query: String) -> napi::Result<String> {
    run(move || {
        let out = port::remove_noise(query)?;
        Ok(out)
    })
}

/// `stripNoise`.
#[napi(js_name = "stripNoise")]
pub fn strip_noise(query: String) -> napi::Result<String> {
    run(move || {
        let out = port::strip_noise(query)?;
        Ok(out)
    })
}

/// `isProjectLevelInvocation`.
#[napi(js_name = "isProjectLevelInvocation")]
pub fn is_project_level_invocation(query: String) -> napi::Result<bool> {
    run(move || {
        let out = port::is_project_level_invocation(query)?;
        Ok(out)
    })
}

/// `extractMigrationVersions`.
#[napi(js_name = "extractMigrationVersions")]
pub fn extract_migration_versions(text: String) -> napi::Result<String> {
    run(move || {
        let out = port::extract_migration_versions(text)?;
        crate::js::to_json(&out)
    })
}

/// `extractTopic`.
#[napi(js_name = "extractTopic")]
pub fn extract_topic(text: String) -> napi::Result<napi::bindgen_prelude::Either<String, ()>> {
    run(move || {
        let out = port::extract_topic(text)?;
        Ok(out.map_or(
            napi::bindgen_prelude::Either::B(()),
            napi::bindgen_prelude::Either::A,
        ))
    })
}

/// `residualTopic`.
#[napi(js_name = "residualTopic")]
pub fn residual_topic(
    raw: String,
    phrases: Vec<String>,
) -> napi::Result<napi::bindgen_prelude::Either<String, ()>> {
    run(move || {
        let out = port::residual_topic(raw, phrases)?;
        Ok(out.map_or(
            napi::bindgen_prelude::Either::B(()),
            napi::bindgen_prelude::Either::A,
        ))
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

/// `resolveName`.
#[napi(js_name = "resolveName")]
pub fn resolve_name(name: String) -> napi::Result<String> {
    run(move || {
        let out = port::resolve_name(name)?;
        crate::js::to_json(&out)
    })
}

/// `renderRoutingTable`.
#[napi(js_name = "renderRoutingTable")]
pub fn render_routing_table() -> napi::Result<String> {
    run(move || {
        let out = port::render_routing_table()?;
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

/// `removeNoise` over the binary wire.
#[napi(js_name = "removeNoiseWire")]
pub fn remove_noise_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let query: String = r.string16()?;
        let out = &port::remove_noise(query)?;
        w.string16(out);
        Ok(())
    })
}

/// `stripNoise` over the binary wire.
#[napi(js_name = "stripNoiseWire")]
pub fn strip_noise_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let query: String = r.string16()?;
        let out = &port::strip_noise(query)?;
        w.string16(out);
        Ok(())
    })
}

/// `isProjectLevelInvocation` over the binary wire.
#[napi(js_name = "isProjectLevelInvocationWire")]
pub fn is_project_level_invocation_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let query: String = r.string16()?;
        let out = &port::is_project_level_invocation(query)?;
        w.bool(*out);
        Ok(())
    })
}

static S_EXTRACT_MIGRATION_VERSIONS_OUT: wire::Schema = wire::Schema::Obj(&[
    ("from", wire::Schema::OptJs(&wire::Schema::Str16)),
    ("to", wire::Schema::OptJs(&wire::Schema::Str16)),
]);

/// `extractMigrationVersions` over the binary wire.
#[napi(js_name = "extractMigrationVersionsWire")]
pub fn extract_migration_versions_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let text: String = r.string16()?;
        let out = &port::extract_migration_versions(text)?;
        wire::write_value(w, out, &S_EXTRACT_MIGRATION_VERSIONS_OUT)?;
        Ok(())
    })
}

/// `extractTopic` over the binary wire.
#[napi(js_name = "extractTopicWire")]
pub fn extract_topic_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let text: String = r.string16()?;
        let out = &port::extract_topic(text)?;
        match out {
            Some(x0) => {
                w.tag(1);
                w.string16(x0);
            }
            None => w.tag(0),
        }
        Ok(())
    })
}

/// `residualTopic` over the binary wire.
#[napi(js_name = "residualTopicWire")]
pub fn residual_topic_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let raw: String = r.string16()?;
        let phrases: Vec<String> = r.list(|r| r.string16())?;
        let out = &port::residual_topic(raw, phrases)?;
        match out {
            Some(x0) => {
                w.tag(1);
                w.string16(x0);
            }
            None => w.tag(0),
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

static S_RESOLVE_NAME_OUT: wire::Schema = wire::Schema::OptJs(&wire::Schema::Obj(&[
    ("id", wire::Schema::Str16),
    ("name", wire::Schema::Str16),
    ("aliases", wire::Schema::List(&wire::Schema::Str16)),
    ("description", wire::Schema::Str16),
    ("docsUrl", wire::Schema::Str16),
    ("llmsTxtUrl", wire::Schema::OptJs(&wire::Schema::Str16)),
    ("llmsFullTxtUrl", wire::Schema::OptJs(&wire::Schema::Str16)),
    ("githubUrl", wire::Schema::OptJs(&wire::Schema::Str16)),
    ("npmPackage", wire::Schema::OptJs(&wire::Schema::Str16)),
    ("pypiPackage", wire::Schema::OptJs(&wire::Schema::Str16)),
    ("language", wire::Schema::List(&wire::Schema::Str16)),
    ("tags", wire::Schema::List(&wire::Schema::Str16)),
    (
        "bestPracticesPaths",
        wire::Schema::OptJs(&wire::Schema::List(&wire::Schema::Str16)),
    ),
    (
        "urlPatterns",
        wire::Schema::OptJs(&wire::Schema::List(&wire::Schema::Str16)),
    ),
]));

/// `resolveName` over the binary wire.
#[napi(js_name = "resolveNameWire")]
pub fn resolve_name_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let name: String = r.string16()?;
        let out = &port::resolve_name(name)?;
        match out {
            Some(x0) => {
                w.tag(1);
                wire::write_value(w, x0, S_RESOLVE_NAME_OUT.inner())?;
            }
            None => w.tag(0),
        }
        Ok(())
    })
}

/// `renderRoutingTable` over the binary wire.
#[napi(js_name = "renderRoutingTableWire")]
pub fn render_routing_table_wire() -> napi::Result<f64> {
    wire_io(|_r, w| {
        let out = &port::render_routing_table()?;
        w.string16(out);
        Ok(())
    })
}
