use jauto_core::{Automaton, fa};
use serde_json::Value;
#[test]
fn replays_fa_transformations() {
    for (i, line) in include_str!("../../../rust/fa-rs/cases.jsonl")
        .lines()
        .enumerate()
    {
        let case: Value = serde_json::from_str(line).unwrap();
        let Automaton::Fa(input) = serde_json::from_value(case["args"][0].clone()).unwrap() else {
            panic!("not FA")
        };
        let result = match case["fn"].as_str().unwrap() {
            "determinize" => {
                fa::determinize(&input).map(|a| serde_json::to_value(Automaton::Fa(a)).unwrap())
            }
            "minimizeDFA" => {
                fa::minimize_dfa(&input).map(|a| serde_json::to_value(Automaton::Fa(a)).unwrap())
            }
            "finiteAutomatonToRegularExpression" => {
                fa::finite_automaton_to_regular_expression(&input).map(Value::String)
            }
            _ => panic!("unknown function"),
        };
        match result {
            Ok(value) => assert_eq!(value, case["ok"], "case {}", i + 1),
            Err(error) => assert_eq!(error, case["error"].as_str().unwrap(), "case {}", i + 1),
        }
    }
}
