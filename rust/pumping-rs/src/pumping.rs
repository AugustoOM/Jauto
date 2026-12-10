use serde::{Deserialize, Serialize};
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RegularPumpingDecomposition {
    pub x: String,
    pub y: String,
    pub z: String,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContextFreePumpingDecomposition {
    pub u: String,
    pub v: String,
    pub x: String,
    pub y: String,
    pub z: String,
}
fn integer(n: f64) -> bool {
    n.is_finite() && n.fract() == 0.0
}
pub fn validate_regular_pumping(word: &str, length: f64, p: &RegularPumpingDecomposition) -> bool {
    integer(length)
        && length > 0.0
        && format!("{}{}{}", p.x, p.y, p.z) == word
        && (p.x.chars().count() + p.y.chars().count()) as f64 <= length
        && !p.y.is_empty()
}
pub fn validate_context_free_pumping(
    word: &str,
    length: f64,
    p: &ContextFreePumpingDecomposition,
) -> bool {
    integer(length)
        && length > 0.0
        && format!("{}{}{}{}{}", p.u, p.v, p.x, p.y, p.z) == word
        && (p.v.chars().count() + p.x.chars().count() + p.y.chars().count()) as f64 <= length
        && (!p.v.is_empty() || !p.y.is_empty())
}
// Node v22.22.3 / V8's MAX_STRING_LENGTH, measured from node:buffer for this baseline.
const MAX_UTF16_LENGTH: f64 = 536_870_888.0;
fn build(parts: &[(&str, f64)], exponent: f64) -> Result<String, String> {
    if !integer(exponent) || exponent < 0.0 {
        return Err("RangeError: exponent must be a non-negative integer".into());
    }
    let units: f64 = parts
        .iter()
        .map(|(s, n)| s.encode_utf16().count() as f64 * n)
        .sum();
    if units > MAX_UTF16_LENGTH {
        return Err("RangeError: Invalid string length".into());
    }
    let bytes: f64 = parts.iter().map(|(s, n)| s.len() as f64 * n).sum();
    let mut output = String::new();
    output
        .try_reserve(bytes as usize)
        .map_err(|_| "RangeError: Invalid string length")?;
    for (s, n) in parts {
        if !s.is_empty() {
            for _ in 0..*n as usize {
                output.push_str(s);
            }
        }
    }
    Ok(output)
}
pub fn pump_regular(p: &RegularPumpingDecomposition, exponent: f64) -> Result<String, String> {
    build(&[(&p.x, 1.0), (&p.y, exponent), (&p.z, 1.0)], exponent)
}
pub fn pump_context_free(
    p: &ContextFreePumpingDecomposition,
    exponent: f64,
) -> Result<String, String> {
    build(
        &[
            (&p.u, 1.0),
            (&p.v, exponent),
            (&p.x, 1.0),
            (&p.y, exponent),
            (&p.z, 1.0),
        ],
        exponent,
    )
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn validation_counts_code_points() {
        let p = RegularPumpingDecomposition {
            x: "😀".into(),
            y: "😀".into(),
            z: "".into(),
        };
        assert!(validate_regular_pumping("😀😀", 2.0, &p));
        assert_eq!(pump_regular(&p, 0.0).unwrap(), "😀");
        assert!(pump_regular(&p, f64::NAN).is_err());
    }
    #[test]
    fn huge_repetitions_error_without_allocating_and_empty_repetitions_remain_empty() {
        let mut p = RegularPumpingDecomposition {
            x: "x".into(),
            y: "a".into(),
            z: "z".into(),
        };
        assert_eq!(
            pump_regular(&p, 1e30).unwrap_err(),
            "RangeError: Invalid string length"
        );
        p.y.clear();
        assert_eq!(pump_regular(&p, 1e30).unwrap(), "xz");
    }
}
