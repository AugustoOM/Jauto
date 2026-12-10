#![forbid(unsafe_code)]
#[path = "blocks.rs"]
pub mod blocks;
#[path = "runtime.rs"]
pub mod runtime;
use runtime::{RunnerKind, TmOptions, replay};
use serde_json::Value;
pub fn replay_dfa(
    automaton: Value,
    input: String,
    actions: Vec<Value>,
) -> Result<Vec<Value>, String> {
    replay(
        RunnerKind::Dfa,
        automaton,
        input,
        actions,
        TmOptions::default(),
    )
}
pub fn replay_nfa(
    automaton: Value,
    input: String,
    actions: Vec<Value>,
) -> Result<Vec<Value>, String> {
    replay(
        RunnerKind::Nfa,
        automaton,
        input,
        actions,
        TmOptions::default(),
    )
}
pub fn replay_pda(
    automaton: Value,
    input: String,
    actions: Vec<Value>,
) -> Result<Vec<Value>, String> {
    replay(
        RunnerKind::Pda,
        automaton,
        input,
        actions,
        TmOptions::default(),
    )
}
pub fn replay_tm(
    automaton: Value,
    input: String,
    actions: Vec<Value>,
    options: Option<Value>,
) -> Result<Vec<Value>, String> {
    replay(
        RunnerKind::Tm,
        automaton,
        input,
        actions,
        serde_json::from_value(options.unwrap_or_else(|| serde_json::json!({})))
            .map_err(|e| e.to_string())?,
    )
}
pub fn run_blocks(machine: Value, input: String, max_steps: Option<f64>) -> Result<Value, String> {
    let machine = serde_json::from_value(machine).map_err(|e| e.to_string())?;
    serde_json::to_value(
        blocks::run_blocks(&machine, &input, max_steps.unwrap_or(100000.0))
            .map_err(runtime::SimulationError::bridge_message)?,
    )
    .map_err(|e| e.to_string())
}
