//! JS bindings for `src/utils/deps/`: generated from the signatures in `port.rs` by rust-anything.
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

/// `detectDependencies`.
#[napi(js_name = "detectDependencies")]
pub async fn detect_dependencies(project_path: String) -> napi::Result<String> {
    run_async(async move {
        let out = port::detect_dependencies(project_path).await?;
        crate::js::to_json(&out)
    })
    .await
}

/// `parsePackageJson`.
#[napi(js_name = "parsePackageJson")]
pub fn parse_package_json(content: String) -> napi::Result<String> {
    run(move || {
        let out = port::parse_package_json(content)?;
        crate::js::to_json(&out)
    })
}

/// `parseComposerJson`.
#[napi(js_name = "parseComposerJson")]
pub fn parse_composer_json(content: String) -> napi::Result<String> {
    run(move || {
        let out = port::parse_composer_json(content)?;
        crate::js::to_json(&out)
    })
}

/// `parseDenoJson`.
#[napi(js_name = "parseDenoJson")]
pub fn parse_deno_json(content: String) -> napi::Result<String> {
    run(move || {
        let out = port::parse_deno_json(content)?;
        crate::js::to_json(&out)
    })
}

/// `parseGemfile`.
#[napi(js_name = "parseGemfile")]
pub fn parse_gemfile(content: String) -> napi::Result<Vec<String>> {
    run(move || {
        let out = port::parse_gemfile(content)?;
        Ok(out)
    })
}

/// `parseCargoToml`.
#[napi(js_name = "parseCargoToml")]
pub fn parse_cargo_toml(content: String) -> napi::Result<Vec<String>> {
    run(move || {
        let out = port::parse_cargo_toml(content)?;
        Ok(out)
    })
}

/// `parseGoMod`.
#[napi(js_name = "parseGoMod")]
pub fn parse_go_mod(content: String) -> napi::Result<Vec<String>> {
    run(move || {
        let out = port::parse_go_mod(content)?;
        Ok(out)
    })
}

/// `parsePomXml`.
#[napi(js_name = "parsePomXml")]
pub fn parse_pom_xml(content: String) -> napi::Result<Vec<String>> {
    run(move || {
        let out = port::parse_pom_xml(content)?;
        Ok(out)
    })
}

/// `parseGradle`.
#[napi(js_name = "parseGradle")]
pub fn parse_gradle(content: String) -> napi::Result<Vec<String>> {
    run(move || {
        let out = port::parse_gradle(content)?;
        Ok(out)
    })
}

/// `parsePubspec`.
#[napi(js_name = "parsePubspec")]
pub fn parse_pubspec(content: String) -> napi::Result<Vec<String>> {
    run(move || {
        let out = port::parse_pubspec(content)?;
        Ok(out)
    })
}

/// `parseNotebookDependencies`.
#[napi(js_name = "parseNotebookDependencies")]
pub fn parse_notebook_dependencies(cells: Vec<String>) -> napi::Result<Vec<String>> {
    run(move || {
        let out = port::parse_notebook_dependencies(cells)?;
        Ok(out)
    })
}

/// `parseRequirementsTxt`.
#[napi(js_name = "parseRequirementsTxt")]
pub fn parse_requirements_txt(content: String) -> napi::Result<Vec<String>> {
    run(move || {
        let out = port::parse_requirements_txt(content)?;
        Ok(out)
    })
}

/// `parsePyproject`.
#[napi(js_name = "parsePyproject")]
pub fn parse_pyproject(content: String) -> napi::Result<Vec<String>> {
    run(move || {
        let out = port::parse_pyproject(content)?;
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

static S_PARSE_PACKAGE_JSON_OUT: wire::Schema = wire::Schema::List(&wire::Schema::Str16);

/// `parsePackageJson` over the binary wire.
#[napi(js_name = "parsePackageJsonWire")]
pub fn parse_package_json_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let content: String = r.string16()?;
        let out = &port::parse_package_json(content)?;
        wire::write_value(w, out, &S_PARSE_PACKAGE_JSON_OUT)?;
        Ok(())
    })
}

static S_PARSE_COMPOSER_JSON_OUT: wire::Schema = wire::Schema::List(&wire::Schema::Str16);

/// `parseComposerJson` over the binary wire.
#[napi(js_name = "parseComposerJsonWire")]
pub fn parse_composer_json_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let content: String = r.string16()?;
        let out = &port::parse_composer_json(content)?;
        wire::write_value(w, out, &S_PARSE_COMPOSER_JSON_OUT)?;
        Ok(())
    })
}

static S_PARSE_DENO_JSON_OUT: wire::Schema = wire::Schema::List(&wire::Schema::Str16);

/// `parseDenoJson` over the binary wire.
#[napi(js_name = "parseDenoJsonWire")]
pub fn parse_deno_json_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let content: String = r.string16()?;
        let out = &port::parse_deno_json(content)?;
        wire::write_value(w, out, &S_PARSE_DENO_JSON_OUT)?;
        Ok(())
    })
}

/// `parseGemfile` over the binary wire.
#[napi(js_name = "parseGemfileWire")]
pub fn parse_gemfile_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let content: String = r.string16()?;
        let out = &port::parse_gemfile(content)?;
        w.tag(1);
        w.count(out.len());
        for x0 in out.iter() {
            w.string16(x0);
        }
        Ok(())
    })
}

/// `parseCargoToml` over the binary wire.
#[napi(js_name = "parseCargoTomlWire")]
pub fn parse_cargo_toml_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let content: String = r.string16()?;
        let out = &port::parse_cargo_toml(content)?;
        w.tag(1);
        w.count(out.len());
        for x0 in out.iter() {
            w.string16(x0);
        }
        Ok(())
    })
}

/// `parseGoMod` over the binary wire.
#[napi(js_name = "parseGoModWire")]
pub fn parse_go_mod_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let content: String = r.string16()?;
        let out = &port::parse_go_mod(content)?;
        w.tag(1);
        w.count(out.len());
        for x0 in out.iter() {
            w.string16(x0);
        }
        Ok(())
    })
}

/// `parsePomXml` over the binary wire.
#[napi(js_name = "parsePomXmlWire")]
pub fn parse_pom_xml_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let content: String = r.string16()?;
        let out = &port::parse_pom_xml(content)?;
        w.tag(1);
        w.count(out.len());
        for x0 in out.iter() {
            w.string16(x0);
        }
        Ok(())
    })
}

/// `parseGradle` over the binary wire.
#[napi(js_name = "parseGradleWire")]
pub fn parse_gradle_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let content: String = r.string16()?;
        let out = &port::parse_gradle(content)?;
        w.tag(1);
        w.count(out.len());
        for x0 in out.iter() {
            w.string16(x0);
        }
        Ok(())
    })
}

/// `parsePubspec` over the binary wire.
#[napi(js_name = "parsePubspecWire")]
pub fn parse_pubspec_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let content: String = r.string16()?;
        let out = &port::parse_pubspec(content)?;
        w.tag(1);
        w.count(out.len());
        for x0 in out.iter() {
            w.string16(x0);
        }
        Ok(())
    })
}

/// `parseNotebookDependencies` over the binary wire.
#[napi(js_name = "parseNotebookDependenciesWire")]
pub fn parse_notebook_dependencies_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let cells: Vec<String> = r.list(|r| r.string16())?;
        let out = &port::parse_notebook_dependencies(cells)?;
        w.tag(1);
        w.count(out.len());
        for x0 in out.iter() {
            w.string16(x0);
        }
        Ok(())
    })
}

/// `parseRequirementsTxt` over the binary wire.
#[napi(js_name = "parseRequirementsTxtWire")]
pub fn parse_requirements_txt_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let content: String = r.string16()?;
        let out = &port::parse_requirements_txt(content)?;
        w.tag(1);
        w.count(out.len());
        for x0 in out.iter() {
            w.string16(x0);
        }
        Ok(())
    })
}

/// `parsePyproject` over the binary wire.
#[napi(js_name = "parsePyprojectWire")]
pub fn parse_pyproject_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let content: String = r.string16()?;
        let out = &port::parse_pyproject(content)?;
        w.tag(1);
        w.count(out.len());
        for x0 in out.iter() {
            w.string16(x0);
        }
        Ok(())
    })
}
