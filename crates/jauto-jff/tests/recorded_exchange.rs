use jauto_jff::{
    ParseSession, exchange::evaluate_jff, parse_jff_document, serialize_jff_document,
    tree::validate_export,
};
use serde_json::{Value, json};
#[test]
fn replays_all_document_families_and_exact_xml() {
    for (i, line) in include_str!("../../../rust/jff-exchange-rs/cases.jsonl")
        .lines()
        .enumerate()
    {
        let case: Value = serde_json::from_str(line).unwrap();
        match evaluate_jff(case["args"][0].clone()) {
            Ok(value) => assert_eq!(value, case["ok"], "case {}", i + 1),
            Err(error) => assert_eq!(error, case["error"].as_str().unwrap(), "case {}", i + 1),
        }
    }
}
#[test]
fn typed_api_preserves_official_fixtures_and_passes_an_independent_xml_parser() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../packages/jff/__tests__/fixtures/official");
    let mut count = 0;
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|ext| ext != "jff") {
            continue;
        }
        let xml = std::fs::read_to_string(&path).unwrap();
        let document = parse_jff_document(&xml).unwrap();
        let serialized = serialize_jff_document(&document).unwrap();
        validate_export(&serialized).unwrap();
        let oracle = evaluate_jff(json!({"action":"round-trip","xml":xml})).unwrap();
        assert_eq!(
            serialized,
            oracle["xml"].as_str().unwrap(),
            "{}",
            path.display()
        );
        assert_eq!(
            serde_json::to_value(document).unwrap(),
            oracle["document"],
            "{}",
            path.display()
        );
        parse_jff_document(&serialized).unwrap();
        count += 1;
    }
    assert_eq!(count, 13);
}
#[test]
fn typed_session_exposes_warnings_and_resets_counters() {
    let xml = "<structure><type>fa</type><automaton><state id=\"0\"/><transition><from>0</from><to>0</to><read/></transition></automaton></structure>";
    let mut session = ParseSession::default();
    let a = session.parse_jff(xml).unwrap();
    assert_eq!(a.warnings.len(), 1);
    assert_eq!(session.fa, 1);
    session.reset();
    assert_eq!(session.fa, 0);
    let b = session.parse_jff(xml).unwrap();
    assert_eq!(
        serde_json::to_value(a).unwrap(),
        serde_json::to_value(b).unwrap()
    );
}

#[test]
fn jauto_round_trips_all_eight_tape_counts() {
    for tapes in 1..=8 {
        let actions: Vec<_> = (0..tapes)
            .map(|i| json!({"read":format!("{i}"),"write":"","move":"S"}))
            .collect();
        let document:jauto_jff::JffDocument=serde_json::from_value(json!({"kind":"turing","tapes":tapes,"states":[{"id":"0","name":"q0","x":0,"y":0,"isInitial":true,"isFinal":true}],"transitions":[{"id":"t0","from":"0","to":"0","read":"0","write":"","move":"S", "tapeActions":actions}]})).unwrap();
        let xml = serialize_jff_document(&document).unwrap();
        let reopened = serde_json::to_value(parse_jff_document(&xml).unwrap()).unwrap();
        assert_eq!(reopened["tapes"], tapes);
        if tapes > 1 {
            assert_eq!(reopened["transitions"][0]["tapeActions"], json!(actions));
        }
    }
}

#[test]
fn numeric_export_ids_preserve_existing_ids_and_remap_endpoints() {
    let ids = ["s0", "s1", "0", "state-custom"];
    let states: Vec<_> = ids
        .iter()
        .enumerate()
        .map(|(i, id)| json!({"id":id,"name":id,"x":0,"y":0,"isInitial":i==0,"isFinal":i==3}))
        .collect();
    let transitions: Vec<_> = (0..3)
        .map(|i| json!({"id":format!("t{i}"),"from":ids[i],"to":ids[i+1],"read":"a"}))
        .collect();
    let document =
        serde_json::from_value(json!({"kind":"fa","states":states,"transitions":transitions}))
            .unwrap();
    let xml = serialize_jff_document(&document).unwrap();
    let tree = roxmltree::Document::parse(&xml).unwrap();
    let exported: Vec<_> = tree
        .descendants()
        .filter(|n| n.has_tag_name("state"))
        .map(|n| n.attribute("id").unwrap())
        .collect();
    assert_eq!(exported, ["1", "2", "0", "3"]);
    let endpoints: Vec<_> = tree
        .descendants()
        .filter(|n| n.has_tag_name("transition"))
        .map(|n| {
            let value = |name| {
                n.children()
                    .find(|c| c.has_tag_name(name))
                    .unwrap()
                    .text()
                    .unwrap()
                    .to_owned()
            };
            (value("from"), value("to"))
        })
        .collect();
    assert_eq!(
        endpoints,
        [
            ("1".into(), "2".into()),
            ("2".into(), "0".into()),
            ("0".into(), "3".into())
        ]
    );
}

#[test]
fn typed_block_entrypoints_preserve_the_official_embedded_machine() {
    let xml = include_str!("../../../packages/jff/__tests__/fixtures/official/asfirst.jff");
    let machine = jauto_jff::parse_turing_block_jff(xml).unwrap();
    let exported = jauto_jff::serialize_turing_block_jff(&machine).unwrap();
    let reopened = jauto_jff::parse_turing_block_jff(&exported).unwrap();
    assert_eq!(machine.states.len(), reopened.states.len());
    assert!(reopened.states.iter().all(|s| s.block.is_some()));
}
