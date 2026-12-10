//! Building-block execution shares one sparse tape, variable scope and step budget.
use super::runtime::{Result, SimulationError, budget};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BlockState {
    pub id: String,
    #[serde(default)]
    pub is_initial: bool,
    #[serde(default)]
    pub is_final: bool,
    pub block: Option<Block>,
}
#[derive(Debug, Clone, Deserialize)]
pub struct Block {
    pub machine: BlockMachine,
}
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BlockTransition {
    pub id: String,
    pub from: String,
    pub to: String,
    pub read: String,
    pub write: String,
    #[serde(rename = "move")]
    pub direction: String,
    #[serde(default)]
    pub block_edge: bool,
}
#[derive(Debug, Clone, Deserialize)]
pub struct BlockMachine {
    pub states: Vec<BlockState>,
    pub transitions: Vec<BlockTransition>,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BlockRunResult {
    pub outcome: String,
    pub tape: String,
    pub head_position: i64,
    pub steps: usize,
}
struct Runtime {
    tape: BTreeMap<i64, String>,
    head: i64,
    variables: HashMap<String, String>,
    steps: usize,
    limit: usize,
}
fn normalized(s: &str) -> &str {
    if s == "□" { "" } else { s }
}
fn matches(t: &BlockTransition, symbol: &str, variables: &mut HashMap<String, String>) -> bool {
    let pattern = &t.read;
    if let Some(at) = pattern
        .rfind('}')
        .filter(|&at| at > 0 && at + 1 < pattern.len())
    {
        if !pattern[..at]
            .split(',')
            .map(normalized)
            .any(|s| s == symbol)
        {
            return false;
        }
        variables.insert(pattern[at + 1..].into(), symbol.into());
        return true;
    }
    if pattern == "~" {
        return true;
    }
    if let Some(rest) = pattern.strip_prefix('!') {
        return symbol != normalized(rest);
    }
    symbol
        == variables
            .get(pattern)
            .map(String::as_str)
            .unwrap_or_else(|| normalized(pattern))
}
fn execute(machine: &BlockMachine, r: &mut Runtime) -> Result<Option<String>> {
    let mut state = machine
        .states
        .iter()
        .find(|s| s.is_initial)
        .ok_or_else(|| {
            SimulationError::machine("Every building-block machine requires an initial state")
        })?;
    while r.steps < r.limit {
        if let Some(block) = &state.block
            && execute(&block.machine, r)?.is_none()
        {
            return Ok(None);
        }
        let symbol = r.tape.get(&r.head).cloned().unwrap_or_default();
        let matching: Vec<_> = machine
            .transitions
            .iter()
            .filter(|t| t.from == state.id && matches(t, &symbol, &mut r.variables.clone()))
            .collect();
        if matching.len() > 1 {
            return Err(SimulationError::machine(
                "Building-block Turing machines must be deterministic",
            ));
        }
        let Some(t) = matching.first() else {
            return Ok(Some(state.id.clone()));
        };
        if !matches(t, &symbol, &mut r.variables) {
            return Err(SimulationError::machine(
                "Transition matching changed unexpectedly",
            ));
        }
        if !t.block_edge {
            let replacement = if t.write == "~" {
                symbol
            } else {
                r.variables
                    .get(&t.write)
                    .cloned()
                    .unwrap_or_else(|| normalized(&t.write).into())
            };
            if replacement.is_empty() {
                r.tape.remove(&r.head);
            } else {
                r.tape.insert(r.head, replacement);
            }
            if t.direction == "L" {
                r.head -= 1
            }
            if t.direction == "R" {
                r.head += 1
            }
        }
        r.steps += 1;
        state = machine
            .states
            .iter()
            .find(|s| s.id == t.to)
            .ok_or_else(|| {
                SimulationError::machine("Building-block transition references a missing state")
            })?;
    }
    Ok(None)
}
pub fn run_blocks(machine: &BlockMachine, input: &str, max_steps: f64) -> Result<BlockRunResult> {
    let limit = budget(max_steps, true)?;
    let mut r = Runtime {
        tape: input
            .chars()
            .enumerate()
            .map(|(i, c)| (i as i64, c.to_string()))
            .collect(),
        head: 0,
        variables: HashMap::new(),
        steps: 0,
        limit,
    };
    let halted = execute(machine, &mut r)?;
    let left = r.tape.keys().next().copied().unwrap_or(0).min(0);
    let right = r.tape.keys().next_back().copied().unwrap_or(-1).max(-1);
    let mut tape = String::new();
    for i in left..=right {
        tape.push_str(r.tape.get(&i).map(String::as_str).unwrap_or("□"));
    }
    Ok(BlockRunResult {
        outcome: match halted {
            None => "incomplete",
            Some(id) => {
                if machine
                    .states
                    .iter()
                    .find(|s| s.id == id)
                    .is_some_and(|s| s.is_final)
                {
                    "accepted"
                } else {
                    "rejected"
                }
            }
        }
        .into(),
        tape: tape.trim_matches('□').into(),
        head_position: r.head,
        steps: r.steps,
    })
}
