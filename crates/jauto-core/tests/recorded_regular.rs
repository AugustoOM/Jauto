use jauto_core::regular::evaluate_regular;
use serde_json::Value;

#[test]
fn replays_regular_expression_cases() {
    for (i, line) in include_str!("../../../rust/regular-rs/cases.jsonl")
        .lines()
        .enumerate()
    {
        let case: Value = serde_json::from_str(line).unwrap();
        match evaluate_regular(case["args"][0].clone()) {
            Ok(value) => assert_eq!(value, case["ok"], "case {}", i + 1),
            Err(error) => assert_eq!(error, case["error"].as_str().unwrap(), "case {}", i + 1),
        }
    }
}
