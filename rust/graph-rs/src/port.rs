//! The Rust port of `packages/core/src/migration-graph.ts`.
//!
//! Replace each `unimplemented!` with the port of the source function. Return `Err` where
//! the source throws or raises: the caller gets an error there too. After changing a
//! signature, run `rust-anything refresh` to regenerate the bindings. `rust-anything diff` checks
//! behavior against what the source recorded.

#![forbid(unsafe_code)]

#[path = "alphabets.rs"]
mod alphabets;
#[path = "graph.rs"]
mod graph;
#[path = "inspection.rs"]
mod inspection;
#[path = "models.rs"]
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "The editor verification uses a subset of the shared certified model API"
    )
)]
mod models;
#[path = "validation.rs"]
mod validation;

/// Port of `editGraph` (`packages/core/src/migration-graph.ts:63`).
pub fn edit_graph(
    automaton: serde_json::Value,
    action: serde_json::Value,
) -> Result<serde_json::Value, String> {
    let automaton: models::Automaton =
        serde_json::from_value(automaton).map_err(|e| format!("TypeError: {e}"))?;
    let action: graph::GraphAction =
        serde_json::from_value(action).map_err(|e| format!("TypeError: {e}"))?;
    let result = graph::edit_graph(&automaton, &action).map_err(|e| e.to_string())?;
    serde_json::to_value(result).map_err(|e| e.to_string())
}

/// Port of `inspectGraph` (`packages/core/src/migration-graph.ts:80`).
pub fn inspect_graph(
    automaton: serde_json::Value,
    state_id: String,
) -> Result<serde_json::Value, String> {
    let automaton: models::Automaton =
        serde_json::from_value(automaton).map_err(|e| format!("TypeError: {e}"))?;
    let result = inspection::inspect_graph(&automaton, &state_id).map_err(|e| e.to_string())?;
    serde_json::to_value(result).map_err(|e| e.to_string())
}
