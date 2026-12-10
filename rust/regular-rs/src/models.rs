//! Data model shared by native and WASM consumers, with the TypeScript JSON shape.
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

pub type ExtraFields = BTreeMap<String, Value>;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AutomatonKind {
    Fa,
    Pda,
    Turing,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AutomatonState {
    pub id: String,
    pub name: String,
    #[serde(with = "number")]
    pub x: f64,
    #[serde(with = "number")]
    pub y: f64,
    pub is_initial: bool,
    pub is_final: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    #[serde(flatten)]
    pub extra: ExtraFields,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AutomatonNote {
    pub text: String,
    #[serde(with = "number")]
    pub x: f64,
    #[serde(with = "number")]
    pub y: f64,
    #[serde(flatten)]
    pub extra: ExtraFields,
}

#[derive(Debug, Default, Clone, PartialEq, Serialize, Deserialize)]
pub struct AutomatonMeta {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub comment: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notes: Option<Vec<AutomatonNote>>,
    #[serde(flatten)]
    pub extra: ExtraFields,
}

#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FaFields {}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PdaFields {
    pub pop: String,
    pub push: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TapeAction {
    pub read: String,
    pub write: String,
    // Keep unsupported movements representable so validate_structure can diagnose drafts.
    #[serde(rename = "move")]
    pub direction: String,
    #[serde(flatten)]
    pub extra: ExtraFields,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TmFields {
    pub write: String,
    #[serde(rename = "move")]
    pub direction: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tape_actions: Option<Vec<TapeAction>>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Transition<A> {
    pub id: String,
    pub from: String,
    pub to: String,
    pub read: String,
    #[serde(
        default,
        with = "optional_number",
        skip_serializing_if = "Option::is_none"
    )]
    pub control_x: Option<f64>,
    #[serde(
        default,
        with = "optional_number",
        skip_serializing_if = "Option::is_none"
    )]
    pub control_y: Option<f64>,
    #[serde(flatten)]
    pub action: A,
    #[serde(flatten)]
    pub extra: ExtraFields,
}

pub type FaTransition = Transition<FaFields>;
pub type PdaTransition = Transition<PdaFields>;
pub type TmTransition = Transition<TmFields>;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AutomatonData<T> {
    pub states: Vec<AutomatonState>,
    pub transitions: Vec<T>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub meta: Option<AutomatonMeta>,
    #[serde(flatten)]
    pub extra: ExtraFields,
}

impl<T> Default for AutomatonData<T> {
    fn default() -> Self {
        Self {
            states: vec![],
            transitions: vec![],
            meta: Some(AutomatonMeta::default()),
            extra: ExtraFields::new(),
        }
    }
}

pub type FiniteAutomaton = AutomatonData<FaTransition>;
pub type PushdownAutomaton = AutomatonData<PdaTransition>;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TuringMachine {
    #[serde(flatten)]
    pub automaton: AutomatonData<TmTransition>,
    // f64 also represents invalid imported tape counts, which validation must report.
    #[serde(with = "number")]
    pub tapes: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind")]
pub enum Automaton {
    #[serde(rename = "fa")]
    Fa(FiniteAutomaton),
    #[serde(rename = "pda")]
    Pda(PushdownAutomaton),
    #[serde(rename = "turing")]
    Turing(TuringMachine),
}

pub fn create_empty_automaton(kind: AutomatonKind) -> Automaton {
    match kind {
        AutomatonKind::Fa => Automaton::Fa(FiniteAutomaton::default()),
        AutomatonKind::Pda => Automaton::Pda(PushdownAutomaton::default()),
        AutomatonKind::Turing => Automaton::Turing(TuringMachine {
            automaton: AutomatonData::default(),
            tapes: 1.0,
        }),
    }
}

/// Preserve nonfinite JS numbers instead of coercing them to null during verification.
mod number {
    use serde::{Deserialize, Deserializer, Serialize, Serializer, de::Error};
    use serde_json::{Value, json};

    pub fn serialize<S: Serializer>(value: &f64, serializer: S) -> Result<S::Ok, S::Error> {
        if value.is_nan() {
            json!({"$num": "NaN"}).serialize(serializer)
        } else if value.is_infinite() {
            json!({"$num": if value.is_sign_positive() { "Infinity" } else { "-Infinity" }})
                .serialize(serializer)
        } else if *value == 0.0 && value.is_sign_negative() {
            json!({"$num": "-0"}).serialize(serializer)
        } else if value.fract() == 0.0 && value.abs() <= 9_007_199_254_740_991.0 {
            serializer.serialize_i64(*value as i64)
        } else {
            value.serialize(serializer)
        }
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(deserializer: D) -> Result<f64, D::Error> {
        let value = Value::deserialize(deserializer)?;
        if let Some(number) = value.as_f64() {
            return Ok(number);
        }
        match value.get("$num").and_then(Value::as_str) {
            Some("NaN") => Ok(f64::NAN),
            Some("Infinity") => Ok(f64::INFINITY),
            Some("-Infinity") => Ok(f64::NEG_INFINITY),
            Some("-0") => Ok(-0.0),
            _ => Err(D::Error::custom("expected a JavaScript number")),
        }
    }
}

mod optional_number {
    use serde::{Deserialize, Deserializer, Serialize, Serializer};
    #[derive(Serialize, Deserialize)]
    struct Number(#[serde(with = "super::number")] f64);

    pub fn serialize<S: Serializer>(value: &Option<f64>, serializer: S) -> Result<S::Ok, S::Error> {
        value.map(Number).serialize(serializer)
    }
    pub fn deserialize<'de, D: Deserializer<'de>>(
        deserializer: D,
    ) -> Result<Option<f64>, D::Error> {
        Ok(Option::<Number>::deserialize(deserializer)?.map(|number| number.0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn round_trips_variants_layout_metadata_and_unknown_properties() {
        for (kind, action) in [
            ("fa", json!({})),
            ("pda", json!({"pop":"Z", "push":"AZ"})),
            (
                "turing",
                json!({"write":"a", "move":"UP", "tapeActions":[{"read":"a","write":"b","move":"R"}]}),
            ),
        ] {
            let mut transition = json!({"id":"t0","from":"q0","to":"q0","read":"ab😀","controlX":1.25,"custom":"retained"});
            transition
                .as_object_mut()
                .unwrap()
                .extend(action.as_object().unwrap().clone());
            let mut input = json!({"kind":kind,"states":[{"id":"q0","name":"inicio","x":-1.5,"y":0,"isInitial":true,"isFinal":false,"label":" λ ","custom":true}],
                "transitions":[transition],"meta":{"comment":" spaced ","notes":[{"text":"nota","x":1,"y":2}],"custom":42},"custom":"document"});
            if kind == "turing" {
                input["tapes"] = json!(0.5);
            }
            let automaton: Automaton = serde_json::from_value(input.clone()).unwrap();
            assert_eq!(serde_json::to_value(automaton).unwrap(), input);
        }
    }

    #[test]
    fn distinguishes_absent_metadata_from_empty_metadata() {
        let value = json!({"kind":"fa","states":[],"transitions":[]});
        let automaton: Automaton = serde_json::from_value(value.clone()).unwrap();
        assert_eq!(serde_json::to_value(automaton).unwrap(), value);
        assert_eq!(
            serde_json::to_value(create_empty_automaton(AutomatonKind::Fa)).unwrap()["meta"],
            json!({})
        );
    }

    #[test]
    fn preserves_nonfinite_coordinates_and_negative_zero() {
        for marker in ["NaN", "Infinity", "-Infinity", "-0"] {
            let value = json!({"kind":"fa","states":[{"id":"0","name":"q0","x":{"$num":marker},"y":0,"isInitial":true,"isFinal":false}],"transitions":[]});
            let automaton: Automaton = serde_json::from_value(value.clone()).unwrap();
            assert_eq!(serde_json::to_value(automaton).unwrap(), value);
        }
    }
}
