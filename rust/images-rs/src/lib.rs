//! JS bindings for `scripts/images/`: generated from the signatures in `port.rs` by rust-anything.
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

/// `esc`.
#[napi(js_name = "esc")]
pub fn esc(s: String) -> napi::Result<String> {
    run(move || {
        let s = crate::js::from_json(&s)?;
        let out = port::esc(s)?;
        crate::js::to_json(&out)
    })
}

/// `text`.
#[napi(js_name = "text")]
pub fn text(x: String, y: String, content: String, o: String) -> napi::Result<String> {
    run(move || {
        let x = crate::js::from_json(&x)?;
        let y = crate::js::from_json(&y)?;
        let content = crate::js::from_json(&content)?;
        let o = crate::js::from_json(&o)?;
        let out = port::text(x, y, content, o)?;
        crate::js::to_json(&out)
    })
}

/// `rect`.
#[napi(js_name = "rect")]
pub fn rect(
    x: String,
    y: String,
    width: String,
    height: String,
    o: String,
) -> napi::Result<String> {
    run(move || {
        let x = crate::js::from_json(&x)?;
        let y = crate::js::from_json(&y)?;
        let width = crate::js::from_json(&width)?;
        let height = crate::js::from_json(&height)?;
        let o = crate::js::from_json(&o)?;
        let out = port::rect(x, y, width, height, o)?;
        crate::js::to_json(&out)
    })
}

/// `line`.
#[napi(js_name = "line")]
pub fn line(
    x1: String,
    y1: String,
    x2: String,
    y2: String,
    stroke: String,
    sw: String,
    extra: String,
) -> napi::Result<String> {
    run(move || {
        let x1 = crate::js::from_json(&x1)?;
        let y1 = crate::js::from_json(&y1)?;
        let x2 = crate::js::from_json(&x2)?;
        let y2 = crate::js::from_json(&y2)?;
        let stroke = crate::js::from_json(&stroke)?;
        let sw = crate::js::from_json(&sw)?;
        let extra = crate::js::from_json(&extra)?;
        let out = port::line(x1, y1, x2, y2, stroke, sw, extra)?;
        crate::js::to_json(&out)
    })
}

/// `hbar`.
#[napi(js_name = "hbar")]
pub fn hbar(
    x: String,
    y: String,
    width: String,
    height: String,
    fill: String,
    radius: String,
) -> napi::Result<String> {
    run(move || {
        let x = crate::js::from_json(&x)?;
        let y = crate::js::from_json(&y)?;
        let width = crate::js::from_json(&width)?;
        let height = crate::js::from_json(&height)?;
        let fill = crate::js::from_json(&fill)?;
        let radius = crate::js::from_json(&radius)?;
        let out = port::hbar(x, y, width, height, fill, radius)?;
        crate::js::to_json(&out)
    })
}

/// `textWidth`.
#[napi(js_name = "textWidth")]
pub fn text_width(str: String, size: String, arg2: String) -> napi::Result<String> {
    run(move || {
        let str = crate::js::from_json(&str)?;
        let size = crate::js::from_json(&size)?;
        let arg2 = crate::js::from_json(&arg2)?;
        let out = port::text_width(str, size, arg2)?;
        crate::js::to_json(&out)
    })
}

/// `svgDoc`.
#[napi(js_name = "svgDoc")]
pub fn svg_doc(arg0: String) -> napi::Result<String> {
    run(move || {
        let arg0 = crate::js::from_json(&arg0)?;
        let out = port::svg_doc(arg0)?;
        crate::js::to_json(&out)
    })
}

/// `glowFilter`.
#[napi(js_name = "glowFilter")]
pub fn glow_filter(id: String, blur: String, opacity: String) -> napi::Result<String> {
    run(move || {
        let id = crate::js::from_json(&id)?;
        let blur = crate::js::from_json(&blur)?;
        let opacity = crate::js::from_json(&opacity)?;
        let out = port::glow_filter(id, blur, opacity)?;
        crate::js::to_json(&out)
    })
}

/// `architectureSvg`.
#[napi(js_name = "architectureSvg")]
pub fn architecture_svg(stats: String) -> napi::Result<String> {
    run(move || {
        let stats = crate::js::from_json(&stats)?;
        let out = port::architecture_svg(stats)?;
        crate::js::to_json(&out)
    })
}

/// `cliSvg`.
#[napi(js_name = "cliSvg")]
pub fn cli_svg(stats: String) -> napi::Result<String> {
    run(move || {
        let stats = crate::js::from_json(&stats)?;
        let out = port::cli_svg(stats)?;
        crate::js::to_json(&out)
    })
}

/// `coverageSvg`.
#[napi(js_name = "coverageSvg")]
pub fn coverage_svg(stats: String) -> napi::Result<String> {
    run(move || {
        let stats = crate::js::from_json(&stats)?;
        let out = port::coverage_svg(stats)?;
        crate::js::to_json(&out)
    })
}

/// `topEcosystems`.
#[napi(js_name = "topEcosystems")]
pub fn top_ecosystems(stats: String, n: String) -> napi::Result<String> {
    run(move || {
        let stats = crate::js::from_json(&stats)?;
        let n = crate::js::from_json(&n)?;
        let out = port::top_ecosystems(stats, n)?;
        crate::js::to_json(&out)
    })
}

/// `heroSvg`.
#[napi(js_name = "heroSvg")]
pub fn hero_svg(stats: String) -> napi::Result<String> {
    run(move || {
        let stats = crate::js::from_json(&stats)?;
        let out = port::hero_svg(stats)?;
        crate::js::to_json(&out)
    })
}

/// `verdict`.
#[napi(js_name = "verdict")]
pub fn verdict(m: String) -> napi::Result<String> {
    run(move || {
        let m = crate::js::from_json(&m)?;
        let out = port::verdict(m)?;
        crate::js::to_json(&out)
    })
}

/// `performanceSvg`.
#[napi(js_name = "performanceSvg")]
pub fn performance_svg(metrics: String) -> napi::Result<String> {
    run(move || {
        let metrics = crate::js::from_json(&metrics)?;
        let out = port::performance_svg(metrics)?;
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

static S_ESC_0: wire::Schema = wire::Schema::Dyn;
static S_ESC_OUT: wire::Schema = wire::Schema::Dyn;

/// `esc` over the binary wire.
#[napi(js_name = "escWire")]
pub fn esc_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let s: serde_json::Value = wire::read_value(r, &S_ESC_0)?;
        let out = &port::esc(s)?;
        wire::write_value(w, out, &S_ESC_OUT)?;
        Ok(())
    })
}

static S_TEXT_0: wire::Schema = wire::Schema::Dyn;
static S_TEXT_1: wire::Schema = wire::Schema::Dyn;
static S_TEXT_2: wire::Schema = wire::Schema::Dyn;
static S_TEXT_3: wire::Schema = wire::Schema::Dyn;
static S_TEXT_OUT: wire::Schema = wire::Schema::Dyn;

/// `text` over the binary wire.
#[napi(js_name = "textWire")]
pub fn text_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let x: serde_json::Value = wire::read_value(r, &S_TEXT_0)?;
        let y: serde_json::Value = wire::read_value(r, &S_TEXT_1)?;
        let content: serde_json::Value = wire::read_value(r, &S_TEXT_2)?;
        let o: serde_json::Value = wire::read_value(r, &S_TEXT_3)?;
        let out = &port::text(x, y, content, o)?;
        wire::write_value(w, out, &S_TEXT_OUT)?;
        Ok(())
    })
}

static S_RECT_0: wire::Schema = wire::Schema::Dyn;
static S_RECT_1: wire::Schema = wire::Schema::Dyn;
static S_RECT_2: wire::Schema = wire::Schema::Dyn;
static S_RECT_3: wire::Schema = wire::Schema::Dyn;
static S_RECT_4: wire::Schema = wire::Schema::Dyn;
static S_RECT_OUT: wire::Schema = wire::Schema::Dyn;

/// `rect` over the binary wire.
#[napi(js_name = "rectWire")]
pub fn rect_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let x: serde_json::Value = wire::read_value(r, &S_RECT_0)?;
        let y: serde_json::Value = wire::read_value(r, &S_RECT_1)?;
        let width: serde_json::Value = wire::read_value(r, &S_RECT_2)?;
        let height: serde_json::Value = wire::read_value(r, &S_RECT_3)?;
        let o: serde_json::Value = wire::read_value(r, &S_RECT_4)?;
        let out = &port::rect(x, y, width, height, o)?;
        wire::write_value(w, out, &S_RECT_OUT)?;
        Ok(())
    })
}

static S_LINE_0: wire::Schema = wire::Schema::Dyn;
static S_LINE_1: wire::Schema = wire::Schema::Dyn;
static S_LINE_2: wire::Schema = wire::Schema::Dyn;
static S_LINE_3: wire::Schema = wire::Schema::Dyn;
static S_LINE_4: wire::Schema = wire::Schema::Dyn;
static S_LINE_5: wire::Schema = wire::Schema::Dyn;
static S_LINE_6: wire::Schema = wire::Schema::Dyn;
static S_LINE_OUT: wire::Schema = wire::Schema::Dyn;

/// `line` over the binary wire.
#[napi(js_name = "lineWire")]
pub fn line_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let x1: serde_json::Value = wire::read_value(r, &S_LINE_0)?;
        let y1: serde_json::Value = wire::read_value(r, &S_LINE_1)?;
        let x2: serde_json::Value = wire::read_value(r, &S_LINE_2)?;
        let y2: serde_json::Value = wire::read_value(r, &S_LINE_3)?;
        let stroke: serde_json::Value = wire::read_value(r, &S_LINE_4)?;
        let sw: serde_json::Value = wire::read_value(r, &S_LINE_5)?;
        let extra: serde_json::Value = wire::read_value(r, &S_LINE_6)?;
        let out = &port::line(x1, y1, x2, y2, stroke, sw, extra)?;
        wire::write_value(w, out, &S_LINE_OUT)?;
        Ok(())
    })
}

static S_HBAR_0: wire::Schema = wire::Schema::Dyn;
static S_HBAR_1: wire::Schema = wire::Schema::Dyn;
static S_HBAR_2: wire::Schema = wire::Schema::Dyn;
static S_HBAR_3: wire::Schema = wire::Schema::Dyn;
static S_HBAR_4: wire::Schema = wire::Schema::Dyn;
static S_HBAR_5: wire::Schema = wire::Schema::Dyn;
static S_HBAR_OUT: wire::Schema = wire::Schema::Dyn;

/// `hbar` over the binary wire.
#[napi(js_name = "hbarWire")]
pub fn hbar_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let x: serde_json::Value = wire::read_value(r, &S_HBAR_0)?;
        let y: serde_json::Value = wire::read_value(r, &S_HBAR_1)?;
        let width: serde_json::Value = wire::read_value(r, &S_HBAR_2)?;
        let height: serde_json::Value = wire::read_value(r, &S_HBAR_3)?;
        let fill: serde_json::Value = wire::read_value(r, &S_HBAR_4)?;
        let radius: serde_json::Value = wire::read_value(r, &S_HBAR_5)?;
        let out = &port::hbar(x, y, width, height, fill, radius)?;
        wire::write_value(w, out, &S_HBAR_OUT)?;
        Ok(())
    })
}

static S_TEXT_WIDTH_0: wire::Schema = wire::Schema::Dyn;
static S_TEXT_WIDTH_1: wire::Schema = wire::Schema::Dyn;
static S_TEXT_WIDTH_2: wire::Schema = wire::Schema::Dyn;
static S_TEXT_WIDTH_OUT: wire::Schema = wire::Schema::Dyn;

/// `textWidth` over the binary wire.
#[napi(js_name = "textWidthWire")]
pub fn text_width_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let str: serde_json::Value = wire::read_value(r, &S_TEXT_WIDTH_0)?;
        let size: serde_json::Value = wire::read_value(r, &S_TEXT_WIDTH_1)?;
        let arg2: serde_json::Value = wire::read_value(r, &S_TEXT_WIDTH_2)?;
        let out = &port::text_width(str, size, arg2)?;
        wire::write_value(w, out, &S_TEXT_WIDTH_OUT)?;
        Ok(())
    })
}

static S_SVG_DOC_0: wire::Schema = wire::Schema::Dyn;
static S_SVG_DOC_OUT: wire::Schema = wire::Schema::Dyn;

/// `svgDoc` over the binary wire.
#[napi(js_name = "svgDocWire")]
pub fn svg_doc_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let arg0: serde_json::Value = wire::read_value(r, &S_SVG_DOC_0)?;
        let out = &port::svg_doc(arg0)?;
        wire::write_value(w, out, &S_SVG_DOC_OUT)?;
        Ok(())
    })
}

static S_GLOW_FILTER_0: wire::Schema = wire::Schema::Dyn;
static S_GLOW_FILTER_1: wire::Schema = wire::Schema::Dyn;
static S_GLOW_FILTER_2: wire::Schema = wire::Schema::Dyn;
static S_GLOW_FILTER_OUT: wire::Schema = wire::Schema::Dyn;

/// `glowFilter` over the binary wire.
#[napi(js_name = "glowFilterWire")]
pub fn glow_filter_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let id: serde_json::Value = wire::read_value(r, &S_GLOW_FILTER_0)?;
        let blur: serde_json::Value = wire::read_value(r, &S_GLOW_FILTER_1)?;
        let opacity: serde_json::Value = wire::read_value(r, &S_GLOW_FILTER_2)?;
        let out = &port::glow_filter(id, blur, opacity)?;
        wire::write_value(w, out, &S_GLOW_FILTER_OUT)?;
        Ok(())
    })
}

static S_ARCHITECTURE_SVG_0: wire::Schema = wire::Schema::Dyn;
static S_ARCHITECTURE_SVG_OUT: wire::Schema = wire::Schema::Dyn;

/// `architectureSvg` over the binary wire.
#[napi(js_name = "architectureSvgWire")]
pub fn architecture_svg_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let stats: serde_json::Value = wire::read_value(r, &S_ARCHITECTURE_SVG_0)?;
        let out = &port::architecture_svg(stats)?;
        wire::write_value(w, out, &S_ARCHITECTURE_SVG_OUT)?;
        Ok(())
    })
}

static S_CLI_SVG_0: wire::Schema = wire::Schema::Dyn;
static S_CLI_SVG_OUT: wire::Schema = wire::Schema::Dyn;

/// `cliSvg` over the binary wire.
#[napi(js_name = "cliSvgWire")]
pub fn cli_svg_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let stats: serde_json::Value = wire::read_value(r, &S_CLI_SVG_0)?;
        let out = &port::cli_svg(stats)?;
        wire::write_value(w, out, &S_CLI_SVG_OUT)?;
        Ok(())
    })
}

static S_COVERAGE_SVG_0: wire::Schema = wire::Schema::Dyn;
static S_COVERAGE_SVG_OUT: wire::Schema = wire::Schema::Dyn;

/// `coverageSvg` over the binary wire.
#[napi(js_name = "coverageSvgWire")]
pub fn coverage_svg_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let stats: serde_json::Value = wire::read_value(r, &S_COVERAGE_SVG_0)?;
        let out = &port::coverage_svg(stats)?;
        wire::write_value(w, out, &S_COVERAGE_SVG_OUT)?;
        Ok(())
    })
}

static S_TOP_ECOSYSTEMS_0: wire::Schema = wire::Schema::Dyn;
static S_TOP_ECOSYSTEMS_1: wire::Schema = wire::Schema::Dyn;
static S_TOP_ECOSYSTEMS_OUT: wire::Schema = wire::Schema::Dyn;

/// `topEcosystems` over the binary wire.
#[napi(js_name = "topEcosystemsWire")]
pub fn top_ecosystems_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let stats: serde_json::Value = wire::read_value(r, &S_TOP_ECOSYSTEMS_0)?;
        let n: serde_json::Value = wire::read_value(r, &S_TOP_ECOSYSTEMS_1)?;
        let out = &port::top_ecosystems(stats, n)?;
        wire::write_value(w, out, &S_TOP_ECOSYSTEMS_OUT)?;
        Ok(())
    })
}

static S_HERO_SVG_0: wire::Schema = wire::Schema::Dyn;
static S_HERO_SVG_OUT: wire::Schema = wire::Schema::Dyn;

/// `heroSvg` over the binary wire.
#[napi(js_name = "heroSvgWire")]
pub fn hero_svg_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let stats: serde_json::Value = wire::read_value(r, &S_HERO_SVG_0)?;
        let out = &port::hero_svg(stats)?;
        wire::write_value(w, out, &S_HERO_SVG_OUT)?;
        Ok(())
    })
}

static S_VERDICT_0: wire::Schema = wire::Schema::Dyn;
static S_VERDICT_OUT: wire::Schema = wire::Schema::Dyn;

/// `verdict` over the binary wire.
#[napi(js_name = "verdictWire")]
pub fn verdict_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let m: serde_json::Value = wire::read_value(r, &S_VERDICT_0)?;
        let out = &port::verdict(m)?;
        wire::write_value(w, out, &S_VERDICT_OUT)?;
        Ok(())
    })
}

static S_PERFORMANCE_SVG_0: wire::Schema = wire::Schema::Dyn;
static S_PERFORMANCE_SVG_OUT: wire::Schema = wire::Schema::Dyn;

/// `performanceSvg` over the binary wire.
#[napi(js_name = "performanceSvgWire")]
pub fn performance_svg_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let metrics: serde_json::Value = wire::read_value(r, &S_PERFORMANCE_SVG_0)?;
        let out = &port::performance_svg(metrics)?;
        wire::write_value(w, out, &S_PERFORMANCE_SVG_OUT)?;
        Ok(())
    })
}
