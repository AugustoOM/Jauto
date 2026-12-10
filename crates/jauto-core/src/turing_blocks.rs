//! Recursive building-block document types. Execution belongs to jauto-simulator.
use crate::models::{AutomatonState, ExtraFields, TmTransition};
use serde::{Deserialize, Deserializer, Serialize, Serializer, de::Error};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SingleTape;
impl Serialize for SingleTape {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_u8(1)
    }
}
impl<'de> Deserialize<'de> for SingleTape {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        if f64::deserialize(deserializer)? == 1.0 {
            Ok(Self)
        } else {
            Err(D::Error::custom(
                "building-block machines require exactly one tape",
            ))
        }
    }
}
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum TuringBlockKind {
    #[default]
    #[serde(rename = "turing-blocks")]
    TuringBlocks,
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TuringBlock {
    pub tag: String,
    pub machine: Box<TuringBlockMachine>,
    #[serde(flatten)]
    pub extra: ExtraFields,
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TuringBlockState {
    #[serde(flatten)]
    pub state: AutomatonState,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub block: Option<TuringBlock>,
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TuringBlockTransition {
    #[serde(flatten)]
    pub transition: TmTransition,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub block_edge: Option<bool>,
}
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct TuringBlockMachine {
    pub kind: TuringBlockKind,
    pub tapes: SingleTape,
    pub states: Vec<TuringBlockState>,
    pub transitions: Vec<TuringBlockTransition>,
    #[serde(flatten)]
    pub extra: ExtraFields,
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{Value, json};
    fn state(id: &str) -> Value {
        json!({"id":id,"name":id,"x":0,"y":0,"isInitial":true,"isFinal":false})
    }
    fn machine() -> Value {
        json!({"kind":"turing-blocks","tapes":1,"states":[state("0")],"transitions":[]})
    }
    #[test]
    fn round_trips_nested_blocks_tags_shortcuts_and_optional_edges() {
        let mut inner = machine();
        inner["states"][0]["label"] = json!(" λ ");
        let mut middle = machine();
        middle["states"][0]["block"] = json!({"tag":"inner","machine":inner});
        let mut document = machine();
        document["states"][0]["block"] = json!({"tag":" outer ","machine":middle,"extension":true});
        document["transitions"] = json!([{"id":"t0","from":"0","to":"0","read":"~","write":"!a","move":"S","blockEdge":false},{"id":"t1","from":"0","to":"0","read":"a","write":"b","move":"R","blockEdge":true}]);
        document["meta"] = json!({"comment":"retained"});
        let typed: TuringBlockMachine = serde_json::from_value(document.clone()).unwrap();
        assert_eq!(typed.states[0].block.as_ref().unwrap().tag, " outer ");
        assert_eq!(typed.transitions[0].block_edge, Some(false));
        assert_eq!(serde_json::to_value(typed).unwrap(), document);
    }
    #[test]
    fn rejects_other_kinds_and_tape_counts() {
        let mut document = machine();
        document["tapes"] = json!(2);
        assert!(serde_json::from_value::<TuringBlockMachine>(document.clone()).is_err());
        document["tapes"] = json!(1);
        document["kind"] = json!("turing");
        assert!(serde_json::from_value::<TuringBlockMachine>(document).is_err());
    }
    #[test]
    fn absent_block_and_nonfinite_coordinates_remain_distinct() {
        let mut document = machine();
        document["states"][0]["x"] = json!({"$num":"-0"});
        document["states"][0]["y"] = json!({"$num":"Infinity"});
        let typed: TuringBlockMachine = serde_json::from_value(document.clone()).unwrap();
        assert!(typed.states[0].block.is_none());
        assert_eq!(serde_json::to_value(typed).unwrap(), document);
    }
}
