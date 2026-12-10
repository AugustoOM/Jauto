use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashSet;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum TransducerKind {
    Mealy,
    Moore,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TransducerState {
    pub id: String,
    pub name: String,
    pub x: Value,
    pub y: Value,
    pub is_initial: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub output: Option<String>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransducerTransition {
    pub id: String,
    pub from: String,
    pub to: String,
    pub read: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub output: Option<String>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Transducer {
    pub kind: TransducerKind,
    pub states: Vec<TransducerState>,
    pub transitions: Vec<TransducerTransition>,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TransducerStep {
    pub state_id: String,
    pub input_index: usize,
    pub output: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub transition_id: Option<String>,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TransducerResult {
    pub output: String,
    pub complete: bool,
    pub steps: Vec<TransducerStep>,
}

pub fn run_transducer(machine: &Transducer, input: &str) -> Result<TransducerResult, String> {
    let initial = machine
        .states
        .iter()
        .find(|s| s.is_initial)
        .ok_or("Transducer requires exactly one initial state")?;
    if machine.states.iter().filter(|s| s.is_initial).count() != 1 {
        return Err("Transducer requires exactly one initial state".into());
    }
    for state in &machine.states {
        let reads: Vec<_> = machine
            .transitions
            .iter()
            .filter(|t| t.from == state.id)
            .map(|t| t.read.as_str())
            .collect();
        if reads.contains(&"") {
            return Err("Transducer transitions cannot read epsilon".into());
        }
        for (i, left) in reads.iter().enumerate() {
            for right in &reads[i + 1..] {
                if left.starts_with(right) || right.starts_with(left) {
                    return Err("Transducer must be deterministic".into());
                }
            }
        }
    }
    let ids: HashSet<_> = machine.states.iter().map(|s| s.id.as_str()).collect();
    if machine
        .transitions
        .iter()
        .any(|t| !ids.contains(t.from.as_str()) || !ids.contains(t.to.as_str()))
    {
        return Err("Transducer transition references a missing state".into());
    }
    let mut state_id = initial.id.clone();
    let mut input_index = 0;
    let mut byte_index = 0;
    let mut output = if machine.kind == TransducerKind::Moore {
        machine
            .states
            .iter()
            .find(|s| s.id == initial.id)
            .and_then(|s| s.output.as_deref())
            .ok_or("TypeError: missing Moore output")?
            .to_owned()
    } else {
        String::new()
    };
    let mut steps = vec![TransducerStep {
        state_id: state_id.clone(),
        input_index,
        output: output.clone(),
        transition_id: None,
    }];
    while byte_index < input.len() {
        let Some(t) = machine
            .transitions
            .iter()
            .find(|t| t.from == state_id && input[byte_index..].starts_with(&t.read))
        else {
            return Ok(TransducerResult {
                output,
                complete: false,
                steps,
            });
        };
        byte_index += t.read.len();
        input_index += t.read.encode_utf16().count();
        state_id = t.to.clone();
        let emitted = match machine.kind {
            TransducerKind::Mealy => machine
                .transitions
                .iter()
                .find(|candidate| candidate.id == t.id)
                .and_then(|t| t.output.as_deref()),
            TransducerKind::Moore => machine
                .states
                .iter()
                .find(|s| s.id == state_id)
                .and_then(|s| s.output.as_deref()),
        }
        .ok_or("TypeError: missing transducer output")?;
        output.push_str(emitted);
        steps.push(TransducerStep {
            state_id: state_id.clone(),
            input_index,
            output: output.clone(),
            transition_id: Some(t.id.clone()),
        });
    }
    Ok(TransducerResult {
        output,
        complete: true,
        steps,
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn moore_emits_initial_output_and_utf16_positions() {
        let machine=serde_json::from_value(json!({"kind":"moore","states":[{"id":"0","name":"q","x":0,"y":0,"isInitial":true,"output":"λ"}],"transitions":[{"id":"t","from":"0","to":"0","read":"😀"}]})).unwrap();
        let result = run_transducer(&machine, "😀😀").unwrap();
        assert_eq!(result.output, "λλλ");
        assert_eq!(result.steps[2].input_index, 4);
        assert!(result.complete);
        assert!(!run_transducer(&machine, "x").unwrap().complete);
    }
    #[test]
    fn initial_error_precedes_other_validation() {
        let machine = Transducer {
            kind: TransducerKind::Mealy,
            states: vec![],
            transitions: vec![],
        };
        assert_eq!(
            run_transducer(&machine, "a").unwrap_err(),
            "Transducer requires exactly one initial state"
        );
    }
}
