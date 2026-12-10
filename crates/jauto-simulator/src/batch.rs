use super::{
    blocks,
    runtime::{self, Result, Runner, RunnerKind, SimulationError, TmOptions},
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum BatchKind {
    Dfa,
    Nfa,
    Pda,
    Tm,
    Blocks,
}
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BatchRequest {
    pub kind: BatchKind,
    pub machine: Value,
    pub inputs: Vec<String>,
    #[serde(default)]
    pub max_steps: Option<Value>,
    #[serde(default)]
    pub options: TmOptions,
}
/// A single Rust call compiles the machine once and executes every input locally.
pub fn run_batch(request: &BatchRequest) -> Result<Vec<Value>> {
    if request.inputs.is_empty() {
        return Ok(vec![]);
    }
    let max_steps = request
        .max_steps
        .as_ref()
        .and_then(runtime::number)
        .unwrap_or(if request.kind == BatchKind::Blocks {
            100000.0
        } else {
            10000.0
        });
    if request.kind == BatchKind::Blocks {
        let machine = serde_json::from_value(request.machine.clone())
            .map_err(|e| SimulationError::machine(e.to_string()))?;
        return request
            .inputs
            .iter()
            .map(|input| {
                blocks::run_blocks(&machine, input, max_steps).and_then(|r| {
                    serde_json::to_value(r).map_err(|e| SimulationError::machine(e.to_string()))
                })
            })
            .collect();
    }
    let kind = match request.kind {
        BatchKind::Dfa => RunnerKind::Dfa,
        BatchKind::Nfa => RunnerKind::Nfa,
        BatchKind::Pda => RunnerKind::Pda,
        BatchKind::Tm => RunnerKind::Tm,
        BatchKind::Blocks => return Ok(vec![]),
    };
    let template = Runner::new(kind, &request.machine, "", request.options)?;
    request
        .inputs
        .iter()
        .map(|input| template.for_input(input).run_summary(max_steps))
        .collect()
}
pub fn accept_dfa(
    automaton: Value,
    input: String,
    max_steps: Option<f64>,
) -> std::result::Result<bool, String> {
    let mut runner = Runner::new(RunnerKind::Dfa, &automaton, &input, TmOptions::default())
        .map_err(SimulationError::bridge_message)?;
    let result = runner
        .run_summary(max_steps.unwrap_or(10000.0))
        .map_err(SimulationError::bridge_message)?;
    Ok(result["accepted"] == true)
}
