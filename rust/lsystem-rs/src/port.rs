//! The Rust port of `packages/core/src/migration-l-system.ts`.
//!
//! Replace each `unimplemented!` with the port of the source function. Return `Err` where
//! the source throws or raises: the caller gets an error there too. After changing a
//! signature, run `rust-anything refresh` to regenerate the bindings. `rust-anything diff` checks
//! behavior against what the source recorded.

#![forbid(unsafe_code)]

#[path = "l_system.rs"]
mod l_system;

/// Port of `evaluateLSystem` (`packages/core/src/migration-l-system.ts:5`).
pub fn evaluate_l_system(request: serde_json::Value) -> Result<Vec<String>, String> {
    l_system::evaluate_l_system(request)
}
