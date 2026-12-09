use jauto_core::{AutomatonKind, create_empty_automaton};
use serde_json::{Value, json};

#[test]
fn replays_the_original_typescript_recording() {
    let corpus = include_str!("../../../rust/models-rs/cases.jsonl");
    for (index, line) in corpus.lines().enumerate() {
        let case: Value = serde_json::from_str(line).unwrap();
        let result = match serde_json::from_value::<AutomatonKind>(case["args"][0].clone()) {
            Ok(kind) => serde_json::to_value(create_empty_automaton(kind)).unwrap(),
            // The verification shim preserves the JS fallthrough for out-of-type strings.
            Err(_) => json!({"$undefined": true}),
        };
        assert_eq!(result, case["ok"], "case {}", index + 1);
    }
}
