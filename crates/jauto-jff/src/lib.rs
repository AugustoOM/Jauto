#![forbid(unsafe_code)]
pub mod error;
pub mod xml;
pub use error::{JffError, JffErrorKind};
use jauto_core as core;
pub mod automata;
pub mod blocks;
pub mod documents;
pub mod exchange;
pub mod model;
pub mod tree;
pub use automata::ParseSession;
use error::Result;
pub use model::{JffDocument, JffValidationWarning, ParseResult};
impl ParseSession {
    pub fn reset(&mut self) {
        *self = Self::default();
    }
    pub fn parse_jff(&mut self, xml: &str) -> Result<ParseResult> {
        serde_json::from_value(automata::parse_automaton(xml, self)?)
            .map_err(|e| JffError::parse(format!("Invalid automaton data: {e}")))
    }
    pub fn parse_document(&mut self, xml: &str) -> Result<JffDocument> {
        serde_json::from_value(documents::parse_document(xml, self)?)
            .map_err(|e| JffError::parse(format!("Invalid document data: {e}")))
    }
}
pub fn parse_jff(xml: &str) -> Result<ParseResult> {
    ParseSession::default().parse_jff(xml)
}
pub fn parse_jff_document(xml: &str) -> Result<JffDocument> {
    ParseSession::default().parse_document(xml)
}
pub fn serialize_jff(automaton: &jauto_core::Automaton) -> Result<String> {
    automata::serialize_automaton(
        &serde_json::to_value(automaton).map_err(|e| JffError::serialize(e.to_string()))?,
    )
}
pub fn serialize_jff_document(document: &JffDocument) -> Result<String> {
    documents::serialize_document(
        &serde_json::to_value(document).map_err(|e| JffError::serialize(e.to_string()))?,
    )
}
pub fn parse_turing_block_jff(xml: &str) -> Result<jauto_core::turing_blocks::TuringBlockMachine> {
    if xml.encode_utf16().count() > 5_000_000 {
        return Err(JffError::parse("Document exceeds the 5 MB import limit"));
    }
    serde_json::from_value(blocks::parse_blocks(xml)?)
        .map_err(|e| JffError::parse(format!("Invalid block data: {e}")))
}
pub fn serialize_turing_block_jff(
    machine: &jauto_core::turing_blocks::TuringBlockMachine,
) -> Result<String> {
    blocks::serialize_blocks(
        &serde_json::to_value(machine).map_err(|e| JffError::serialize(e.to_string()))?,
    )
}
