//! The Rust port of `packages/core/src/pumping-lemma.ts`.
//!
//! Replace each `unimplemented!` with the port of the source function. Return `Err` where
//! the source throws or raises: the caller gets an error there too. After changing a
//! signature, run `rust-anything refresh` to regenerate the bindings. `rust-anything diff` checks
//! behavior against what the source recorded.

#![forbid(unsafe_code)]

#[path = "pumping.rs"]
mod pumping;
fn model<T: serde::de::DeserializeOwned>(value: serde_json::Value) -> Result<T, String> {
    serde_json::from_value(value).map_err(|e| format!("TypeError: {e}"))
}

/// Port of `validateRegularPumping` (`packages/core/src/pumping-lemma.ts:14`).
pub fn validate_regular_pumping(
    word: String,
    pumping_length: f64,
    parts: serde_json::Value,
) -> Result<bool, String> {
    Ok(pumping::validate_regular_pumping(
        &word,
        pumping_length,
        &model(parts)?,
    ))
}

/// Port of `pumpRegular` (`packages/core/src/pumping-lemma.ts:28`).
pub fn pump_regular(parts: serde_json::Value, exponent: f64) -> Result<String, String> {
    pumping::pump_regular(&model(parts)?, exponent)
}

/// Port of `validateContextFreePumping` (`packages/core/src/pumping-lemma.ts:34`).
pub fn validate_context_free_pumping(
    word: String,
    pumping_length: f64,
    parts: serde_json::Value,
) -> Result<bool, String> {
    Ok(pumping::validate_context_free_pumping(
        &word,
        pumping_length,
        &model(parts)?,
    ))
}

/// Port of `pumpContextFree` (`packages/core/src/pumping-lemma.ts:48`).
pub fn pump_context_free(parts: serde_json::Value, exponent: f64) -> Result<String, String> {
    pumping::pump_context_free(&model(parts)?, exponent)
}
