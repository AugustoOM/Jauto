use jauto_core::{
    grammar::Grammar,
    l_system::LSystemProduction,
    models::*,
    transducers::{TransducerState, TransducerTransition},
    turing_blocks::{SingleTape, TuringBlockState, TuringBlockTransition},
};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RegularExpressionDocument {
    pub expression: String,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransducerDocument {
    pub states: Vec<TransducerState>,
    pub transitions: Vec<TransducerTransition>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LSystemDocument {
    pub axiom: String,
    pub productions: Vec<LSystemProduction>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parameters: Option<Map<String, Value>>,
}
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum PumpingFamily {
    Regular,
    ContextFree,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PumpingLemmaDocument {
    pub family: PumpingFamily,
    pub fields: Map<String, Value>,
    pub cases: Vec<Map<String, Value>>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TuringBlockDocument {
    pub tapes: SingleTape,
    pub states: Vec<TuringBlockState>,
    pub transitions: Vec<TuringBlockTransition>,
    #[serde(flatten)]
    pub extra: ExtraFields,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind")]
pub enum JffDocument {
    #[serde(rename = "fa")]
    Fa(FiniteAutomaton),
    #[serde(rename = "pda")]
    Pda(PushdownAutomaton),
    #[serde(rename = "turing")]
    Turing(TuringMachine),
    #[serde(rename = "regular-expression")]
    RegularExpression(RegularExpressionDocument),
    #[serde(rename = "grammar")]
    Grammar(Grammar),
    #[serde(rename = "mealy")]
    Mealy(TransducerDocument),
    #[serde(rename = "moore")]
    Moore(TransducerDocument),
    #[serde(rename = "l-system")]
    LSystem(LSystemDocument),
    #[serde(rename = "pumping-lemma")]
    PumpingLemma(PumpingLemmaDocument),
    #[serde(rename = "turing-blocks")]
    TuringBlocks(TuringBlockDocument),
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct JffValidationWarning {
    pub message: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub context: Option<String>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParseResult {
    pub automaton: Automaton,
    pub warnings: Vec<JffValidationWarning>,
}
