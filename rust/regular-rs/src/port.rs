//! The Rust port of `packages/core/src/migration-regular.ts`.
//!
//! Replace each `unimplemented!` with the port of the source function. Return `Err` where
//! the source throws or raises: the caller gets an error there too. After changing a
//! signature, run `rust-anything refresh` to regenerate the bindings. `rust-anything diff` checks
//! behavior against what the source recorded.

#![forbid(unsafe_code)]

#[path = "models.rs"]
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "Regular expressions use the FA subset of the shared models"
    )
)]
mod models;
#[path = "regular.rs"]
mod regular;

/// Port of `evaluateRegular` (`packages/core/src/migration-regular.ts:16`).
pub fn evaluate_regular(request: serde_json::Value) -> Result<serde_json::Value, String> {
    regular::evaluate_regular(request)
}
