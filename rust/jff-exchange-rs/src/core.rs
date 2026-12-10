#[path = "alphabets.rs"]
#[expect(dead_code, reason = "JFF uses alphabet helpers through validation")]
pub mod alphabets;
#[path = "graph.rs"]
#[expect(
    dead_code,
    reason = "JFF uses graph queries during validation; editing is certified separately"
)]
pub mod graph;
#[path = "models.rs"]
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "JFF uses the serialized domain models")
)]
pub mod models;
#[path = "regular.rs"]
#[expect(
    dead_code,
    reason = "JFF validates regex syntax; conversions are certified separately"
)]
pub mod regular;
#[path = "validation.rs"]
#[expect(
    dead_code,
    reason = "JFF uses structural validation; simulation diagnostics are certified separately"
)]
pub mod validation;
