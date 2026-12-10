use super::{
    graph::{GraphAction, GraphError, edit_graph},
    models::*,
};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::{Value, json};
use std::{collections::HashMap, fmt};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(
    tag = "type",
    rename_all = "kebab-case",
    rename_all_fields = "camelCase"
)]
pub enum CommandData {
    AddState {
        state: AutomatonState,
    },
    RemoveState {
        state: AutomatonState,
        connected_transitions: Vec<Value>,
    },
    MoveState {
        state_id: String,
        old_x: Value,
        old_y: Value,
        new_x: Value,
        new_y: Value,
    },
    UpdateState {
        state_id: String,
        old_props: Value,
        new_props: Value,
    },
    AddTransition {
        transition: Value,
    },
    RemoveTransition {
        transition: Value,
    },
    UpdateTransition {
        transition_id: String,
        old_props: Value,
        new_props: Value,
    },
    Replace {
        label: String,
        replacement: Automaton,
    },
    Batch {
        label: String,
        commands: Vec<CommandData>,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum HistoryAction {
    Execute { command: Box<CommandData> },
    Undo,
    Redo,
    Clear,
}

#[derive(Debug)]
pub enum HistoryError {
    Graph(GraphError),
    Data(serde_json::Error),
    ReplacementBeforeExecute,
}
impl fmt::Display for HistoryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Graph(error) => error.fmt(f),
            Self::Data(error) => write!(f, "TypeError: {error}"),
            Self::ReplacementBeforeExecute => {
                f.write_str("Cannot undo a replacement before it executes")
            }
        }
    }
}
impl std::error::Error for HistoryError {}
impl From<GraphError> for HistoryError {
    fn from(error: GraphError) -> Self {
        Self::Graph(error)
    }
}
impl From<serde_json::Error> for HistoryError {
    fn from(error: serde_json::Error) -> Self {
        Self::Data(error)
    }
}

#[derive(Debug, Clone)]
struct DocumentCommand {
    data: CommandData,
    state_index: Option<usize>,
    transition_index: Option<usize>,
    transition_indices: HashMap<String, usize>,
    previous: Option<Automaton>,
    children: Vec<DocumentCommand>,
}

fn text(value: &Value, key: &str) -> Result<String, HistoryError> {
    serde_json::from_value(value[key].clone()).map_err(Into::into)
}

impl DocumentCommand {
    fn new(data: CommandData) -> Self {
        let children = match &data {
            CommandData::Batch { commands, .. } => {
                commands.iter().cloned().map(Self::new).collect()
            }
            _ => vec![],
        };
        Self {
            data,
            state_index: None,
            transition_index: None,
            transition_indices: HashMap::new(),
            previous: None,
            children,
        }
    }
    fn label(&self) -> String {
        match &self.data {
            CommandData::AddState { state } => format!("Add state {}", state.name),
            CommandData::RemoveState { state, .. } => format!("Remove state {}", state.name),
            CommandData::MoveState { .. } => "Move state".into(),
            CommandData::UpdateState { .. } => "Update state".into(),
            CommandData::AddTransition { transition } => format!(
                "Add transition {} → {}",
                transition["from"].as_str().unwrap_or("undefined"),
                transition["to"].as_str().unwrap_or("undefined")
            ),
            CommandData::RemoveTransition { transition } => format!(
                "Remove transition {} → {}",
                transition["from"].as_str().unwrap_or("undefined"),
                transition["to"].as_str().unwrap_or("undefined")
            ),
            CommandData::UpdateTransition { .. } => "Update transition".into(),
            CommandData::Replace { label, .. } | CommandData::Batch { label, .. } => label.clone(),
        }
    }

    fn execute(&mut self, automaton: &Automaton) -> Result<Automaton, HistoryError> {
        let edit = match &self.data {
            CommandData::AddState { state } => GraphAction::AddState {
                state: state.clone(),
            },
            CommandData::RemoveState { state, .. } => {
                if self.state_index.is_none() {
                    let (state_ids, transition_ids) = indices(automaton);
                    self.state_index = state_ids.iter().position(|id| *id == state.id);
                    self.transition_indices = transition_ids
                        .into_iter()
                        .enumerate()
                        .map(|(i, id)| (id, i))
                        .collect();
                }
                GraphAction::RemoveState {
                    state_id: state.id.clone(),
                }
            }
            CommandData::MoveState {
                state_id,
                new_x,
                new_y,
                ..
            } => GraphAction::UpdateState {
                state_id: state_id.clone(),
                updates: json!({"x":new_x,"y":new_y}),
            },
            CommandData::UpdateState {
                state_id,
                new_props,
                ..
            } => GraphAction::UpdateState {
                state_id: state_id.clone(),
                updates: new_props.clone(),
            },
            CommandData::AddTransition { transition } => GraphAction::AddTransition {
                transition: transition.clone(),
            },
            CommandData::RemoveTransition { transition } => {
                let id = text(transition, "id")?;
                if self.transition_index.is_none() {
                    self.transition_index = indices(automaton)
                        .1
                        .iter()
                        .position(|candidate| *candidate == id);
                }
                GraphAction::RemoveTransition { transition_id: id }
            }
            CommandData::UpdateTransition {
                transition_id,
                new_props,
                ..
            } => GraphAction::UpdateTransition {
                transition_id: transition_id.clone(),
                updates: new_props.clone(),
            },
            CommandData::Replace { replacement, .. } => {
                self.previous = Some(automaton.clone());
                return Ok(replacement.clone());
            }
            CommandData::Batch { .. } => {
                let mut result = automaton.clone();
                for command in &mut self.children {
                    result = command.execute(&result)?;
                }
                return Ok(result);
            }
        };
        edit_graph(automaton, &edit).map_err(Into::into)
    }

    fn undo(&mut self, automaton: &Automaton) -> Result<Automaton, HistoryError> {
        let edit = match &self.data {
            CommandData::AddState { state } => GraphAction::RemoveState {
                state_id: state.id.clone(),
            },
            CommandData::RemoveState {
                state,
                connected_transitions,
            } => {
                return restore(
                    automaton,
                    Some((state, self.state_index.unwrap_or(0))),
                    connected_transitions,
                    &self.transition_indices,
                );
            }
            CommandData::MoveState {
                state_id,
                old_x,
                old_y,
                ..
            } => GraphAction::UpdateState {
                state_id: state_id.clone(),
                updates: json!({"x":old_x,"y":old_y}),
            },
            CommandData::UpdateState {
                state_id,
                old_props,
                ..
            } => GraphAction::UpdateState {
                state_id: state_id.clone(),
                updates: old_props.clone(),
            },
            CommandData::AddTransition { transition } => GraphAction::RemoveTransition {
                transition_id: text(transition, "id")?,
            },
            CommandData::RemoveTransition { transition } => {
                return restore(
                    automaton,
                    None,
                    std::slice::from_ref(transition),
                    &HashMap::from([(text(transition, "id")?, self.transition_index.unwrap_or(0))]),
                );
            }
            CommandData::UpdateTransition {
                transition_id,
                old_props,
                ..
            } => GraphAction::UpdateTransition {
                transition_id: transition_id.clone(),
                updates: old_props.clone(),
            },
            CommandData::Replace { .. } => {
                return self
                    .previous
                    .clone()
                    .ok_or(HistoryError::ReplacementBeforeExecute);
            }
            CommandData::Batch { .. } => {
                let mut result = automaton.clone();
                for command in self.children.iter_mut().rev() {
                    result = command.undo(&result)?;
                }
                return Ok(result);
            }
        };
        edit_graph(automaton, &edit).map_err(Into::into)
    }
}

fn indices(automaton: &Automaton) -> (Vec<String>, Vec<String>) {
    fn base<A>(data: &AutomatonData<Transition<A>>) -> (Vec<String>, Vec<String>) {
        (
            data.states.iter().map(|s| s.id.clone()).collect(),
            data.transitions.iter().map(|t| t.id.clone()).collect(),
        )
    }
    match automaton {
        Automaton::Fa(a) => base(a),
        Automaton::Pda(a) => base(a),
        Automaton::Turing(a) => base(&a.automaton),
    }
}

fn restore(
    automaton: &Automaton,
    state: Option<(&AutomatonState, usize)>,
    transitions: &[Value],
    indices: &HashMap<String, usize>,
) -> Result<Automaton, HistoryError> {
    fn base<A: DeserializeOwned>(
        data: &mut AutomatonData<Transition<A>>,
        state: Option<(&AutomatonState, usize)>,
        transitions: &[Value],
        indices: &HashMap<String, usize>,
    ) -> Result<(), HistoryError> {
        if let Some((state, index)) = state {
            data.states
                .insert(index.min(data.states.len()), state.clone());
        }
        for value in transitions {
            let transition: Transition<A> = serde_json::from_value(value.clone())?;
            let index = indices
                .get(&transition.id)
                .copied()
                .unwrap_or(data.transitions.len());
            data.transitions
                .insert(index.min(data.transitions.len()), transition);
        }
        Ok(())
    }
    let mut result = automaton.clone();
    match &mut result {
        Automaton::Fa(a) => base(a, state, transitions, indices)?,
        Automaton::Pda(a) => base(a, state, transitions, indices)?,
        Automaton::Turing(a) => base(&mut a.automaton, state, transitions, indices)?,
    }
    Ok(result)
}

#[derive(Debug, Default, Clone)]
pub struct CommandHistory {
    undo_stack: Vec<DocumentCommand>,
    redo_stack: Vec<DocumentCommand>,
}
impl CommandHistory {
    pub fn execute(
        &mut self,
        data: CommandData,
        automaton: &Automaton,
    ) -> Result<Automaton, HistoryError> {
        let mut command = DocumentCommand::new(data);
        let result = command.execute(automaton)?;
        self.undo_stack.push(command);
        self.redo_stack.clear();
        Ok(result)
    }
    pub fn undo(&mut self, automaton: &Automaton) -> Result<Option<Automaton>, HistoryError> {
        let Some(mut command) = self.undo_stack.pop() else {
            return Ok(None);
        };
        let result = command.undo(automaton)?;
        self.redo_stack.push(command);
        Ok(Some(result))
    }
    pub fn redo(&mut self, automaton: &Automaton) -> Result<Option<Automaton>, HistoryError> {
        let Some(mut command) = self.redo_stack.pop() else {
            return Ok(None);
        };
        let result = command.execute(automaton)?;
        self.undo_stack.push(command);
        Ok(Some(result))
    }
    pub fn clear(&mut self) {
        self.undo_stack.clear();
        self.redo_stack.clear();
    }
    pub fn can_undo(&self) -> bool {
        !self.undo_stack.is_empty()
    }
    pub fn can_redo(&self) -> bool {
        !self.redo_stack.is_empty()
    }
    pub fn undo_label(&self) -> Option<String> {
        self.undo_stack.last().map(DocumentCommand::label)
    }
    pub fn redo_label(&self) -> Option<String> {
        self.redo_stack.last().map(DocumentCommand::label)
    }
    pub fn snapshot(&self, automaton: &Automaton) -> HistorySnapshot {
        HistorySnapshot {
            automaton: automaton.clone(),
            can_undo: self.can_undo(),
            can_redo: self.can_redo(),
            undo_label: self.undo_label(),
            redo_label: self.redo_label(),
        }
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HistorySnapshot {
    pub automaton: Automaton,
    pub can_undo: bool,
    pub can_redo: bool,
    pub undo_label: Option<String>,
    pub redo_label: Option<String>,
}

pub fn replay_history(
    initial: &Automaton,
    actions: &[HistoryAction],
) -> Result<Vec<HistorySnapshot>, HistoryError> {
    let mut history = CommandHistory::default();
    let mut automaton = initial.clone();
    let mut frames = vec![history.snapshot(&automaton)];
    for action in actions {
        match action {
            HistoryAction::Execute { command } => {
                automaton = history.execute(command.as_ref().clone(), &automaton)?
            }
            HistoryAction::Undo => {
                if let Some(previous) = history.undo(&automaton)? {
                    automaton = previous;
                }
            }
            HistoryAction::Redo => {
                if let Some(next) = history.redo(&automaton)? {
                    automaton = next;
                }
            }
            HistoryAction::Clear => history.clear(),
        }
        frames.push(history.snapshot(&automaton));
    }
    Ok(frames)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn batch_replacement_and_redo_branch_preserve_history_labels_and_documents() {
        let initial = create_empty_automaton(AutomatonKind::Fa);
        let replacement = create_empty_automaton(AutomatonKind::Turing);
        let command = CommandData::Batch {
            label: "Switch".into(),
            commands: vec![CommandData::Replace {
                label: "TM".into(),
                replacement: replacement.clone(),
            }],
        };
        let mut history = CommandHistory::default();
        let result = history.execute(command, &initial).unwrap();
        assert_eq!(result, replacement);
        assert_eq!(history.undo_label().as_deref(), Some("Switch"));
        let previous = history.undo(&result).unwrap().unwrap();
        assert_eq!(previous, initial);
        assert_eq!(history.redo(&previous).unwrap().unwrap(), replacement);
        history.clear();
        assert!(!history.can_undo());
        assert!(!history.can_redo());
    }

    #[test]
    fn undo_redo_on_empty_history_leave_the_document_available() {
        let initial = create_empty_automaton(AutomatonKind::Pda);
        let frames = replay_history(
            &initial,
            &[
                HistoryAction::Undo,
                HistoryAction::Redo,
                HistoryAction::Clear,
            ],
        )
        .unwrap();
        assert_eq!(frames.len(), 4);
        assert!(
            frames
                .iter()
                .all(|frame| frame.automaton == initial && !frame.can_undo && !frame.can_redo)
        );
    }
}
