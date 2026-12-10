use super::{alphabets::*, graph::*, models::*, validation::*};
use serde::Serialize;
use serde_json::Value;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GraphInspection {
    pub state: Option<AutomatonState>,
    pub found_state: Option<AutomatonState>,
    pub outgoing: Vec<Value>,
    pub incoming: Vec<Value>,
    pub alphabet: Vec<String>,
    pub input_alphabet: Vec<String>,
    pub stack_alphabet: Option<Vec<String>>,
    pub tape_alphabet: Option<Vec<String>>,
    pub has_initial_state: bool,
    pub initial_state: Option<AutomatonState>,
    pub deterministic: bool,
    pub complete: bool,
    pub unreachable: bool,
    pub structure: Vec<ValidationDiagnostic>,
    pub diagnostics: Vec<ValidationDiagnostic>,
}

pub fn inspect_graph(
    automaton: &Automaton,
    state_id: &str,
) -> Result<GraphInspection, serde_json::Error> {
    fn edges<A: Serialize>(
        data: &AutomatonData<Transition<A>>,
        id: &str,
    ) -> Result<(Vec<Value>, Vec<Value>), serde_json::Error> {
        Ok((
            get_transitions_from(data, id)
                .into_iter()
                .map(serde_json::to_value)
                .collect::<Result<_, _>>()?,
            get_transitions_to(data, id)
                .into_iter()
                .map(serde_json::to_value)
                .collect::<Result<_, _>>()?,
        ))
    }
    let (outgoing, incoming) = match automaton {
        Automaton::Fa(a) => edges(a, state_id)?,
        Automaton::Pda(a) => edges(a, state_id)?,
        Automaton::Turing(a) => edges(&a.automaton, state_id)?,
    };
    Ok(GraphInspection {
        state: get_state_by_id(automaton, state_id).cloned(),
        found_state: find_state(automaton, |state| state.id == state_id).cloned(),
        outgoing,
        incoming,
        alphabet: get_alphabet(automaton),
        input_alphabet: get_input_alphabet(automaton),
        stack_alphabet: match automaton {
            Automaton::Pda(a) => Some(get_stack_alphabet(a)),
            _ => None,
        },
        tape_alphabet: match automaton {
            Automaton::Turing(a) => Some(get_tape_alphabet(a)),
            _ => None,
        },
        has_initial_state: has_initial_state(automaton),
        initial_state: get_initial_state(automaton).cloned(),
        deterministic: is_deterministic(automaton),
        complete: is_complete(automaton),
        unreachable: has_unreachable_states(automaton),
        structure: validate_structure(automaton),
        diagnostics: validate(automaton),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn state(id: &str, initial: bool) -> Value {
        json!({"id":id,"name":id,"x":0,"y":0,"isInitial":initial,"isFinal":false})
    }

    #[test]
    fn removal_keeps_input_and_unrelated_edge_order() {
        let value = json!({"kind":"fa","states":[state("0",true),state("1",false),state("2",false)],"transitions":[
            {"id":"keep","from":"0","to":"2","read":"a"},{"id":"drop","from":"1","to":"0","read":""},
            {"id":"last","from":"2","to":"0","read":"b"}]});
        let automaton: Automaton = serde_json::from_value(value.clone()).unwrap();
        let action = GraphAction::RemoveState {
            state_id: "1".into(),
        };
        let result = edit_graph(&automaton, &action).unwrap();
        assert_eq!(states(&automaton).len(), 3);
        assert_eq!(
            states(&result)
                .iter()
                .map(|s| s.id.as_str())
                .collect::<Vec<_>>(),
            ["0", "2"]
        );
        assert_eq!(
            inspect_graph(&result, "0").unwrap().outgoing[0]["id"],
            "keep"
        );
        assert_eq!(serde_json::to_value(automaton).unwrap(), value);
    }

    #[test]
    fn duplicate_add_reports_the_original_message() {
        let automaton: Automaton = serde_json::from_value(
            json!({"kind":"fa","states":[state("0",true)],"transitions":[]}),
        )
        .unwrap();
        let action = GraphAction::AddState {
            state: states(&automaton)[0].clone(),
        };
        assert_eq!(
            edit_graph(&automaton, &action).unwrap_err().to_string(),
            "State ID already exists: 0"
        );
    }

    #[test]
    fn separates_whole_labels_from_ordered_code_points() {
        let automaton: Automaton = serde_json::from_value(json!({"kind":"fa","states":[state("0",true)],"transitions":[{"id":"t","from":"0","to":"0","read":"ab😀a"}]})).unwrap();
        let inspection = inspect_graph(&automaton, "0").unwrap();
        assert_eq!(inspection.alphabet, ["ab😀a"]);
        assert_eq!(inspection.input_alphabet, ["a", "b", "😀"]);
        assert!(!inspection.complete);
    }

    #[test]
    fn blank_aliases_conflict_and_multitape_is_not_complete() {
        let mut automaton: Automaton = serde_json::from_value(
            json!({"kind":"turing","tapes":1,"states":[state("0",true)],"transitions":[
            {"id":"empty","from":"0","to":"0","read":"","write":"","move":"R"},
            {"id":"blank","from":"0","to":"0","read":"□","write":"","move":"L"}]}),
        )
        .unwrap();
        assert!(!is_deterministic(&automaton));
        assert!(is_complete(&automaton));
        if let Automaton::Turing(machine) = &mut automaton {
            machine.tapes = 2.0;
        }
        assert!(!is_complete(&automaton));
        assert_eq!(validate_structure(&automaton).len(), 2);
    }
}
