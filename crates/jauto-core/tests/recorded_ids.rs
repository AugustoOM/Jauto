use jauto_core::{IdAction, replay_ids};
use serde_json::Value;

#[test]
fn replays_the_original_id_allocation_recording() {
    let corpus = include_str!("../../../rust/ids-rs/cases.jsonl");
    for (index, line) in corpus.lines().enumerate() {
        let case: Value = serde_json::from_str(line).unwrap();
        let actions: Vec<IdAction> = serde_json::from_value(case["args"][0].clone()).unwrap();
        let result = serde_json::to_value(replay_ids(&actions).unwrap()).unwrap();
        assert_eq!(result, case["ok"], "case {}", index + 1);
    }
}
