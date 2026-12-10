use jauto_simulator::{batch, runtime};
use serde_json::Value;
#[test]
fn replays_batch_summaries_and_scalar_acceptance() {
    for (i, line) in include_str!("../../../rust/simulator-batch-rs/cases.jsonl")
        .lines()
        .enumerate()
    {
        let case: Value = serde_json::from_str(line).unwrap();
        let args = case["args"].as_array().unwrap();
        let result = if case["fn"] == "runBatch" {
            batch::run_batch(&serde_json::from_value(args[0].clone()).unwrap())
                .map(|v| serde_json::to_value(v).unwrap())
                .map_err(runtime::SimulationError::bridge_message)
        } else {
            batch::accept_dfa(
                args[0].clone(),
                args[1].as_str().unwrap().into(),
                args.get(2).and_then(runtime::number),
            )
            .map(Value::Bool)
        };
        match result {
            Ok(value) => assert_eq!(value, case["ok"], "case {}", i + 1),
            Err(error) => assert_eq!(
                error.strip_prefix("RangeError: ").unwrap_or(&error),
                case["error"].as_str().unwrap(),
                "case {}",
                i + 1
            ),
        }
    }
}
#[test]
fn batch_resets_each_word_and_keeps_configuration_limits_explicit() {
    let states = serde_json::json!([{"id":"0","isInitial":true,"isFinal":false},{"id":"1","isInitial":false,"isFinal":true}]);
    let machine = serde_json::json!({"states":states,"transitions":[{"id":"a","from":"0","to":"1","read":"a"}]});
    let request = serde_json::from_value(
        serde_json::json!({"kind":"dfa","machine":machine,"inputs":["a","b","a"],"maxSteps":1}),
    )
    .unwrap();
    let results = batch::run_batch(&request).unwrap();
    assert_eq!(
        results
            .iter()
            .map(|r| r["accepted"].as_bool().unwrap())
            .collect::<Vec<_>>(),
        [true, false, true]
    );
    let transitions:Vec<_>=(0..1001).map(|i|serde_json::json!({"id":i.to_string(),"from":"0","to":"1","read":"","pop":"","push":i.to_string()})).collect();
    let request=serde_json::from_value(serde_json::json!({"kind":"pda","machine":{"states":states,"transitions":transitions},"inputs":["a","b"],"maxSteps":1})).unwrap();
    for result in batch::run_batch(&request).unwrap() {
        assert_eq!(result["outcome"], "incomplete");
        assert_eq!(result["incompleteReason"], "configuration-limit");
    }
}
