use super::{
    automata::{ParseSession, parse_automaton},
    blocks::{parse_blocks, serialize_blocks},
    documents::{parse_document, serialize_document},
    error::{JffError, Result},
};
use serde_json::{Value, json};
pub fn evaluate_jff(request: Value) -> std::result::Result<Value, String> {
    let mut session = ParseSession::default();
    let result: Result<Value> = (|| {
        let xml = || {
            request["xml"]
                .as_str()
                .ok_or_else(|| JffError::parse("Expected XML text"))
        };
        match request["action"].as_str() {
            Some("parse") => parse_document(xml()?, &mut session),
            Some("parse-automaton") => parse_automaton(xml()?, &mut session),
            Some("parse-blocks") => parse_blocks(xml()?),
            Some("serialize") => serialize_document(&request["document"]).map(Value::String),
            Some("serialize-blocks") => serialize_blocks(&request["document"]).map(Value::String),
            Some("session") => request["xmls"]
                .as_array()
                .ok_or_else(|| JffError::parse("Expected XML list"))?
                .iter()
                .map(|xml| {
                    parse_automaton(
                        xml.as_str()
                            .ok_or_else(|| JffError::parse("Expected XML text"))?,
                        &mut session,
                    )
                })
                .collect::<Result<Vec<_>>>()
                .map(Value::Array),
            Some("round-trip") => {
                let document = parse_document(xml()?, &mut session)?;
                let xml = serialize_document(&document)?;
                let reopened = parse_document(&xml, &mut session)?;
                Ok(json!({"document":document,"xml":xml,"reopened":reopened}))
            }
            _ => Err(JffError::parse("Unknown exchange operation")),
        }
    })();
    result.map_err(|e| e.to_string())
}
#[cfg(test)]
mod tests {
    use super::super::tree::validate_export;
    use super::*;
    #[test]
    fn fa_round_trip_preserves_space_and_remaps_integer_ids() {
        let xml = "<structure><type>fa</type><automaton><state id=\"s0\"><initial/></state><transition><from>s0</from><to>s0</to><read> </read></transition></automaton></structure>";
        let result = evaluate_jff(json!({"action":"round-trip","xml":xml})).unwrap();
        assert_eq!(result["document"]["transitions"][0]["read"], " ");
        assert_eq!(result["reopened"]["states"][0]["id"], "0");
        validate_export(result["xml"].as_str().unwrap()).unwrap();
    }
    #[test]
    fn counters_are_local_and_sequential() {
        let xml = "<structure><type>fa</type><automaton><state id=\"0\"/><transition><from>0</from><to>0</to><read/></transition></automaton></structure>";
        let result = evaluate_jff(json!({"action":"session","xmls":[xml,xml]})).unwrap();
        assert_eq!(result[0]["automaton"]["transitions"][0]["id"], "jff_fa_t0");
        assert_eq!(result[1]["automaton"]["transitions"][0]["id"], "jff_fa_t1");
    }
}
