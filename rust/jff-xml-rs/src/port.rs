//! The Rust port of `packages/jff/src/migration-xml.ts`.
//!
//! Replace each `unimplemented!` with the port of the source function. Return `Err` where
//! the source throws or raises: the caller gets an error there too. After changing a
//! signature, run `rust-anything refresh` to regenerate the bindings. `rust-anything diff` checks
//! behavior against what the source recorded.

#![forbid(unsafe_code)]

#[path = "error.rs"]
mod error;
#[path = "xml.rs"]
mod xml;

/// Port of `evaluateXml` (`packages/jff/src/migration-xml.ts:19`).
pub fn evaluate_xml(request: serde_json::Value) -> Result<serde_json::Value, String> {
    xml::evaluate_xml(request)
}
