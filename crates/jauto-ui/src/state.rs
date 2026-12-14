use jauto_core::{
    graph,
    history::{CommandData, CommandHistory},
    ids::{IdGenerator, IdKind, IdReference},
    models::*,
};
use jauto_platform::{RecoveryDraft, SavedFile};
use jauto_simulator::{Runner, RunnerKind, TmOptions};
use serde_json::{Value, json};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum View {
    #[default]
    Home,
    Editor,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Tool {
    #[default]
    Select,
    AddState,
    AddTransition,
    Delete,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Selection {
    State(String),
    Transition(String),
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RevisionToken {
    pub document_id: u64,
    pub revision: u64,
}
#[derive(Debug, Clone)]
pub struct InspectorDraft {
    pub selection: Selection,
    pub props: Value,
}
#[derive(Debug, Clone, Default)]
pub struct HistoryState {
    pub commands: CommandHistory,
    undo: Vec<(u64, u64)>,
    redo: Vec<(u64, u64)>,
}
#[derive(Debug, Clone)]
pub struct DocumentState {
    pub view: View,
    pub automaton: Automaton,
    pub file_name: Option<String>,
    pub recovered: bool,
    pub file_path: Option<String>,
    pub document_id: u64,
    pub revision: u64,
    pub saved_revision: u64,
    next_revision: u64,
    pub selection: Option<Selection>,
    pub tool: Tool,
    pub draft: Option<InspectorDraft>,
    pub history: HistoryState,
    pub ids: IdGenerator,
    pub import_warnings: Vec<String>,
    pub focus_nonce: u64,
}
impl Default for DocumentState {
    fn default() -> Self {
        Self {
            view: View::Home,
            automaton: create_empty_automaton(AutomatonKind::Fa),
            file_name: None,
            recovered: false,
            file_path: None,
            document_id: 0,
            revision: 0,
            saved_revision: 0,
            next_revision: 0,
            selection: None,
            tool: Tool::Select,
            draft: None,
            history: HistoryState::default(),
            ids: IdGenerator::default(),
            import_warnings: vec![],
            focus_nonce: 0,
        }
    }
}
pub fn transitions(machine: &Automaton) -> Vec<Value> {
    match machine {
        Automaton::Fa(a) => a.transitions.iter().map(|t| json!(t)).collect(),
        Automaton::Pda(a) => a.transitions.iter().map(|t| json!(t)).collect(),
        Automaton::Turing(a) => a.automaton.transitions.iter().map(|t| json!(t)).collect(),
    }
}
pub fn kind(machine: &Automaton) -> AutomatonKind {
    match machine {
        Automaton::Fa(_) => AutomatonKind::Fa,
        Automaton::Pda(_) => AutomatonKind::Pda,
        Automaton::Turing(_) => AutomatonKind::Turing,
    }
}
impl DocumentState {
    pub fn token(&self) -> RevisionToken {
        RevisionToken {
            document_id: self.document_id,
            revision: self.revision,
        }
    }
    pub fn pending_edits(&self) -> bool {
        self.draft
            .as_ref()
            .is_some_and(|d| self.selected_value(&d.selection).as_ref() != Some(&d.props))
    }
    pub fn is_dirty(&self) -> bool {
        self.revision != self.saved_revision || self.pending_edits()
    }
    pub fn can_resume(&self) -> bool {
        !graph::states(&self.automaton).is_empty() || self.is_dirty() || self.file_name.is_some()
    }
    pub fn load(
        &mut self,
        machine: Automaton,
        name: Option<String>,
        path: Option<String>,
        warnings: Vec<String>,
    ) {
        self.document_id += 1;
        self.recovered = false;
        self.automaton = machine;
        self.file_name = name;
        self.file_path = path;
        self.import_warnings = warnings;
        self.revision = 0;
        self.saved_revision = 0;
        self.next_revision = 0;
        self.selection = None;
        self.draft = None;
        self.history = HistoryState::default();
        self.ids.reset();
        self.view = View::Editor;
        self.tool = Tool::Select;
    }
    pub fn new_document(&mut self, kind: AutomatonKind) {
        self.load(create_empty_automaton(kind), None, None, vec![]);
    }
    pub fn restore(&mut self, draft: RecoveryDraft) {
        self.load(draft.automaton, draft.file_name, draft.file_path, vec![]);
        self.recovered = true;
        self.revision = 1;
        self.next_revision = 1;
        self.view = View::Home;
    }
    pub fn recovery(&mut self) -> Result<RecoveryDraft, String> {
        self.flush_inspector()?;
        Ok(RecoveryDraft {
            automaton: self.automaton.clone(),
            file_name: self.file_name.clone(),
            file_path: self.file_path.clone(),
        })
    }
    pub fn mark_saved(&mut self, token: RevisionToken, saved: SavedFile) -> bool {
        if token.document_id != self.document_id {
            return false;
        }
        self.recovered = false;
        self.file_name = Some(saved.name);
        self.file_path = saved.path;
        self.saved_revision = token.revision;
        !self.is_dirty()
    }
    fn execute(&mut self, command: CommandData) -> Result<(), String> {
        let result = self
            .history
            .commands
            .execute(command, &self.automaton)
            .map_err(|e| e.to_string())?;
        let before = self.revision;
        self.next_revision += 1;
        self.revision = self.next_revision;
        self.automaton = result;
        self.history.undo.push((before, self.revision));
        self.history.redo.clear();
        Ok(())
    }
    pub fn dispatch(&mut self, command: CommandData) -> Result<(), String> {
        self.flush_inspector()?;
        self.execute(command)?;
        self.refresh_draft();
        Ok(())
    }
    pub fn undo(&mut self) -> Result<(), String> {
        self.flush_inspector()?;
        if let Some(machine) = self
            .history
            .commands
            .undo(&self.automaton)
            .map_err(|e| e.to_string())?
        {
            let revisions = self
                .history
                .undo
                .pop()
                .ok_or("Revision history is out of sync")?;
            self.automaton = machine;
            self.revision = revisions.0;
            self.history.redo.push(revisions);
            self.prune_selection();
        }
        Ok(())
    }
    pub fn redo(&mut self) -> Result<(), String> {
        self.flush_inspector()?;
        if let Some(machine) = self
            .history
            .commands
            .redo(&self.automaton)
            .map_err(|e| e.to_string())?
        {
            let revisions = self
                .history
                .redo
                .pop()
                .ok_or("Revision history is out of sync")?;
            self.automaton = machine;
            self.revision = revisions.1;
            self.history.undo.push(revisions);
            self.prune_selection();
        }
        Ok(())
    }
    pub fn selected_value(&self, s: &Selection) -> Option<Value> {
        match s {
            Selection::State(id) => graph::get_state_by_id(&self.automaton, id).map(|s| json!(s)),
            Selection::Transition(id) => transitions(&self.automaton)
                .into_iter()
                .find(|t| t["id"] == *id),
        }
    }
    fn refresh_draft(&mut self) {
        self.draft = self.selection.clone().and_then(|selection| {
            self.selected_value(&selection)
                .map(|props| InspectorDraft { selection, props })
        });
    }
    fn prune_selection(&mut self) {
        if self
            .selection
            .as_ref()
            .is_some_and(|s| self.selected_value(s).is_none())
        {
            self.selection = None;
        }
        self.refresh_draft();
    }
    pub fn select(&mut self, selection: Option<Selection>) -> Result<(), String> {
        self.flush_inspector()?;
        self.selection = selection;
        self.refresh_draft();
        self.focus_nonce += 1;
        Ok(())
    }
    pub fn state_name<'a>(&'a self, id: &'a str) -> &'a str {
        graph::get_state_by_id(&self.automaton, id).map_or(id, |s| s.name.as_str())
    }
    pub fn invalid_coordinate(&self) -> Option<&'static str> {
        let draft = self.draft.as_ref()?;
        if !matches!(draft.selection, Selection::State(_)) {
            return None;
        }
        ["x", "y"]
            .into_iter()
            .find(|key| draft.props[*key].as_f64().is_none())
    }
    pub fn flush_inspector(&mut self) -> Result<(), String> {
        if self.invalid_coordinate().is_some() {
            return Err("State coordinates must be finite numbers".into());
        }
        let Some(draft) = self.draft.clone() else {
            return Ok(());
        };
        let Some(old) = self.selected_value(&draft.selection) else {
            self.draft = None;
            return Ok(());
        };
        if draft.props == old {
            return Ok(());
        }
        let command = match &draft.selection {
            Selection::State(id) => {
                let update = CommandData::UpdateState {
                    state_id: id.clone(),
                    old_props: old,
                    new_props: draft.props.clone(),
                };
                let mut commands = vec![];
                if draft.props["isInitial"] == true {
                    for other in graph::states(&self.automaton)
                        .iter()
                        .filter(|s| s.id != *id && s.is_initial)
                    {
                        commands.push(CommandData::UpdateState {
                            state_id: other.id.clone(),
                            old_props: json!({"isInitial":true}),
                            new_props: json!({"isInitial":false}),
                        });
                    }
                }
                commands.push(update);
                CommandData::Batch {
                    label: "Update state".into(),
                    commands,
                }
            }
            Selection::Transition(id) => CommandData::UpdateTransition {
                transition_id: id.clone(),
                old_props: old,
                new_props: draft.props,
            },
        };
        self.execute(command)?;
        self.refresh_draft();
        Ok(())
    }
    pub fn add_state(&mut self, x: f64, y: f64) -> Result<String, String> {
        self.flush_inspector()?;
        let existing = graph::states(&self.automaton)
            .iter()
            .map(|s| IdReference { id: s.id.clone() })
            .collect::<Vec<_>>();
        let id = self
            .ids
            .allocate(IdKind::State, &existing)
            .map_err(|e| e.to_string())?;
        let mut number = graph::states(&self.automaton).len();
        while graph::states(&self.automaton)
            .iter()
            .any(|s| s.name == format!("q{number}"))
        {
            number += 1;
        }
        self.execute(CommandData::AddState {
            state: AutomatonState {
                id: id.clone(),
                name: format!("q{number}"),
                x,
                y,
                is_initial: existing.is_empty(),
                is_final: false,
                label: None,
                extra: Default::default(),
            },
        })?;
        self.select(Some(Selection::State(id.clone())))?;
        Ok(id)
    }
    pub fn add_transition(&mut self, from: &str, to: &str) -> Result<String, String> {
        self.flush_inspector()?;
        if graph::get_state_by_id(&self.automaton, from).is_none()
            || graph::get_state_by_id(&self.automaton, to).is_none()
        {
            return Err("Choose valid source and target states".into());
        }
        let existing = transitions(&self.automaton)
            .iter()
            .map(|t| IdReference {
                id: t["id"].as_str().unwrap_or_default().into(),
            })
            .collect::<Vec<_>>();
        let id = self
            .ids
            .allocate(IdKind::Transition, &existing)
            .map_err(|e| e.to_string())?;
        let mut t = json!({"id":id,"from":from,"to":to,"read":""});
        match &self.automaton {
            Automaton::Fa(_) => {}
            Automaton::Pda(_) => {
                t["pop"] = json!("");
                t["push"] = json!("");
            }
            Automaton::Turing(m) => {
                t["write"] = json!("");
                t["move"] = json!("R");
                if m.tapes > 1.0 {
                    t["tapeActions"] = json!(
                        (0..m.tapes as usize)
                            .map(|_| json!({"read":"","write":"","move":"R"}))
                            .collect::<Vec<_>>()
                    );
                }
            }
        }
        self.execute(CommandData::AddTransition { transition: t })?;
        self.select(Some(Selection::Transition(id.clone())))?;
        Ok(id)
    }
    pub fn delete_selection(&mut self) -> Result<(), String> {
        self.flush_inspector()?;
        let Some(selection) = self.selection.clone() else {
            return Ok(());
        };
        let Some(value) = self.selected_value(&selection) else {
            return Ok(());
        };
        let command = match selection {
            Selection::State(id) => CommandData::RemoveState {
                state: serde_json::from_value(value).map_err(|e| e.to_string())?,
                connected_transitions: transitions(&self.automaton)
                    .into_iter()
                    .filter(|t| t["from"] == id || t["to"] == id)
                    .collect(),
            },
            Selection::Transition(_) => CommandData::RemoveTransition { transition: value },
        };
        self.execute(command)?;
        self.select(None)?;
        Ok(())
    }
    pub fn move_state(&mut self, id: &str, x: f64, y: f64) -> Result<(), String> {
        let state = graph::get_state_by_id(&self.automaton, id).ok_or("State no longer exists")?;
        let command = CommandData::MoveState {
            state_id: id.into(),
            old_x: json!(state.x),
            old_y: json!(state.y),
            new_x: json!(x),
            new_y: json!(y),
        };
        self.dispatch(command)
    }
    pub fn replace(&mut self, automaton: Automaton, label: &str) -> Result<(), String> {
        self.dispatch(CommandData::Replace {
            label: label.into(),
            replacement: automaton,
        })?;
        self.select(None)
    }
    pub fn set_tapes(&mut self, count: usize) -> Result<(), String> {
        if !(1..=8).contains(&count) {
            return Err("Choose 1–8 tapes".into());
        }
        self.flush_inspector()?;
        let Automaton::Turing(mut tm) = self.automaton.clone() else {
            return Err("Tape count applies only to Turing machines".into());
        };
        tm.tapes = count as f64;
        for t in &mut tm.automaton.transitions {
            let mut actions = t.action.tape_actions.clone().unwrap_or_else(|| {
                vec![TapeAction {
                    read: t.read.clone(),
                    write: t.action.write.clone(),
                    direction: t.action.direction.clone(),
                    extra: Default::default(),
                }]
            });
            actions.resize_with(count, || TapeAction {
                read: String::new(),
                write: String::new(),
                direction: "R".into(),
                extra: Default::default(),
            });
            actions.truncate(count);
            t.read = actions[0].read.clone();
            t.action.write = actions[0].write.clone();
            t.action.direction = actions[0].direction.clone();
            t.action.tape_actions = if count > 1 { Some(actions) } else { None };
        }
        self.replace(Automaton::Turing(tm), "Change tape count")
    }
}

pub fn semantic_signature(machine: &Automaton) -> Value {
    let mut value = json!(machine);
    value.as_object_mut().map(|m| m.remove("meta"));
    if let Some(states) = value["states"].as_array_mut() {
        for s in states {
            if let Some(s) = s.as_object_mut() {
                for key in ["x", "y", "name", "label"] {
                    s.remove(key);
                }
            }
        }
    }
    if let Some(edges) = value["transitions"].as_array_mut() {
        for t in edges {
            if let Some(t) = t.as_object_mut() {
                t.remove("controlX");
                t.remove("controlY");
            }
        }
    }
    value
}
#[derive(Debug, Clone)]
pub struct SimulationState {
    pub input: String,
    pub trace: Vec<Value>,
    pub cursor: usize,
    pub playing: bool,
    pub speed: u32,
    pub error: Option<String>,
    pub batch_input: String,
    pub batch_results: Vec<Value>,
    runner: Option<Runner>,
    signature: Option<Value>,
}
impl Default for SimulationState {
    fn default() -> Self {
        Self {
            input: String::new(),
            trace: vec![],
            cursor: 0,
            playing: false,
            speed: 500,
            error: None,
            batch_input: String::new(),
            batch_results: vec![],
            runner: None,
            signature: None,
        }
    }
}
impl SimulationState {
    pub fn start(&mut self, machine: &Automaton) -> Result<(), String> {
        self.stop();
        let diagnostics = jauto_core::validation::validate(machine);
        if let Some(d) = diagnostics
            .iter()
            .find(|d| d.level == jauto_core::validation::DiagnosticLevel::Error)
        {
            let error = d.message.clone();
            self.error = Some(error.clone());
            return Err(error);
        }
        let kind = match machine {
            Automaton::Fa(_) => {
                if jauto_core::validation::is_deterministic(machine) {
                    RunnerKind::Dfa
                } else {
                    RunnerKind::Nfa
                }
            }
            Automaton::Pda(_) => RunnerKind::Pda,
            Automaton::Turing(_) => RunnerKind::Tm,
        };
        let runner = Runner::new(kind, &json!(machine), &self.input, TmOptions::default())
            .map_err(|e| e.to_string())?;
        self.trace.push(runner.current_step());
        self.runner = Some(runner);
        self.signature = Some(semantic_signature(machine));
        Ok(())
    }
    pub fn stop(&mut self) {
        self.playing = false;
        self.runner = None;
        self.signature = None;
        self.trace.clear();
        self.cursor = 0;
        self.error = None;
    }
    pub fn snapshot(&self) -> Option<&Value> {
        self.trace.get(self.cursor)
    }
    pub fn can_next(&self) -> bool {
        self.cursor + 1 < self.trace.len()
            || self
                .runner
                .as_ref()
                .is_some_and(|r| r.status() == jauto_simulator::Status::Running)
    }
    pub fn next(&mut self) {
        if self.cursor + 1 < self.trace.len() {
            self.cursor += 1;
            return;
        }
        if self.trace.len() > 10_000 {
            self.playing = false;
            self.runner = None;
            self.error = Some("Replay history reached the 10,000-step limit".into());
            return;
        }
        if let Some(r) = &mut self.runner
            && r.status() == jauto_simulator::Status::Running
        {
            self.trace.push(r.step());
            self.cursor = self.trace.len() - 1;
        }
        if !self.can_next() {
            self.playing = false;
        }
    }
    pub fn previous(&mut self) {
        self.playing = false;
        self.cursor = self.cursor.saturating_sub(1);
    }
    pub fn invalidate_if_changed(&mut self, machine: &Automaton) {
        if self
            .signature
            .as_ref()
            .is_some_and(|s| *s != semantic_signature(machine))
        {
            self.playing = false;
            self.runner = None;
            self.signature = None;
            self.error = Some("The machine changed. Restart the simulation.".into());
            self.batch_results.clear();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn revisions_follow_undo_and_saved_tokens_cannot_clean_later_edits() {
        let mut d = DocumentState::default();
        d.new_document(AutomatonKind::Fa);
        d.add_state(10.0, 10.0).unwrap();
        let token = d.token();
        d.mark_saved(
            token,
            SavedFile {
                name: "a.jff".into(),
                path: None,
            },
        );
        assert!(!d.is_dirty());
        d.add_state(20.0, 20.0).unwrap();
        d.undo().unwrap();
        assert!(!d.is_dirty());
        d.redo().unwrap();
        assert!(d.is_dirty());
        d.mark_saved(
            token,
            SavedFile {
                name: "a.jff".into(),
                path: None,
            },
        );
        assert!(d.is_dirty());
        d.new_document(AutomatonKind::Fa);
        assert!(!d.mark_saved(
            token,
            SavedFile {
                name: "stale.jff".into(),
                path: None
            }
        ));
        assert!(d.file_name.is_none());
    }
    #[test]
    fn inspector_flushes_on_selection_and_undo_restores_connected_edges() {
        let mut d = DocumentState::default();
        let a = d.add_state(0.0, 0.0).unwrap();
        d.draft.as_mut().unwrap().props["name"] = json!(" first 😀 ");
        let b = d.add_state(100.0, 0.0).unwrap();
        assert_eq!(graph::states(&d.automaton)[0].name, " first 😀 ");
        d.add_transition(&a, &b).unwrap();
        d.select(Some(Selection::State(a.clone()))).unwrap();
        d.delete_selection().unwrap();
        assert!(transitions(&d.automaton).is_empty());
        d.undo().unwrap();
        assert_eq!(transitions(&d.automaton).len(), 1);
    }
    #[test]
    fn tape_resize_is_one_undoable_command() {
        let mut d = DocumentState::default();
        d.new_document(AutomatonKind::Turing);
        let a = d.add_state(0.0, 0.0).unwrap();
        d.add_transition(&a, &a).unwrap();
        d.set_tapes(3).unwrap();
        assert_eq!(
            transitions(&d.automaton)[0]["tapeActions"]
                .as_array()
                .unwrap()
                .len(),
            3
        );
        d.undo().unwrap();
        let Automaton::Turing(m) = d.automaton else {
            panic!()
        };
        assert_eq!(m.tapes, 1.0);
    }
    #[test]
    fn replay_cursor_is_independent_and_layout_does_not_invalidate() {
        let mut d = DocumentState::default();
        let a = d.add_state(0.0, 0.0).unwrap();
        d.draft.as_mut().unwrap().props["isFinal"] = json!(true);
        d.add_transition(&a, &a).unwrap();
        d.draft.as_mut().unwrap().props["read"] = json!("a");
        d.flush_inspector().unwrap();
        let mut s = SimulationState {
            input: "aa".into(),
            ..Default::default()
        };
        s.start(&d.automaton).unwrap();
        s.next();
        s.next();
        assert_eq!(s.snapshot().unwrap()["status"], "accepted");
        s.previous();
        assert_eq!(s.snapshot().unwrap()["config"]["inputIndex"], 1);
        s.next();
        assert_eq!(s.trace.len(), 3);
        d.move_state(&a, 30.0, 30.0).unwrap();
        s.invalidate_if_changed(&d.automaton);
        assert!(s.error.is_none());
        d.select(Some(Selection::State(a))).unwrap();
        d.draft.as_mut().unwrap().props["isFinal"] = json!(false);
        d.flush_inspector().unwrap();
        s.invalidate_if_changed(&d.automaton);
        assert!(s.error.is_some());
    }
}
