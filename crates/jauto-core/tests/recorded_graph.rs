use jauto_core::{
    Automaton,
    graph::{GraphAction, edit_graph},
    inspection::inspect_graph,
};
use serde_json::Value;

#[test]
fn replays_the_original_graph_alphabet_and_validation_recording() {
    for (index, line) in include_str!("../../../rust/graph-rs/cases.jsonl")
        .lines()
        .enumerate()
    {
        let case: Value = serde_json::from_str(line).unwrap();
        let automaton: Automaton = serde_json::from_value(case["args"][0].clone()).unwrap();
        let result: Result<Value, String> = match case["fn"].as_str().unwrap() {
            "editGraph" => {
                let action: GraphAction = serde_json::from_value(case["args"][1].clone()).unwrap();
                edit_graph(&automaton, &action)
                    .map(|a| serde_json::to_value(a).unwrap())
                    .map_err(|e| e.to_string())
            }
            "inspectGraph" => Ok(serde_json::to_value(
                inspect_graph(&automaton, case["args"][1].as_str().unwrap()).unwrap(),
            )
            .unwrap()),
            other => panic!("unexpected corpus function: {other}"),
        };
        match result {
            Ok(value) => assert_eq!(value, case["ok"], "case {}", index + 1),
            Err(message) => {
                assert_eq!(
                    message,
                    case["error"].as_str().unwrap(),
                    "case {}",
                    index + 1
                );
                assert_eq!(case["error_type"], "Error");
            }
        }
    }
}
