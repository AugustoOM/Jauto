use super::models::*;
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::Value;
use std::fmt;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(
    tag = "type",
    rename_all = "kebab-case",
    rename_all_fields = "camelCase"
)]
pub enum GraphAction {
    AddState {
        state: AutomatonState,
    },
    RemoveState {
        state_id: String,
    },
    UpdateState {
        state_id: String,
        updates: Value,
    },
    AddTransition {
        transition: Value,
    },
    RemoveTransition {
        transition_id: String,
    },
    UpdateTransition {
        transition_id: String,
        updates: Value,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GraphError {
    DuplicateState(String),
    DuplicateTransition(String),
    InvalidData(String),
}
impl fmt::Display for GraphError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DuplicateState(id) => write!(f, "State ID already exists: {id}"),
            Self::DuplicateTransition(id) => write!(f, "Transition ID already exists: {id}"),
            Self::InvalidData(message) => f.write_str(message),
        }
    }
}
impl std::error::Error for GraphError {}

pub fn states(automaton: &Automaton) -> &[AutomatonState] {
    match automaton {
        Automaton::Fa(a) => &a.states,
        Automaton::Pda(a) => &a.states,
        Automaton::Turing(a) => &a.automaton.states,
    }
}

pub fn find_state(
    automaton: &Automaton,
    predicate: impl Fn(&AutomatonState) -> bool,
) -> Option<&AutomatonState> {
    states(automaton).iter().find(|state| predicate(state))
}

pub fn get_state_by_id<'a>(automaton: &'a Automaton, id: &str) -> Option<&'a AutomatonState> {
    find_state(automaton, |state| state.id == id)
}

pub fn get_transitions_from<'a, A>(
    automaton: &'a AutomatonData<Transition<A>>,
    id: &str,
) -> Vec<&'a Transition<A>> {
    automaton
        .transitions
        .iter()
        .filter(|t| t.from == id)
        .collect()
}

pub fn get_transitions_to<'a, A>(
    automaton: &'a AutomatonData<Transition<A>>,
    id: &str,
) -> Vec<&'a Transition<A>> {
    automaton
        .transitions
        .iter()
        .filter(|t| t.to == id)
        .collect()
}

pub fn edit_graph(automaton: &Automaton, action: &GraphAction) -> Result<Automaton, GraphError> {
    let mut result = automaton.clone();
    match &mut result {
        Automaton::Fa(a) => edit_data(a, action)?,
        Automaton::Pda(a) => edit_data(a, action)?,
        Automaton::Turing(a) => edit_data(&mut a.automaton, action)?,
    }
    Ok(result)
}

fn edit_data<A: Clone + Serialize + DeserializeOwned>(
    data: &mut AutomatonData<Transition<A>>,
    action: &GraphAction,
) -> Result<(), GraphError> {
    match action {
        GraphAction::AddState { state } => {
            if data.states.iter().any(|s| s.id == state.id) {
                return Err(GraphError::DuplicateState(state.id.clone()));
            }
            data.states.push(state.clone());
        }
        GraphAction::RemoveState { state_id } => {
            data.states.retain(|s| s.id != *state_id);
            data.transitions
                .retain(|t| t.from != *state_id && t.to != *state_id);
        }
        GraphAction::UpdateState { state_id, updates } => {
            for state in data.states.iter_mut().filter(|s| s.id == *state_id) {
                *state = patched(state, updates)?;
            }
        }
        GraphAction::AddTransition { transition } => {
            let transition: Transition<A> =
                serde_json::from_value(transition.clone()).map_err(invalid_data)?;
            if data.transitions.iter().any(|t| t.id == transition.id) {
                return Err(GraphError::DuplicateTransition(transition.id));
            }
            data.transitions.push(transition);
        }
        GraphAction::RemoveTransition { transition_id } => {
            data.transitions.retain(|t| t.id != *transition_id)
        }
        GraphAction::UpdateTransition {
            transition_id,
            updates,
        } => {
            for transition in data
                .transitions
                .iter_mut()
                .filter(|t| t.id == *transition_id)
            {
                *transition = patched(transition, updates)?;
            }
        }
    }
    Ok(())
}

fn patched<T: Serialize + DeserializeOwned>(value: &T, updates: &Value) -> Result<T, GraphError> {
    let mut value = serde_json::to_value(value).map_err(invalid_data)?;
    let target = value
        .as_object_mut()
        .ok_or_else(|| GraphError::InvalidData("expected an object".into()))?;
    let updates = updates
        .as_object()
        .ok_or_else(|| GraphError::InvalidData("expected update properties".into()))?;
    target.extend(updates.clone());
    serde_json::from_value(value).map_err(invalid_data)
}

fn invalid_data(error: serde_json::Error) -> GraphError {
    GraphError::InvalidData(error.to_string())
}
