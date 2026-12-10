use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{BTreeMap, HashMap};
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LSystemProduction {
    pub left: String,
    pub replacements: Vec<String>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LSystem {
    pub axiom: String,
    pub productions: Vec<LSystemProduction>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parameters: Option<BTreeMap<String, String>>,
}
fn whitespace(c: char) -> bool {
    matches!(c,'\u{9}'..='\u{d}'|' '| '\u{a0}'|'\u{1680}'|'\u{2000}'..='\u{200a}'|'\u{2028}'|'\u{2029}'|'\u{202f}'|'\u{205f}'|'\u{3000}'|'\u{feff}')
}
pub fn tokenize_l_system(value: &str) -> Vec<String> {
    value
        .split(whitespace)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
        .collect()
}
pub fn derive_l_system(
    system: &LSystem,
    iterations: f64,
    mut chooser: impl FnMut(&[String], &str, usize) -> f64,
) -> Result<Vec<String>, String> {
    if !iterations.is_finite() || iterations.fract() != 0.0 || iterations < 0.0 {
        return Err("RangeError: iterations must be a non-negative integer".into());
    }
    let rules: HashMap<_, _> = system
        .productions
        .iter()
        .map(|p| (p.left.trim_matches(whitespace), &p.replacements))
        .collect();
    let mut symbols = tokenize_l_system(&system.axiom);
    for iteration in 0..iterations as usize {
        let mut next = vec![];
        for symbol in symbols {
            match rules.get(symbol.as_str()).filter(|xs| !xs.is_empty()) {
                None => next.push(symbol),
                Some(alternatives) => {
                    let index = chooser(alternatives, &symbol, iteration);
                    if !index.is_finite()
                        || index.fract() != 0.0
                        || index < 0.0
                        || index >= alternatives.len() as f64
                    {
                        return Err(
                            "RangeError: L-system chooser returned an invalid alternative".into(),
                        );
                    }
                    next.extend(tokenize_l_system(&alternatives[index as usize]));
                }
            }
        }
        symbols = next;
    }
    Ok(symbols)
}
fn number(value: &Value) -> f64 {
    value
        .as_f64()
        .unwrap_or_else(|| match value.get("$num").and_then(Value::as_str) {
            Some("Infinity") => f64::INFINITY,
            Some("-Infinity") => f64::NEG_INFINITY,
            Some("-0") => -0.0,
            _ => f64::NAN,
        })
}
pub fn evaluate_l_system(request: Value) -> Result<Vec<String>, String> {
    if request["action"] == "tokenize" {
        return Ok(tokenize_l_system(
            request["value"]
                .as_str()
                .ok_or("TypeError: expected text")?,
        ));
    }
    let system =
        serde_json::from_value(request["system"].clone()).map_err(|e| format!("TypeError: {e}"))?;
    let choices = request["choices"]
        .as_array()
        .ok_or("TypeError: expected choices")?;
    let mut cursor = 0;
    derive_l_system(&system, number(&request["iterations"]), |_, _, _| {
        let value = choices.get(cursor);
        cursor += 1;
        match value {
            None | Some(Value::Null) => 0.0,
            Some(value) => number(value),
        }
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tokenizer_matches_js_whitespace() {
        assert_eq!(
            tokenize_l_system("\u{feff} X\u{85}Y\u{a0}Z "),
            ["X\u{85}Y", "Z"]
        );
    }
    #[test]
    fn duplicate_rules_choose_last_and_invalid_choice_errors() {
        let system = LSystem {
            axiom: "X".into(),
            productions: vec![
                LSystemProduction {
                    left: "X".into(),
                    replacements: vec!["a".into()],
                },
                LSystemProduction {
                    left: " X ".into(),
                    replacements: vec!["b".into()],
                },
            ],
            parameters: None,
        };
        assert_eq!(derive_l_system(&system, 1.0, |_, _, _| 0.0).unwrap(), ["b"]);
        assert!(derive_l_system(&system, 1.0, |_, _, _| 1.0).is_err());
    }
}
