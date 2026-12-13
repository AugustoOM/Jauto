use super::*;
fn machine(kind: &str) -> Value {
    json!({"kind":kind,"tapes":1,"states":[{"id":"0","isInitial":true,"isFinal":false},{"id":"1","isInitial":false,"isFinal":true}],"transitions":[{"id":"t","from":"0","to":"1","read":"a","pop":"","push":"","write":"a","move":"R"}]})
}
#[test]
fn long_dfa_keeps_the_complete_witness_and_terminal_step_is_stable() {
    let m = json!({"kind":"fa","states":[{"id":"q0","isInitial":true,"isFinal":true}],"transitions":[{"id":"loop","from":"q0","to":"q0","read":"a"}]});
    let mut runner = Runner::new(
        RunnerKind::Dfa,
        &m,
        &"a".repeat(10000),
        TmOptions::default(),
    )
    .unwrap();
    for i in 1..10000 {
        let step = runner.step();
        assert_eq!(step["stepIndex"], i);
        assert_eq!(step["status"], "running");
    }
    let step = runner.step();
    assert_eq!(step["config"]["inputIndex"], 10000);
    assert_eq!(step["status"], "accepted");
    assert_eq!(
        step["acceptingPath"].as_array().unwrap(),
        &vec![json!("loop"); 10000]
    );
    let terminal = runner.step();
    assert_eq!(terminal["stepIndex"], 10000);
    assert_eq!(terminal["acceptingPath"], step["acceptingPath"]);
}
#[test]
fn cancellation_reset_and_budget_are_distinct() {
    let mut r = Runner::new(RunnerKind::Dfa, &machine("fa"), "a", TmOptions::default()).unwrap();
    assert_eq!(r.run(0.0).unwrap()["incompleteReason"], "step-limit");
    assert_eq!(r.run(-1.0).unwrap_err().kind, ErrorKind::InvalidBudget);
    r.cancel();
    assert_eq!(r.status(), Status::Canceled);
    r.reset();
    assert_eq!(r.step()["acceptingPath"], json!(["t"]));
    assert_eq!(r.current_step()["transitionIds"], json!([]));
}
#[test]
fn tape_cells_preserve_surrogates_while_input_offsets_count_utf16() {
    let mut m = machine("fa");
    m["transitions"][0]["read"] = json!("😀");
    let mut r = Runner::new(RunnerKind::Dfa, &m, "😀", TmOptions::default()).unwrap();
    assert_eq!(r.step()["config"]["inputIndex"], 2);
    let r = Runner::new(
        RunnerKind::Tm,
        &machine("turing"),
        "😀",
        TmOptions::default(),
    )
    .unwrap();
    assert_eq!(
        r.current_config()["tape"],
        json!([{"$utf16":[55357]},{"$utf16":[56832]}])
    );
}
#[test]
fn pda_overflow_keeps_frontier_and_cancel_overrides_status_but_not_accepted_getter() {
    let mut m = machine("pda");
    m["transitions"]=json!((0..1001).map(|i|json!({"id":i.to_string(),"from":"0","to":"1","read":"","pop":"","push":i.to_string()})).collect::<Vec<_>>());
    let mut r = Runner::new(RunnerKind::Pda, &m, "a", TmOptions::default()).unwrap();
    let step = r.step();
    assert_eq!(step["stepIndex"], 0);
    assert_eq!(step["configurations"].as_array().unwrap().len(), 1);
    assert_eq!(
        r.run(1.0).unwrap()["incompleteReason"],
        "configuration-limit"
    );
    let mut r = Runner::new(RunnerKind::Pda, &machine("pda"), "a", TmOptions::default()).unwrap();
    r.step();
    r.cancel();
    assert_eq!(r.status(), Status::Canceled);
    assert!(r.is_accepted());
}
#[test]
fn summaries_match_full_runs_without_retaining_steps() {
    for kind in [
        RunnerKind::Dfa,
        RunnerKind::Nfa,
        RunnerKind::Pda,
        RunnerKind::Tm,
    ] {
        for input in ["", "a", "b"] {
            let mut a = Runner::new(kind, &machine("fa"), input, TmOptions::default()).unwrap();
            let mut b = a.clone();
            let mut result = a.run(12.0).unwrap();
            result.as_object_mut().unwrap().remove("steps");
            assert_eq!(result, b.run_summary(12.0).unwrap());
        }
    }
}
