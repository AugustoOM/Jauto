//! The Rust port of `packages/core/src/migration-ids.ts`.
//!
//! Replace each `unimplemented!` with the port of the source function. Return `Err` where
//! the source throws or raises: the caller gets an error there too. After changing a
//! signature, run `rust-anything refresh` to regenerate the bindings. `rust-anything diff` checks
//! behavior against what the source recorded.

#![forbid(unsafe_code)]

#[path = "ids.rs"]
mod ids;

/// Port of `replayIds` (`packages/core/src/migration-ids.ts:7`).
pub fn replay_ids(actions: Vec<serde_json::Value>) -> Result<Vec<Option<String>>, String> {
    let actions: Vec<ids::IdAction> = serde_json::from_value(serde_json::Value::Array(actions))
        .map_err(|error| format!("TypeError: {error}"))?;
    ids::replay_ids(&actions).map_err(|error| error.to_string())
}
