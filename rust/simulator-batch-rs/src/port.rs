#![forbid(unsafe_code)]
#[path = "batch.rs"]
pub mod batch;
#[path = "blocks.rs"]
pub mod blocks;
#[path = "runtime.rs"]
pub mod runtime;
use serde_json::Value;
pub fn run_batch(request: Value) -> Result<Vec<Value>, String> {
    let request = serde_json::from_value(request).map_err(|e| e.to_string())?;
    batch::run_batch(&request).map_err(runtime::SimulationError::bridge_message)
}
pub fn accept_dfa(automaton: Value, input: String, max_steps: Option<f64>) -> Result<bool, String> {
    batch::accept_dfa(automaton, input, max_steps)
}
