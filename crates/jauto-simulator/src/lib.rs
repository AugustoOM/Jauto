#![forbid(unsafe_code)]
//! Incremental runners with detached snapshots, exact transition witnesses and explicit limits.
pub mod batch;
pub mod blocks;
pub use batch::{BatchKind, BatchRequest, run_batch};
pub mod runtime;
pub use blocks::BlockRunResult;
use jauto_core::{FiniteAutomaton, PushdownAutomaton, TuringMachine};
use runtime::Result;
pub use runtime::{ErrorKind, Runner, RunnerKind, SimulationError, Status, TmOptions};

fn value<T: serde::Serialize>(machine: &T) -> Result<serde_json::Value> {
    serde_json::to_value(machine).map_err(|e| SimulationError::machine(e.to_string()))
}
pub fn create_dfa_runner(machine: &FiniteAutomaton, input: &str) -> Result<Runner> {
    Runner::new(
        RunnerKind::Dfa,
        &value(machine)?,
        input,
        TmOptions::default(),
    )
}
pub fn create_nfa_runner(machine: &FiniteAutomaton, input: &str) -> Result<Runner> {
    Runner::new(
        RunnerKind::Nfa,
        &value(machine)?,
        input,
        TmOptions::default(),
    )
}
pub fn create_pda_runner(machine: &PushdownAutomaton, input: &str) -> Result<Runner> {
    Runner::new(
        RunnerKind::Pda,
        &value(machine)?,
        input,
        TmOptions::default(),
    )
}
pub fn create_tm_runner(
    machine: &TuringMachine,
    input: &str,
    options: TmOptions,
) -> Result<Runner> {
    Runner::new(RunnerKind::Tm, &value(machine)?, input, options)
}
pub fn run_turing_block_machine(
    machine: &jauto_core::turing_blocks::TuringBlockMachine,
    input: &str,
    max_steps: f64,
) -> Result<BlockRunResult> {
    let machine = serde_json::from_value(value(machine)?)
        .map_err(|e| SimulationError::machine(e.to_string()))?;
    blocks::run_blocks(&machine, input, max_steps)
}
