use super::error::{JffError, Result};
use serde_json::{Map, Value, json};
pub fn whitespace(c: char) -> bool {
    matches!(c,'\u{9}'..='\u{d}'|' '| '\u{a0}'|'\u{1680}'|'\u{2000}'..='\u{200a}'|'\u{2028}'|'\u{2029}'|'\u{202f}'|'\u{205f}'|'\u{3000}'|'\u{feff}')
}
pub fn trim(value: &str) -> &str {
    value.trim_matches(whitespace)
}
pub fn undefined(value: Option<&Value>) -> bool {
    value.is_none_or(|v| v.get("$undefined") == Some(&Value::Bool(true)))
}
pub fn number(value: &Value) -> f64 {
    value
        .as_f64()
        .unwrap_or_else(|| match value.get("$num").and_then(Value::as_str) {
            Some("Infinity") => f64::INFINITY,
            Some("-Infinity") => f64::NEG_INFINITY,
            Some("-0") => -0.0,
            _ => f64::NAN,
        })
}
pub fn number_value(n: f64) -> Value {
    if n.is_nan() {
        json!({"$num":"NaN"})
    } else if n.is_infinite() {
        json!({"$num":if n>0.0{"Infinity"}else{"-Infinity"}})
    } else if n == 0.0 && n.is_sign_negative() {
        json!({"$num":"-0"})
    } else if n.fract() == 0.0 && n.abs() <= 9_007_199_254_740_991.0 {
        json!(n as i64)
    } else {
        json!(n)
    }
}
pub fn parse_number(value: &str) -> f64 {
    let text = trim(value);
    if text.is_empty() {
        return 0.0;
    }
    for (prefix, radix) in [
        ("0x", 16),
        ("0X", 16),
        ("0b", 2),
        ("0B", 2),
        ("0o", 8),
        ("0O", 8),
    ] {
        if let Some(digits) = text.strip_prefix(prefix) {
            if digits.is_empty() {
                return f64::NAN;
            }
            let mut n = 0.0;
            for c in digits.chars() {
                let Some(d) = c.to_digit(radix).filter(|_| c.is_ascii()) else {
                    return f64::NAN;
                };
                n = n * radix as f64 + d as f64;
            }
            return n;
        }
    }
    if text
        .chars()
        .any(|c| !c.is_ascii_digit() && !"+-.eEInfinityNaN".contains(c))
    {
        return f64::NAN;
    }
    text.parse().unwrap_or(f64::NAN)
}
pub fn number_text(x: f64) -> String {
    if x.is_nan() {
        return "NaN".into();
    }
    if x.is_infinite() {
        return if x > 0.0 { "Infinity" } else { "-Infinity" }.into();
    }
    if x == 0.0 {
        return "0".into();
    }
    let text = x.to_string();
    let (sign, text) = text
        .strip_prefix('-')
        .map_or(("", text.as_str()), |s| ("-", s));
    let (mantissa, exponent) = text
        .split_once(['e', 'E'])
        .map_or((text, 0), |(m, e)| (m, e.parse::<i64>().unwrap_or(0)));
    let (integer, fraction) = mantissa.split_once('.').unwrap_or((mantissa, ""));
    let all = format!("{integer}{fraction}");
    let lead = all.len() - all.trim_start_matches('0').len();
    let digits = all[lead..].trim_end_matches('0');
    let k = digits.len() as i64;
    let n = integer.len() as i64 - lead as i64 + exponent;
    let result = if k <= n && n <= 21 {
        format!("{digits}{}", "0".repeat((n - k) as usize))
    } else if 0 < n && n <= 21 {
        format!("{}.{}", &digits[..n as usize], &digits[n as usize..])
    } else if -6 < n && n <= 0 {
        format!("0.{}{digits}", "0".repeat((-n) as usize))
    } else {
        let e = n - 1;
        format!(
            "{}{}e{}{e}",
            &digits[..1],
            if digits.len() > 1 {
                format!(".{}", &digits[1..])
            } else {
                String::new()
            },
            if e >= 0 { "+" } else { "" }
        )
    };
    format!("{sign}{result}")
}
fn xml_character(point: u32) -> bool {
    matches!(point,9|10|13|0x20..=0xd7ff|0xe000..=0xfffd|0x10000..=0x10ffff)
}
pub fn escape_xml(value: &str) -> Result<String> {
    let mut result = String::new();
    for c in value.chars() {
        if !xml_character(c as u32) {
            return Err(JffError::serialize(
                "Text contains a character forbidden by XML 1.0",
            ));
        }
        match c {
            '&' => result.push_str("&amp;"),
            '<' => result.push_str("&lt;"),
            '>' => result.push_str("&gt;"),
            '"' => result.push_str("&quot;"),
            '\'' => result.push_str("&apos;"),
            '\r' => result.push_str("&#13;"),
            '\n' => result.push_str("&#10;"),
            '\t' => result.push_str("&#9;"),
            c => result.push(c),
        }
    }
    Ok(result)
}
pub fn decode_entities(value: &str) -> Result<String> {
    let mut out = String::new();
    let mut rest = value;
    while let Some(start) = rest.find('&') {
        out.push_str(&rest[..start]);
        rest = &rest[start..];
        let Some(end) = rest.find(';') else {
            out.push_str(rest);
            return Ok(out);
        };
        if end == 1 {
            out.push_str("&;");
            rest = &rest[2..];
            continue;
        }
        let entity = &rest[1..end];
        let decoded = match entity {
            "amp" => Some('&'),
            "lt" => Some('<'),
            "gt" => Some('>'),
            "quot" => Some('"'),
            "apos" => Some('\''),
            _ => {
                let numeric = if let Some(digits) = entity.strip_prefix('#') {
                    if let Some(hex) = digits.strip_prefix(['x', 'X']) {
                        if !hex.is_empty() && hex.chars().all(|c| c.is_ascii_hexdigit()) {
                            u32::from_str_radix(hex, 16).ok()
                        } else {
                            None
                        }
                    } else if !digits.is_empty() && digits.chars().all(|c| c.is_ascii_digit()) {
                        digits.parse().ok()
                    } else {
                        None
                    }
                } else {
                    None
                };
                numeric
                    .filter(|n| xml_character(*n))
                    .and_then(char::from_u32)
            }
        };
        let Some(c) = decoded else {
            return Err(JffError::parse(format!("Invalid XML entity: &{entity};")));
        };
        out.push(c);
        rest = &rest[end + 1..];
    }
    out.push_str(rest);
    Ok(out)
}
pub fn xml_node(value: Option<&Value>, context: &str) -> Result<Map<String, Value>> {
    if undefined(value)
        || value
            .and_then(Value::as_str)
            .is_some_and(|s| trim(s).is_empty())
    {
        return Ok(Map::new());
    }
    value
        .and_then(Value::as_object)
        .cloned()
        .ok_or_else(|| JffError::parse(format!("Expected a single <{context}> element")))
}
pub fn xml_text(value: Option<&Value>, context: &str, fallback: &str) -> Result<String> {
    if undefined(value) {
        return Ok(fallback.into());
    }
    value
        .and_then(Value::as_str)
        .map(str::to_owned)
        .ok_or_else(|| JffError::parse(format!("Unsupported or repeated <{context}> content")))
}
pub fn xml_number(value: Option<&Value>, context: &str, fallback: f64) -> Result<f64> {
    if undefined(value) {
        return Ok(fallback);
    }
    let text = xml_text(value, context, "")?;
    let n = parse_number(&text);
    if trim(&text).is_empty() || !n.is_finite() {
        return Err(JffError::parse(format!(
            "<{context}> must contain a finite number"
        )));
    }
    Ok(n)
}
pub fn check_keys(node: &Map<String, Value>, allowed: &[&str], context: &str) -> Result<()> {
    for (key, value) in node {
        if key == "#text" && value.as_str().is_some_and(|s| trim(s).is_empty()) {
            continue;
        }
        if !allowed.contains(&key.as_str()) {
            return Err(JffError::parse(format!(
                "Unsupported {context} field \"{key}\"; opening it would discard data"
            )));
        }
    }
    Ok(())
}
pub fn xml_elements(value: Option<&Value>, context: &str) -> Result<Vec<Map<String, Value>>> {
    if undefined(value) {
        return Ok(vec![]);
    }
    match value {
        Some(Value::Array(items)) => items.iter().map(|v| xml_node(Some(v), context)).collect(),
        other => Ok(vec![xml_node(other, context)?]),
    }
}
pub fn parse_layout(node: &Map<String, Value>) -> Result<Map<String, Value>> {
    let mut result = Map::new();
    for (xml, key) in [("controlx", "controlX"), ("controly", "controlY")] {
        if !undefined(node.get(xml)) {
            result.insert(
                key.into(),
                number_value(xml_number(node.get(xml), xml, 0.0)?),
            );
        }
    }
    Ok(result)
}
pub fn serialize_layout(node: &Map<String, Value>) -> Result<String> {
    let mut result = String::new();
    for (tag, key) in [("controlx", "controlX"), ("controly", "controlY")] {
        if let Some(value) = node.get(key).filter(|v| !undefined(Some(v))) {
            let n = number(value);
            if !n.is_finite() {
                return Err(JffError::serialize(
                    "Transition control points must be finite",
                ));
            }
            result.push_str(&format!("\t\t\t<{tag}>{}</{tag}>\n", number_text(n)));
        }
    }
    Ok(result)
}
pub fn evaluate_xml(request: Value) -> std::result::Result<Value, String> {
    let action = request["action"].as_str().ok_or("Unknown XML operation")?;
    let context = request["context"].as_str().unwrap_or("value");
    let value = request.get("value");
    let result: Result<Value> = (|| {
        Ok(match action {
            "escape" => Value::String(escape_xml(&xml_text(value, context, "")?)?),
            "decode" => Value::String(decode_entities(&xml_text(value, context, "")?)?),
            "version" => {
                let v = match value {
                    Some(Value::String(s)) => parse_number(s),
                    Some(v) => number(v),
                    None => f64::NAN,
                };
                if v != 1.0 {
                    return Err(JffError::parse("Only XML 1.0 is supported"));
                }
                Value::Bool(true)
            }
            "node" => Value::Object(xml_node(value, context)?),
            "text" => Value::String(xml_text(
                value,
                context,
                request["fallback"].as_str().unwrap_or(""),
            )?),
            "number" => number_value(xml_number(
                value,
                context,
                request.get("fallback").map(number).unwrap_or(0.0),
            )?),
            "keys" => {
                let node = xml_node(value, context)?;
                let allowed: Vec<_> = request["allowed"]
                    .as_array()
                    .map(|v| v.iter().filter_map(Value::as_str).collect())
                    .unwrap_or_default();
                check_keys(&node, &allowed, context)?;
                Value::Bool(true)
            }
            "elements" => Value::Array(
                xml_elements(value, context)?
                    .into_iter()
                    .map(Value::Object)
                    .collect(),
            ),
            "parse-layout" => Value::Object(parse_layout(&xml_node(value, context)?)?),
            "serialize-layout" => Value::String(serialize_layout(&xml_node(value, context)?)?),
            _ => return Err(JffError::parse("Unknown XML operation")),
        })
    })();
    result.map_err(|e| e.to_string())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn entities_are_decoded_once_and_forbidden_values_fail() {
        assert_eq!(decode_entities("&amp;lt;&#x1F600;").unwrap(), "&lt;😀");
        assert!(decode_entities("&#xD800;").is_err());
        assert!(escape_xml("\0").is_err());
    }
    #[test]
    fn js_numbers_and_semantic_whitespace_remain_exact() {
        assert_eq!(number_text(1e21), "1e+21");
        assert_eq!(number_text(1e-7), "1e-7");
        assert_eq!(number_text(-0.0), "0");
        assert_eq!(xml_number(Some(&json!("0x10")), "x", 0.0).unwrap(), 16.0);
        assert_eq!(escape_xml("\r\n\t").unwrap(), "&#13;&#10;&#9;");
    }
}
