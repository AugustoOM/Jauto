use jauto_core::{Automaton, HistoryAction, replay_history};
use serde_json::Value;

#[test]
fn replays_the_original_command_history_recording() {
    for (index, line) in include_str!("../../../rust/history-rs/cases.jsonl")
        .lines()
        .enumerate()
    {
        let case: Value = serde_json::from_str(line).unwrap();
        let initial: Automaton = serde_json::from_value(case["args"][0].clone()).unwrap();
        let actions: Vec<HistoryAction> = serde_json::from_value(case["args"][1].clone()).unwrap();
        match replay_history(&initial, &actions) {
            Ok(frames) => assert_eq!(
                serde_json::to_value(frames).unwrap(),
                case["ok"],
                "case {}",
                index + 1
            ),
            Err(error) => {
                assert_eq!(
                    error.to_string(),
                    case["error"].as_str().unwrap(),
                    "case {}",
                    index + 1
                );
                assert_eq!(case["error_type"], "Error");
            }
        }
    }
}
