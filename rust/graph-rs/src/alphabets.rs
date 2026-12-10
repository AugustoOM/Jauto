use super::models::*;
use std::collections::HashSet;

#[derive(Default)]
struct Alphabet {
    symbols: Vec<String>,
    seen: HashSet<String>,
}
impl Alphabet {
    fn insert(&mut self, symbol: &str) {
        if self.seen.insert(symbol.to_owned()) {
            self.symbols.push(symbol.to_owned());
        }
    }
    fn characters(&mut self, value: &str) {
        for symbol in value.chars() {
            self.insert(&symbol.to_string());
        }
    }
}

pub fn get_alphabet(automaton: &Automaton) -> Vec<String> {
    let mut result = Alphabet::default();
    match automaton {
        Automaton::Fa(data) => {
            for t in &data.transitions {
                if !t.read.is_empty() {
                    result.insert(&t.read);
                }
            }
        }
        Automaton::Pda(data) => {
            for t in &data.transitions {
                for value in [&t.read, &t.action.pop, &t.action.push] {
                    if !value.is_empty() {
                        result.insert(value);
                    }
                }
            }
        }
        Automaton::Turing(data) => {
            for t in &data.automaton.transitions {
                for value in [&t.read, &t.action.write] {
                    if !value.is_empty() {
                        result.insert(value);
                    }
                }
            }
        }
    }
    result.symbols
}

pub fn get_input_alphabet(automaton: &Automaton) -> Vec<String> {
    fn collect<A>(data: &AutomatonData<Transition<A>>) -> Vec<String> {
        let mut result = Alphabet::default();
        for t in &data.transitions {
            result.characters(&t.read);
        }
        result.symbols
    }
    match automaton {
        Automaton::Fa(a) => collect(a),
        Automaton::Pda(a) => collect(a),
        Automaton::Turing(a) => collect(&a.automaton),
    }
}

pub fn get_stack_alphabet(automaton: &PushdownAutomaton) -> Vec<String> {
    let mut result = Alphabet::default();
    result.insert("Z");
    for t in &automaton.transitions {
        result.characters(&t.action.pop);
        result.characters(&t.action.push);
    }
    result.symbols
}

pub fn get_tape_alphabet(machine: &TuringMachine) -> Vec<String> {
    let mut result = Alphabet::default();
    result.insert("□");
    for t in &machine.automaton.transitions {
        match &t.action.tape_actions {
            Some(actions) => {
                for action in actions {
                    result.characters(blank(&action.read));
                    result.characters(blank(&action.write));
                }
            }
            None => {
                result.characters(blank(&t.read));
                result.characters(blank(&t.action.write));
            }
        }
    }
    result.symbols
}

pub(crate) fn blank(value: &str) -> &str {
    if value.is_empty() { "□" } else { value }
}
