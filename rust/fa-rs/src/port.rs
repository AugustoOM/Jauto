//! The Rust port of `packages/core/src/fa-transformations.ts`.
//!
//! Replace each `unimplemented!` with the port of the source function. Return `Err` where
//! the source throws or raises: the caller gets an error there too. After changing a
//! signature, run `rust-anything refresh` to regenerate the bindings. `rust-anything diff` checks
//! behavior against what the source recorded.

#![forbid(unsafe_code)]

#[path = "fa.rs"]
mod fa;
#[path = "models.rs"]
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "FA verification uses the finite-automaton subset of shared models"
    )
)]
mod models;
#[path = "regular.rs"]
#[expect(
    dead_code,
    reason = "FA transformations use AST operations; the standalone regex API is certified separately"
)]
mod regular;

fn input_fa(value: serde_json::Value) -> Result<models::FiniteAutomaton, String> {
    match serde_json::from_value(value).map_err(|e| format!("TypeError: {e}"))? {
        models::Automaton::Fa(a) => Ok(a),
        _ => Err("TypeError: expected a finite automaton".into()),
    }
}

/// Port of `determinize` (`packages/core/src/fa-transformations.ts:34`).
pub fn determinize(automaton: serde_json::Value) -> Result<serde_json::Value, String> {
    serde_json::to_value(models::Automaton::Fa(fa::determinize(&input_fa(
        automaton,
    )?)?))
    .map_err(|e| e.to_string())
}

/// Port of `minimizeDFA` (`packages/core/src/fa-transformations.ts:102`).
pub fn minimize_dfa(input: serde_json::Value) -> Result<serde_json::Value, String> {
    serde_json::to_value(models::Automaton::Fa(fa::minimize_dfa(&input_fa(input)?)?))
        .map_err(|e| e.to_string())
}

/// Port of `finiteAutomatonToRegularExpression` (`packages/core/src/fa-transformations.ts:178`).
pub fn finite_automaton_to_regular_expression(
    automaton: serde_json::Value,
) -> Result<String, String> {
    fa::finite_automaton_to_regular_expression(&input_fa(automaton)?)
}
