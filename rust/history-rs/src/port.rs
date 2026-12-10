//! The Rust port of `packages/core/src/migration-history.ts`.
//!
//! Replace each `unimplemented!` with the port of the source function. Return `Err` where
//! the source throws or raises: the caller gets an error there too. After changing a
//! signature, run `rust-anything refresh` to regenerate the bindings. `rust-anything diff` checks
//! behavior against what the source recorded.

#![forbid(unsafe_code)]

#[path = "graph.rs"]
#[expect(
    dead_code,
    reason = "History uses graph mutations; graph queries are certified separately"
)]
mod graph;
#[path = "history.rs"]
mod history;
#[path = "models.rs"]
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "History uses the editor subset of the shared certified models"
    )
)]
mod models;

/// Port of `replayHistory` (`packages/core/src/migration-history.ts:73`).
pub fn replay_history(
    initial: serde_json::Value,
    actions: Vec<serde_json::Value>,
) -> Result<Vec<serde_json::Value>, String> {
    let initial: models::Automaton =
        serde_json::from_value(initial).map_err(|e| format!("TypeError: {e}"))?;
    let actions: Vec<history::HistoryAction> =
        serde_json::from_value(serde_json::Value::Array(actions))
            .map_err(|e| format!("TypeError: {e}"))?;
    history::replay_history(&initial, &actions)
        .map_err(|e| e.to_string())?
        .into_iter()
        .map(|frame| serde_json::to_value(frame).map_err(|e| e.to_string()))
        .collect()
}
