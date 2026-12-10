mod support;
use jauto_core::pumping::*;
use serde_json::Value;
#[test]
fn replays_pumping_cases() {
    for (i, line) in include_str!("../../../rust/pumping-rs/cases.jsonl")
        .lines()
        .enumerate()
    {
        let case: Value = serde_json::from_str(line).unwrap();
        let args = &case["args"];
        let result = match case["fn"].as_str().unwrap() {
            "validateRegularPumping" => Ok(Value::Bool(validate_regular_pumping(
                args[0].as_str().unwrap(),
                support::number(&args[1], f64::NAN),
                &serde_json::from_value(args[2].clone()).unwrap(),
            ))),
            "validateContextFreePumping" => Ok(Value::Bool(validate_context_free_pumping(
                args[0].as_str().unwrap(),
                support::number(&args[1], f64::NAN),
                &serde_json::from_value(args[2].clone()).unwrap(),
            ))),
            "pumpRegular" => pump_regular(
                &serde_json::from_value(args[0].clone()).unwrap(),
                support::number(&args[1], f64::NAN),
            )
            .map(Value::String),
            "pumpContextFree" => pump_context_free(
                &serde_json::from_value(args[0].clone()).unwrap(),
                support::number(&args[1], f64::NAN),
            )
            .map(Value::String),
            _ => panic!("unknown function"),
        };
        support::check(result, &case, i);
    }
}
