//! The Rust port of `packages/core/src/grammar.ts`.
//!
//! Replace each `unimplemented!` with the port of the source function. Return `Err` where
//! the source throws or raises: the caller gets an error there too. After changing a
//! signature, run `rust-anything refresh` to regenerate the bindings. `rust-anything diff` checks
//! behavior against what the source recorded.

#![forbid(unsafe_code)]

#[path = "grammar.rs"]
mod grammar;
fn model(value: serde_json::Value) -> Result<grammar::Grammar, String> {
    serde_json::from_value(value).map_err(|e| format!("TypeError: {e}"))
}

/// Port of `classifyGrammar` (`packages/core/src/grammar.ts:17`).
pub fn classify_grammar(grammar: serde_json::Value) -> Result<String, String> {
    Ok(grammar::classify_grammar(&model(grammar)?).as_str().into())
}

/// Port of `recognizeContextFree` (`packages/core/src/grammar.ts:67`).
pub fn recognize_context_free(
    grammar: serde_json::Value,
    input: String,
    max_items: Option<f64>,
) -> Result<bool, String> {
    grammar::recognize_context_free(&model(grammar)?, &input, max_items.unwrap_or(100_000.0))
        .map_err(|e| e.to_string())
}

/// Port of `recognizeCYK` (`packages/core/src/grammar.ts:127`).
pub fn recognize_cyk(grammar: serde_json::Value, input: String) -> Result<bool, String> {
    grammar::recognize_cyk(&model(grammar)?, &input).map_err(|e| e.to_string())
}
