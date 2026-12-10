//! JS bindings for `packages/core/src/migration-graph.ts`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

use napi_derive::napi;

pub mod js;
pub mod port;
pub mod wire;

#[allow(unused_imports)]
use serde_json::Value;

/// mimalloc: faster than the system allocator per call, and batches on all cores do not
/// serialize on it.
#[cfg(feature = "global-allocator")]
#[global_allocator]
static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;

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

/// `editGraph`.
#[napi(js_name = "editGraph")]
pub fn edit_graph(automaton: String, action: String) -> napi::Result<String> {
    crate::run(move || {
        let automaton = crate::js::from_json(&automaton)?;
        let action = crate::js::from_json(&action)?;
        let out = port::edit_graph(automaton, action)?;
        crate::js::to_json(&out)
    })
}

/// `inspectGraph`.
#[napi(js_name = "inspectGraph")]
pub fn inspect_graph(automaton: String, state_id: String) -> napi::Result<String> {
    crate::run(move || {
        let automaton = crate::js::from_json(&automaton)?;
        let out = port::inspect_graph(automaton, state_id)?;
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

static S_EDIT_GRAPH_0: wire::Schema = wire::Schema::Dyn;
static S_EDIT_GRAPH_1: wire::Schema = wire::Schema::Dyn;
static S_EDIT_GRAPH_OUT: wire::Schema = wire::Schema::Dyn;

/// `editGraph` over the binary wire.
#[napi(js_name = "editGraphWire")]
pub fn edit_graph_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let automaton: serde_json::Value = wire::read_value(r, &S_EDIT_GRAPH_0)?;
        let action: serde_json::Value = wire::read_value(r, &S_EDIT_GRAPH_1)?;
        let out = &port::edit_graph(automaton, action)?;
        wire::write_value(w, out, &S_EDIT_GRAPH_OUT)?;
        Ok(())
    })
}

static S_INSPECT_GRAPH_0: wire::Schema = wire::Schema::Dyn;
static S_INSPECT_GRAPH_OUT: wire::Schema = wire::Schema::Obj(&[
    (
        "state",
        wire::Schema::OptJs(&wire::Schema::Obj(&[
            ("id", wire::Schema::Str16),
            ("name", wire::Schema::Str16),
            ("x", wire::Schema::Num),
            ("y", wire::Schema::Num),
            ("isInitial", wire::Schema::Bool),
            ("isFinal", wire::Schema::Bool),
            ("label", wire::Schema::OptJs(&wire::Schema::Str16)),
        ])),
    ),
    (
        "foundState",
        wire::Schema::OptJs(&wire::Schema::Obj(&[
            ("id", wire::Schema::Str16),
            ("name", wire::Schema::Str16),
            ("x", wire::Schema::Num),
            ("y", wire::Schema::Num),
            ("isInitial", wire::Schema::Bool),
            ("isFinal", wire::Schema::Bool),
            ("label", wire::Schema::OptJs(&wire::Schema::Str16)),
        ])),
    ),
    ("outgoing", wire::Schema::List(&wire::Schema::Dyn)),
    ("incoming", wire::Schema::List(&wire::Schema::Dyn)),
    ("alphabet", wire::Schema::List(&wire::Schema::Str16)),
    ("inputAlphabet", wire::Schema::List(&wire::Schema::Str16)),
    (
        "stackAlphabet",
        wire::Schema::OptJs(&wire::Schema::List(&wire::Schema::Str16)),
    ),
    (
        "tapeAlphabet",
        wire::Schema::OptJs(&wire::Schema::List(&wire::Schema::Str16)),
    ),
    ("hasInitialState", wire::Schema::Bool),
    (
        "initialState",
        wire::Schema::OptJs(&wire::Schema::Obj(&[
            ("id", wire::Schema::Str16),
            ("name", wire::Schema::Str16),
            ("x", wire::Schema::Num),
            ("y", wire::Schema::Num),
            ("isInitial", wire::Schema::Bool),
            ("isFinal", wire::Schema::Bool),
            ("label", wire::Schema::OptJs(&wire::Schema::Str16)),
        ])),
    ),
    ("deterministic", wire::Schema::Bool),
    ("complete", wire::Schema::Bool),
    ("unreachable", wire::Schema::Bool),
    (
        "structure",
        wire::Schema::List(&wire::Schema::Obj(&[
            ("level", wire::Schema::Str16),
            ("message", wire::Schema::Str16),
            ("stateId", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("transitionId", wire::Schema::OptJs(&wire::Schema::Str16)),
        ])),
    ),
    (
        "diagnostics",
        wire::Schema::List(&wire::Schema::Obj(&[
            ("level", wire::Schema::Str16),
            ("message", wire::Schema::Str16),
            ("stateId", wire::Schema::OptJs(&wire::Schema::Str16)),
            ("transitionId", wire::Schema::OptJs(&wire::Schema::Str16)),
        ])),
    ),
]);

/// `inspectGraph` over the binary wire.
#[napi(js_name = "inspectGraphWire")]
pub fn inspect_graph_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let automaton: serde_json::Value = wire::read_value(r, &S_INSPECT_GRAPH_0)?;
        let state_id: String = r.string16()?;
        let out = &port::inspect_graph(automaton, state_id)?;
        wire::write_value(w, out, &S_INSPECT_GRAPH_OUT)?;
        Ok(())
    })
}
