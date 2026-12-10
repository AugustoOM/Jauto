use jauto_jff::{error::JffErrorKind, xml};
use serde_json::Value;
#[test]
fn replays_xml_contract() {
    for (i, line) in include_str!("../../../rust/jff-xml-rs/cases.jsonl")
        .lines()
        .enumerate()
    {
        let case: Value = serde_json::from_str(line).unwrap();
        match xml::evaluate_xml(case["args"][0].clone()) {
            Ok(value) => assert_eq!(value, case["ok"], "case {}", i + 1),
            Err(error) => assert_eq!(error, case["error"].as_str().unwrap(), "case {}", i + 1),
        }
    }
}
#[test]
fn native_errors_distinguish_import_from_export() {
    assert_eq!(
        xml::escape_xml("\0").unwrap_err().kind,
        JffErrorKind::Serialize
    );
    assert_eq!(
        xml::decode_entities("&unknown;").unwrap_err().kind,
        JffErrorKind::Parse
    );
}
