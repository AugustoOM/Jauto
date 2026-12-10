//! The Rust port of `packages/jff/src/migration-jff.ts`.
//!
//! Replace each `unimplemented!` with the port of the source function. Return `Err` where
//! the source throws or raises: the caller gets an error there too. After changing a
//! signature, run `rust-anything refresh` to regenerate the bindings. `rust-anything diff` checks
//! behavior against what the source recorded.

#![forbid(unsafe_code)]

#[path = "automata.rs"]
mod automata;
#[path = "blocks.rs"]
mod blocks;
#[path = "core.rs"]
mod core;
#[path = "documents.rs"]
mod documents;
#[path = "error.rs"]
mod error;
#[path = "exchange.rs"]
mod exchange;
#[path = "tree.rs"]
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "Independent export validation is exercised by tests"
    )
)]
mod tree;
#[path = "xml.rs"]
#[expect(dead_code, reason = "The XML helper facade is certified separately")]
mod xml;

/// Port of `evaluateJff` (`packages/jff/src/migration-jff.ts:24`).
pub fn evaluate_jff(request: serde_json::Value) -> Result<serde_json::Value, String> {
    exchange::evaluate_jff(request)
}
