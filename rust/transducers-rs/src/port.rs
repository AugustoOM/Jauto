//! The Rust port of `packages/core/src/transducers.ts`.
//!
//! Replace each `unimplemented!` with the port of the source function. Return `Err` where
//! the source throws or raises: the caller gets an error there too. After changing a
//! signature, run `rust-anything refresh` to regenerate the bindings. `rust-anything diff` checks
//! behavior against what the source recorded.

#![forbid(unsafe_code)]

#[path = "transducers.rs"]
mod transducers;

/// Port of `runTransducer` (`packages/core/src/transducers.ts:51`).
pub fn run_transducer(
    machine: serde_json::Value,
    input: String,
) -> Result<serde_json::Value, String> {
    let machine = serde_json::from_value(machine).map_err(|e| format!("TypeError: {e}"))?;
    serde_json::to_value(transducers::run_transducer(&machine, &input)?).map_err(|e| e.to_string())
}
