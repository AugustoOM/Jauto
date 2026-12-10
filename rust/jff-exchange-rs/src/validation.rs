use super::{alphabets::*, graph::*, models::*};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DiagnosticLevel {
    Error,
    Warning,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ValidationDiagnostic {
    pub level: DiagnosticLevel,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub state_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transition_id: Option<String>,
}

fn diagnostic(
    level: DiagnosticLevel,
    message: impl Into<String>,
    state_id: Option<&str>,
    transition_id: Option<&str>,
) -> ValidationDiagnostic {
    ValidationDiagnostic {
        level,
        message: message.into(),
        state_id: state_id.map(str::to_owned),
        transition_id: transition_id.map(str::to_owned),
    }
}
fn error(
    message: impl Into<String>,
    state_id: Option<&str>,
    transition_id: Option<&str>,
) -> ValidationDiagnostic {
    diagnostic(DiagnosticLevel::Error, message, state_id, transition_id)
}

pub fn has_initial_state(automaton: &Automaton) -> bool {
    states(automaton).iter().any(|s| s.is_initial)
}
pub fn get_initial_state(automaton: &Automaton) -> Option<&AutomatonState> {
    find_state(automaton, |s| s.is_initial)
}

pub fn is_deterministic(automaton: &Automaton) -> bool {
    match automaton {
        Automaton::Fa(a) => a.states.iter().all(|state| {
            let transitions = get_transitions_from(a, &state.id);
            transitions.iter().all(|t| !t.read.is_empty())
                && !overlapping(&transitions, |left, right| {
                    prefix_overlap(&left.read, &right.read)
                })
        }),
        Automaton::Pda(a) => a.states.iter().all(|state| {
            !overlapping(&get_transitions_from(a, &state.id), |left, right| {
                prefix_overlap(&left.read, &right.read)
                    && prefix_overlap(&left.action.pop, &right.action.pop)
            })
        }),
        Automaton::Turing(a) => a.automaton.states.iter().all(|state| {
            let transitions = get_transitions_from(&a.automaton, &state.id);
            !transitions.iter().any(|t| {
                transitions
                    .iter()
                    .any(|other| other.id != t.id && tm_read_key(other) == tm_read_key(t))
            })
        }),
    }
}

fn overlapping<A>(
    transitions: &[&Transition<A>],
    compare: impl Fn(&Transition<A>, &Transition<A>) -> bool,
) -> bool {
    for (index, left) in transitions.iter().enumerate() {
        for right in &transitions[index + 1..] {
            if compare(left, right) {
                return true;
            }
        }
    }
    false
}
fn prefix_overlap(left: &str, right: &str) -> bool {
    left.starts_with(right) || right.starts_with(left)
}
fn tm_read_key(t: &TmTransition) -> String {
    match &t.action.tape_actions {
        Some(actions) => actions
            .iter()
            .map(|a| blank(&a.read))
            .collect::<Vec<_>>()
            .join("\0"),
        None => blank(&t.read).to_owned(),
    }
}

pub fn is_complete(automaton: &Automaton) -> bool {
    match automaton {
        Automaton::Fa(a) => {
            let alphabet = get_input_alphabet(automaton);
            a.states.iter().all(|state| {
                alphabet.iter().all(|symbol| {
                    get_transitions_from(a, &state.id)
                        .iter()
                        .any(|t| t.read.starts_with(symbol))
                })
            })
        }
        Automaton::Pda(a) => {
            let input = get_input_alphabet(automaton);
            let stack = get_stack_alphabet(a);
            !input.is_empty()
                && a.states.iter().all(|state| {
                    let transitions = get_transitions_from(a, &state.id);
                    input.iter().all(|input| {
                        stack.iter().all(|stack| {
                            transitions.iter().any(|t| {
                                (t.read.is_empty() || t.read.starts_with(input))
                                    && (t.action.pop.is_empty() || t.action.pop.starts_with(stack))
                            })
                        })
                    })
                })
        }
        Automaton::Turing(a) => {
            a.tapes == 1.0
                && a.automaton.states.iter().all(|state| {
                    let transitions = get_transitions_from(&a.automaton, &state.id);
                    get_tape_alphabet(a)
                        .iter()
                        .all(|symbol| transitions.iter().any(|t| blank(&t.read) == symbol))
                })
        }
    }
}

pub fn has_unreachable_states(automaton: &Automaton) -> bool {
    fn check<A>(a: &AutomatonData<Transition<A>>) -> bool {
        let Some(initial) = a.states.iter().find(|s| s.is_initial) else {
            return !a.states.is_empty();
        };
        let mut reachable = HashSet::new();
        let mut queue = vec![initial.id.as_str()];
        while let Some(current) = queue.pop() {
            if !reachable.insert(current) {
                continue;
            }
            for t in &a.transitions {
                if t.from == current && !reachable.contains(t.to.as_str()) {
                    queue.push(&t.to);
                }
            }
        }
        a.states.iter().any(|s| !reachable.contains(s.id.as_str()))
    }
    match automaton {
        Automaton::Fa(a) => check(a),
        Automaton::Pda(a) => check(a),
        Automaton::Turing(a) => check(&a.automaton),
    }
}

pub fn validate_structure(automaton: &Automaton) -> Vec<ValidationDiagnostic> {
    fn base<A>(a: &AutomatonData<Transition<A>>) -> Vec<ValidationDiagnostic> {
        let mut diagnostics = vec![];
        let mut state_ids = HashSet::new();
        for state in &a.states {
            if state.id.is_empty() || state_ids.contains(state.id.as_str()) {
                diagnostics.push(error(
                    format!("Duplicate or empty state ID: \"{}\"", state.id),
                    Some(&state.id),
                    None,
                ));
            }
            state_ids.insert(state.id.as_str());
            if !state.x.is_finite() || !state.y.is_finite() {
                diagnostics.push(error(
                    "State coordinates must be finite numbers",
                    Some(&state.id),
                    None,
                ));
            }
        }
        if a.states.iter().filter(|s| s.is_initial).count() > 1 {
            diagnostics.push(error("Multiple initial states defined", None, None));
        }
        let mut transition_ids = HashSet::new();
        for t in &a.transitions {
            if t.id.is_empty() || !transition_ids.insert(t.id.as_str()) {
                diagnostics.push(error(
                    format!("Duplicate or empty transition ID: \"{}\"", t.id),
                    None,
                    Some(&t.id),
                ));
            }
            for (role, id) in [("source", &t.from), ("target", &t.to)] {
                if !state_ids.contains(id.as_str()) {
                    diagnostics.push(error(
                        format!("Transition references missing {role} state \"{id}\""),
                        None,
                        Some(&t.id),
                    ));
                }
            }
        }
        diagnostics
    }
    let mut diagnostics = match automaton {
        Automaton::Fa(a) => base(a),
        Automaton::Pda(a) => base(a),
        Automaton::Turing(a) => base(&a.automaton),
    };
    if let Automaton::Turing(a) = automaton {
        if !a.tapes.is_finite() || a.tapes.fract() != 0.0 || a.tapes < 1.0 {
            diagnostics.push(error("Tape count must be a positive integer", None, None));
        }
        for t in &a.automaton.transitions {
            let primary = (&t.read, &t.action.write, &t.action.direction);
            let actions = t
                .action
                .tape_actions
                .as_ref()
                .map(|actions| {
                    actions
                        .iter()
                        .map(|action| (&action.read, &action.write, &action.direction))
                        .collect::<Vec<_>>()
                })
                .unwrap_or_else(|| vec![primary]);
            if actions.len() as f64 != a.tapes {
                diagnostics.push(error(
                    "TM transition action count must match the tape count",
                    None,
                    Some(&t.id),
                ));
            }
            if actions.first().is_some_and(|first| *first != primary) {
                diagnostics.push(error(
                    "TM primary transition fields must match tape 1",
                    None,
                    Some(&t.id),
                ));
            }
            if actions
                .iter()
                .any(|(_, _, direction)| !["L", "R", "S"].contains(&direction.as_str()))
            {
                diagnostics.push(error("TM movement must be L, R or S", None, Some(&t.id)));
            }
        }
    }
    diagnostics
}

pub fn validate(automaton: &Automaton) -> Vec<ValidationDiagnostic> {
    let mut result = validate_structure(automaton);
    if !has_initial_state(automaton) {
        result.push(error("No initial state defined", None, None));
    }
    if !states(automaton).iter().any(|s| s.is_final) {
        result.push(diagnostic(
            DiagnosticLevel::Warning,
            "No accepting (final) states defined",
            None,
            None,
        ));
    }
    if has_unreachable_states(automaton) {
        result.push(diagnostic(
            DiagnosticLevel::Warning,
            "Automaton has unreachable states",
            None,
            None,
        ));
    }
    result
}
