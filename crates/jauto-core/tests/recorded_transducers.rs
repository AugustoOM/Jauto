use jauto_core::transducers::{Transducer, run_transducer};
use serde_json::Value;
#[test]
fn replays_transducer_cases() {
    for (i, line) in include_str!("../../../rust/transducers-rs/cases.jsonl")
        .lines()
        .enumerate()
    {
        let case: Value = serde_json::from_str(line).unwrap();
        let machine: Transducer = serde_json::from_value(case["args"][0].clone()).unwrap();
        match run_transducer(&machine, case["args"][1].as_str().unwrap()) {
            Ok(result) => assert_eq!(
                serde_json::to_value(result).unwrap(),
                case["ok"],
                "case {}",
                i + 1
            ),
            Err(error) => {
                assert_eq!(error, case["error"].as_str().unwrap(), "case {}", i + 1);
                assert_eq!(case["error_type"], "Error");
            }
        }
    }
}
