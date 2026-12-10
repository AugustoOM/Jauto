use jauto_core::l_system::evaluate_l_system;
use serde_json::Value;
#[test]
fn replays_lsystem_cases() {
    for (i, line) in include_str!("../../../rust/lsystem-rs/cases.jsonl")
        .lines()
        .enumerate()
    {
        let case: Value = serde_json::from_str(line).unwrap();
        match evaluate_l_system(case["args"][0].clone()) {
            Ok(result) => assert_eq!(
                serde_json::to_value(result).unwrap(),
                case["ok"],
                "case {}",
                i + 1
            ),
            Err(error) => {
                assert_eq!(
                    error.strip_prefix("RangeError: ").unwrap_or(&error),
                    case["error"].as_str().unwrap(),
                    "case {}",
                    i + 1
                );
                assert_eq!(case["error_type"], "RangeError");
            }
        }
    }
}
