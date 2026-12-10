use serde_json::Value;
pub fn number(value: &Value, default: f64) -> f64 {
    if let Some(n) = value.as_f64() {
        return n;
    }
    match value.get("$num").and_then(Value::as_str) {
        Some("NaN") => f64::NAN,
        Some("Infinity") => f64::INFINITY,
        Some("-Infinity") => f64::NEG_INFINITY,
        Some("-0") => -0.0,
        _ => {
            assert!(value.is_null() || value.get("$undefined").is_some());
            default
        }
    }
}
pub fn check(result: Result<Value, String>, case: &Value, index: usize) {
    match result {
        Ok(value) => assert_eq!(value, case["ok"], "case {}", index + 1),
        Err(error) => {
            let known = [
                "Error",
                "TypeError",
                "RangeError",
                "SyntaxError",
                "ReferenceError",
                "URIError",
                "EvalError",
            ];
            let (class, message) = error
                .split_once(": ")
                .filter(|(class, _)| known.contains(class))
                .unwrap_or(("Error", &error));
            let expected = case["error_type"].as_str().unwrap();
            assert_eq!(
                class,
                if known.contains(&expected) {
                    expected
                } else {
                    "Error"
                },
                "class in case {}",
                index + 1
            );
            assert_eq!(
                message,
                case["error"].as_str().unwrap(),
                "case {}",
                index + 1
            );
        }
    }
}
