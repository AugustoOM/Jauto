use jauto_simulator::{
    blocks,
    runtime::{self, RunnerKind, TmOptions},
};
use serde_json::Value;
#[test]
fn replays_all_five_simulators_including_traces_and_errors() {
    for (i, line) in include_str!("../../../rust/simulator-rs/cases.jsonl")
        .lines()
        .enumerate()
    {
        let case: Value = serde_json::from_str(line).unwrap();
        let args = case["args"].as_array().unwrap();
        let input = args[1].as_str().unwrap().to_owned();
        let result = if case["fn"] == "runBlocks" {
            let machine = serde_json::from_value(args[0].clone()).unwrap();
            blocks::run_blocks(
                &machine,
                &input,
                args.get(2).and_then(runtime::number).unwrap_or(100000.0),
            )
            .map(|v| serde_json::to_value(v).unwrap())
            .map_err(runtime::SimulationError::bridge_message)
        } else {
            let kind = match case["fn"].as_str().unwrap() {
                "replayDFA" => RunnerKind::Dfa,
                "replayNFA" => RunnerKind::Nfa,
                "replayPDA" => RunnerKind::Pda,
                "replayTM" => RunnerKind::Tm,
                _ => panic!("Unknown export"),
            };
            let options = args
                .get(3)
                .map(|v| serde_json::from_value(v.clone()).unwrap())
                .unwrap_or_default();
            runtime::replay(
                kind,
                args[0].clone(),
                input,
                serde_json::from_value(args[2].clone()).unwrap(),
                options,
            )
            .map(|v| serde_json::to_value(v).unwrap())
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
fn typed_entrypoints_execute_official_languages() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../packages/jff/__tests__/fixtures/official");
    for (file, words) in [
        ("ex1.3a.jff", vec!["aa", "aaaabbb"]),
        ("ex5.1.jff", vec!["abb", "aabbb"]),
        ("turingAnBnCnMulti.jff", vec!["abc", "aabbcc"]),
    ] {
        let xml = std::fs::read_to_string(root.join(file)).unwrap();
        let doc = jauto_jff::parse_jff_document(&xml).unwrap();
        for word in words {
            let mut r = match &doc {
                jauto_jff::JffDocument::Fa(m) => jauto_simulator::create_nfa_runner(m, word),
                jauto_jff::JffDocument::Pda(m) => jauto_simulator::create_pda_runner(m, word),
                jauto_jff::JffDocument::Turing(m) => {
                    jauto_simulator::create_tm_runner(m, word, TmOptions::default())
                }
                _ => panic!("Unexpected fixture"),
            }
            .unwrap();
            let result = r.run(1000.0).unwrap();
            assert!(result["accepted"].as_bool().unwrap(), "{file} {word}");
        }
    }
    let xml = std::fs::read_to_string(root.join("asfirst.jff")).unwrap();
    let m = jauto_jff::parse_turing_block_jff(&xml).unwrap();
    assert_eq!(
        jauto_simulator::run_turing_block_machine(&m, "abab", 1000.0)
            .unwrap()
            .outcome,
        "accepted"
    );
}
