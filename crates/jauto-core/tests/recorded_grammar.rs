mod support;
use jauto_core::grammar::{self, Grammar};
use serde_json::Value;
#[test]
fn replays_grammar_cases() {
    for (i, line) in include_str!("../../../rust/grammar-rs/cases.jsonl")
        .lines()
        .enumerate()
    {
        let case: Value = serde_json::from_str(line).unwrap();
        let g: Grammar = serde_json::from_value(case["args"][0].clone()).unwrap();
        let result = match case["fn"].as_str().unwrap() {
            "classifyGrammar" => Ok(Value::String(grammar::classify_grammar(&g).as_str().into())),
            "recognizeCYK" => grammar::recognize_cyk(&g, case["args"][1].as_str().unwrap())
                .map(Value::Bool)
                .map_err(|e| e.to_string()),
            "recognizeContextFree" => grammar::recognize_context_free(
                &g,
                case["args"][1].as_str().unwrap(),
                support::number(&case["args"][2], 100_000.0),
            )
            .map(Value::Bool)
            .map_err(|e| e.to_string()),
            _ => panic!("unknown function"),
        };
        support::check(result, &case, i);
    }
}
