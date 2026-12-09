//! The Rust port of `packages/core/src/types.ts`.
//!
//! Replace each `unimplemented!` with the port of the source function. Return `Err` where
//! the source throws or raises: the caller gets an error there too. After changing a
//! signature, run `rust-anything refresh` to regenerate the bindings. `rust-anything diff` checks
//! behavior against what the source recorded.

#![forbid(unsafe_code)]

#[path = "models.rs"]
mod models;

/// Port of `createEmptyAutomaton` (`packages/core/src/types.ts:75`).
pub fn create_empty_automaton(kind: String) -> Result<serde_json::Value, String> {
    let kind = match kind.as_str() {
        "fa" => models::AutomatonKind::Fa,
        "pda" => models::AutomatonKind::Pda,
        "turing" => models::AutomatonKind::Turing,
        _ => return Ok(crate::js::undefined()),
    };
    serde_json::to_value(models::create_empty_automaton(kind)).map_err(|error| error.to_string())
}
