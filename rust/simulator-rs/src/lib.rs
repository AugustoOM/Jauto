//! JS bindings for `packages/simulator/src/migration-runners.ts`: generated from the signatures in `port.rs` by rust-anything.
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

/// `replayDFA`.
#[napi(js_name = "replayDFA")]
pub fn replay_dfa(automaton: String, input: String, actions: String) -> napi::Result<String> {
    crate::run(move || {
        let automaton = crate::js::from_json(&automaton)?;
        let actions = crate::js::from_json(&actions)?;
        let out = port::replay_dfa(automaton, input, actions)?;
        crate::js::to_json(&out)
    })
}

/// `replayNFA`.
#[napi(js_name = "replayNFA")]
pub fn replay_nfa(automaton: String, input: String, actions: String) -> napi::Result<String> {
    crate::run(move || {
        let automaton = crate::js::from_json(&automaton)?;
        let actions = crate::js::from_json(&actions)?;
        let out = port::replay_nfa(automaton, input, actions)?;
        crate::js::to_json(&out)
    })
}

/// `replayPDA`.
#[napi(js_name = "replayPDA")]
pub fn replay_pda(automaton: String, input: String, actions: String) -> napi::Result<String> {
    crate::run(move || {
        let automaton = crate::js::from_json(&automaton)?;
        let actions = crate::js::from_json(&actions)?;
        let out = port::replay_pda(automaton, input, actions)?;
        crate::js::to_json(&out)
    })
}

/// `replayTM`.
#[napi(js_name = "replayTM")]
pub fn replay_tm(
    automaton: String,
    input: String,
    actions: String,
    options: String,
) -> napi::Result<String> {
    crate::run(move || {
        let automaton = crate::js::from_json(&automaton)?;
        let actions = crate::js::from_json(&actions)?;
        let options = crate::js::from_json(&options)?;
        let out = port::replay_tm(automaton, input, actions, options)?;
        crate::js::to_json(&out)
    })
}

/// `runBlocks`.
#[napi(js_name = "runBlocks")]
pub fn run_blocks(machine: String, input: String, max_steps: Option<f64>) -> napi::Result<String> {
    crate::run(move || {
        let machine = crate::js::from_json(&machine)?;
        let out = port::run_blocks(machine, input, max_steps)?;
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

static S_REPLAY_DFA_0: wire::Schema = wire::Schema::Dyn;
static S_REPLAY_DFA_2: wire::Schema = wire::Schema::List(&wire::Schema::Dyn);
static S_REPLAY_DFA_OUT: wire::Schema = wire::Schema::List(&wire::Schema::Obj(&[
    (
        "currentStep",
        wire::Schema::Obj(&[
            ("config", wire::Schema::Dyn),
            ("configurations", wire::Schema::List(&wire::Schema::Dyn)),
            ("transitionIds", wire::Schema::List(&wire::Schema::Str16)),
            (
                "acceptingPath",
                wire::Schema::OptJs(&wire::Schema::List(&wire::Schema::Str16)),
            ),
            ("status", wire::Schema::Str16),
            ("stepIndex", wire::Schema::Num),
        ]),
    ),
    (
        "runResult",
        wire::Schema::OptJs(&wire::Schema::Obj(&[
            ("accepted", wire::Schema::Bool),
            ("outcome", wire::Schema::Dyn),
            ("incompleteReason", wire::Schema::Dyn),
            ("steps", wire::Schema::List(&wire::Schema::Dyn)),
            ("finalConfig", wire::Schema::Dyn),
        ])),
    ),
    ("isHalted", wire::Schema::Bool),
    ("isAccepted", wire::Schema::Bool),
]));

/// `replayDFA` over the binary wire.
#[napi(js_name = "replayDFAWire")]
pub fn replay_dfa_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let automaton: serde_json::Value = wire::read_value(r, &S_REPLAY_DFA_0)?;
        let input: String = r.string16()?;
        let actions: Vec<serde_json::Value> =
            r.list(|r| wire::read_value(r, S_REPLAY_DFA_2.inner()))?;
        let out = &port::replay_dfa(automaton, input, actions)?;
        w.tag(1);
        w.count(out.len());
        for x0 in out.iter() {
            wire::write_value(w, x0, S_REPLAY_DFA_OUT.inner())?;
        }
        Ok(())
    })
}

static S_REPLAY_NFA_0: wire::Schema = wire::Schema::Dyn;
static S_REPLAY_NFA_2: wire::Schema = wire::Schema::List(&wire::Schema::Dyn);
static S_REPLAY_NFA_OUT: wire::Schema = wire::Schema::List(&wire::Schema::Obj(&[
    (
        "currentStep",
        wire::Schema::Obj(&[
            ("config", wire::Schema::Dyn),
            ("configurations", wire::Schema::List(&wire::Schema::Dyn)),
            ("transitionIds", wire::Schema::List(&wire::Schema::Str16)),
            (
                "acceptingPath",
                wire::Schema::OptJs(&wire::Schema::List(&wire::Schema::Str16)),
            ),
            ("status", wire::Schema::Str16),
            ("stepIndex", wire::Schema::Num),
        ]),
    ),
    (
        "runResult",
        wire::Schema::OptJs(&wire::Schema::Obj(&[
            ("accepted", wire::Schema::Bool),
            ("outcome", wire::Schema::Dyn),
            ("incompleteReason", wire::Schema::Dyn),
            ("steps", wire::Schema::List(&wire::Schema::Dyn)),
            ("finalConfig", wire::Schema::Dyn),
        ])),
    ),
    ("isHalted", wire::Schema::Bool),
    ("isAccepted", wire::Schema::Bool),
]));

/// `replayNFA` over the binary wire.
#[napi(js_name = "replayNFAWire")]
pub fn replay_nfa_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let automaton: serde_json::Value = wire::read_value(r, &S_REPLAY_NFA_0)?;
        let input: String = r.string16()?;
        let actions: Vec<serde_json::Value> =
            r.list(|r| wire::read_value(r, S_REPLAY_NFA_2.inner()))?;
        let out = &port::replay_nfa(automaton, input, actions)?;
        w.tag(1);
        w.count(out.len());
        for x0 in out.iter() {
            wire::write_value(w, x0, S_REPLAY_NFA_OUT.inner())?;
        }
        Ok(())
    })
}

static S_REPLAY_PDA_0: wire::Schema = wire::Schema::Dyn;
static S_REPLAY_PDA_2: wire::Schema = wire::Schema::List(&wire::Schema::Dyn);
static S_REPLAY_PDA_OUT: wire::Schema = wire::Schema::List(&wire::Schema::Obj(&[
    (
        "currentStep",
        wire::Schema::Obj(&[
            ("config", wire::Schema::Dyn),
            ("configurations", wire::Schema::List(&wire::Schema::Dyn)),
            ("transitionIds", wire::Schema::List(&wire::Schema::Str16)),
            (
                "acceptingPath",
                wire::Schema::OptJs(&wire::Schema::List(&wire::Schema::Str16)),
            ),
            ("status", wire::Schema::Str16),
            ("stepIndex", wire::Schema::Num),
        ]),
    ),
    (
        "runResult",
        wire::Schema::OptJs(&wire::Schema::Obj(&[
            ("accepted", wire::Schema::Bool),
            ("outcome", wire::Schema::Dyn),
            ("incompleteReason", wire::Schema::Dyn),
            ("steps", wire::Schema::List(&wire::Schema::Dyn)),
            ("finalConfig", wire::Schema::Dyn),
        ])),
    ),
    ("isHalted", wire::Schema::Bool),
    ("isAccepted", wire::Schema::Bool),
]));

/// `replayPDA` over the binary wire.
#[napi(js_name = "replayPDAWire")]
pub fn replay_pda_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let automaton: serde_json::Value = wire::read_value(r, &S_REPLAY_PDA_0)?;
        let input: String = r.string16()?;
        let actions: Vec<serde_json::Value> =
            r.list(|r| wire::read_value(r, S_REPLAY_PDA_2.inner()))?;
        let out = &port::replay_pda(automaton, input, actions)?;
        w.tag(1);
        w.count(out.len());
        for x0 in out.iter() {
            wire::write_value(w, x0, S_REPLAY_PDA_OUT.inner())?;
        }
        Ok(())
    })
}

static S_REPLAY_TM_0: wire::Schema = wire::Schema::Dyn;
static S_REPLAY_TM_2: wire::Schema = wire::Schema::List(&wire::Schema::Dyn);
static S_REPLAY_TM_OUT: wire::Schema = wire::Schema::List(&wire::Schema::Obj(&[
    (
        "currentStep",
        wire::Schema::Obj(&[
            ("config", wire::Schema::Dyn),
            ("configurations", wire::Schema::List(&wire::Schema::Dyn)),
            ("transitionIds", wire::Schema::List(&wire::Schema::Str16)),
            (
                "acceptingPath",
                wire::Schema::OptJs(&wire::Schema::List(&wire::Schema::Str16)),
            ),
            ("status", wire::Schema::Str16),
            ("stepIndex", wire::Schema::Num),
        ]),
    ),
    (
        "runResult",
        wire::Schema::OptJs(&wire::Schema::Obj(&[
            ("accepted", wire::Schema::Bool),
            ("outcome", wire::Schema::Dyn),
            ("incompleteReason", wire::Schema::Dyn),
            ("steps", wire::Schema::List(&wire::Schema::Dyn)),
            ("finalConfig", wire::Schema::Dyn),
        ])),
    ),
    ("isHalted", wire::Schema::Bool),
    ("isAccepted", wire::Schema::Bool),
]));

/// `replayTM` over the binary wire.
#[napi(js_name = "replayTMWire")]
pub fn replay_tm_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let automaton: serde_json::Value = wire::read_value(r, &S_REPLAY_TM_0)?;
        let input: String = r.string16()?;
        let actions: Vec<serde_json::Value> =
            r.list(|r| wire::read_value(r, S_REPLAY_TM_2.inner()))?;
        let options: Option<serde_json::Value> = wire::read_dyn_opt(r)?;
        let out = &port::replay_tm(automaton, input, actions, options)?;
        w.tag(1);
        w.count(out.len());
        for x0 in out.iter() {
            wire::write_value(w, x0, S_REPLAY_TM_OUT.inner())?;
        }
        Ok(())
    })
}

static S_RUN_BLOCKS_0: wire::Schema = wire::Schema::Dyn;
static S_RUN_BLOCKS_OUT: wire::Schema = wire::Schema::Obj(&[
    ("outcome", wire::Schema::Str16),
    ("tape", wire::Schema::Str16),
    ("headPosition", wire::Schema::Num),
    ("steps", wire::Schema::Num),
]);

/// `runBlocks` over the binary wire.
#[napi(js_name = "runBlocksWire")]
pub fn run_blocks_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let machine: serde_json::Value = wire::read_value(r, &S_RUN_BLOCKS_0)?;
        let input: String = r.string16()?;
        let max_steps: Option<f64> = r.opt_js(|r| r.f64())?;
        let out = &port::run_blocks(machine, input, max_steps)?;
        wire::write_value(w, out, &S_RUN_BLOCKS_OUT)?;
        Ok(())
    })
}
