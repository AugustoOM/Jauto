use super::models::*;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum RegularExpression {
    Empty,
    Epsilon,
    Symbol { value: String },
    Union { alternatives: Vec<Self> },
    Concat { factors: Vec<Self> },
    Star { expression: Box<Self> },
}
use RegularExpression::*;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RegularExpressionSyntaxError {
    pub message: String,
    pub offset: usize,
}
impl fmt::Display for RegularExpressionSyntaxError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} at position {}", self.message, self.offset + 1)
    }
}
impl std::error::Error for RegularExpressionSyntaxError {}

pub fn format_regular_expression(expression: &RegularExpression) -> String {
    fn format(node: &RegularExpression, precedence: u8) -> String {
        let (text, level) = match node {
            Empty => return "∅".into(),
            Epsilon => return "!".into(),
            Symbol { value } => {
                return if value.chars().any(|c| "+*()!∅\\".contains(c)) {
                    format!("\\{value}")
                } else {
                    value.clone()
                };
            }
            Star { expression } => (format!("{}*", format(expression, 3)), 3),
            Concat { factors } => (factors.iter().map(|n| format(n, 2)).collect::<String>(), 2),
            Union { alternatives } => (
                alternatives
                    .iter()
                    .map(|n| format(n, 1))
                    .collect::<Vec<_>>()
                    .join("+"),
                1,
            ),
        };
        if precedence > level {
            format!("({text})")
        } else {
            text
        }
    }
    format(expression, 0)
}

pub fn union(items: Vec<RegularExpression>) -> RegularExpression {
    let mut unique: Vec<(String, RegularExpression)> = vec![];
    for item in items
        .into_iter()
        .flat_map(|item| match item {
            Union { alternatives } => alternatives,
            other => vec![other],
        })
        .filter(|item| *item != Empty)
    {
        let key = format_regular_expression(&item);
        if let Some(existing) = unique.iter_mut().find(|(name, _)| *name == key) {
            existing.1 = item;
        } else {
            unique.push((key, item));
        }
    }
    let mut alternatives: Vec<_> = unique.into_iter().map(|(_, item)| item).collect();
    match alternatives.len() {
        0 => Empty,
        1 => alternatives.remove(0),
        _ => Union { alternatives },
    }
}
pub fn concat(items: Vec<RegularExpression>) -> RegularExpression {
    let factors: Vec<_> = items
        .into_iter()
        .flat_map(|item| match item {
            Concat { factors } => factors,
            other => vec![other],
        })
        .collect();
    if factors.contains(&Empty) {
        return Empty;
    }
    let mut factors: Vec<_> = factors
        .into_iter()
        .filter(|item| *item != Epsilon)
        .collect();
    match factors.len() {
        0 => Epsilon,
        1 => factors.remove(0),
        _ => Concat { factors },
    }
}
pub fn star(expression: RegularExpression) -> RegularExpression {
    match expression {
        Empty | Epsilon => Epsilon,
        Star { .. } => expression,
        other => Star {
            expression: Box::new(other),
        },
    }
}

pub fn parse_regular_expression(
    source: &str,
) -> Result<RegularExpression, RegularExpressionSyntaxError> {
    struct Parser {
        chars: Vec<char>,
        offset: usize,
    }
    impl Parser {
        fn peek(&self) -> Option<char> {
            self.chars.get(self.offset).copied()
        }
        fn error(&self, message: impl Into<String>) -> RegularExpressionSyntaxError {
            RegularExpressionSyntaxError {
                message: message.into(),
                offset: self.offset,
            }
        }
        fn union(&mut self) -> Result<RegularExpression, RegularExpressionSyntaxError> {
            let mut items = vec![self.concat()?];
            while self.peek() == Some('+') {
                self.offset += 1;
                items.push(self.concat()?);
            }
            Ok(union(items))
        }
        fn concat(&mut self) -> Result<RegularExpression, RegularExpressionSyntaxError> {
            let mut items = vec![];
            while self.peek().is_some_and(|c| c != ')' && c != '+') {
                items.push(self.star()?);
            }
            Ok(concat(items))
        }
        fn star(&mut self) -> Result<RegularExpression, RegularExpressionSyntaxError> {
            let mut item = self.atom()?;
            while self.peek() == Some('*') {
                self.offset += 1;
                item = star(item);
            }
            Ok(item)
        }
        fn atom(&mut self) -> Result<RegularExpression, RegularExpressionSyntaxError> {
            match self.peek() {
                None => Err(self.error("Expected an expression")),
                Some('(') => {
                    self.offset += 1;
                    let item = self.union()?;
                    if self.peek() != Some(')') {
                        return Err(self.error("Missing closing parenthesis"));
                    }
                    self.offset += 1;
                    Ok(item)
                }
                Some('\\') => {
                    self.offset += 1;
                    let c = self
                        .peek()
                        .ok_or_else(|| self.error("Missing escaped symbol"))?;
                    self.offset += 1;
                    Ok(Symbol {
                        value: c.to_string(),
                    })
                }
                Some(c @ ('*' | ')')) => Err(self.error(format!("Unexpected \"{c}\""))),
                Some(c) => {
                    self.offset += 1;
                    Ok(match c {
                        '!' => Epsilon,
                        '∅' => Empty,
                        _ => Symbol {
                            value: c.to_string(),
                        },
                    })
                }
            }
        }
    }
    let mut parser = Parser {
        chars: source.chars().collect(),
        offset: 0,
    };
    let expression = parser.union()?;
    if let Some(c) = parser.peek() {
        return Err(parser.error(format!("Unexpected \"{c}\"")));
    }
    Ok(expression)
}

pub(crate) fn state(
    id: String,
    name: String,
    x: f64,
    y: f64,
    is_initial: bool,
    is_final: bool,
) -> AutomatonState {
    AutomatonState {
        id,
        name,
        x,
        y,
        is_initial,
        is_final,
        label: None,
        extra: Default::default(),
    }
}
pub(crate) fn edge(id: String, from: String, to: String, read: String) -> FaTransition {
    Transition {
        id,
        from,
        to,
        read,
        control_x: None,
        control_y: None,
        action: FaFields {},
        extra: Default::default(),
    }
}
pub fn regular_expression_to_nfa(expression: &RegularExpression) -> FiniteAutomaton {
    #[derive(Default)]
    struct Builder {
        states: Vec<AutomatonState>,
        transitions: Vec<FaTransition>,
    }
    impl Builder {
        fn state(&mut self) -> String {
            let i = self.states.len();
            let id = format!("re_s{i}");
            self.states.push(state(
                id.clone(),
                format!("q{i}"),
                (100 + i % 6 * 110) as f64,
                (100 + i / 6 * 90) as f64,
                false,
                false,
            ));
            id
        }
        fn edge(&mut self, from: &str, to: &str, read: &str) {
            self.transitions.push(edge(
                format!("re_t{}", self.transitions.len()),
                from.into(),
                to.into(),
                read.into(),
            ));
        }
        fn build(&mut self, node: &RegularExpression) -> (String, String) {
            let start = self.state();
            let end = self.state();
            match node {
                Empty => {}
                Epsilon => self.edge(&start, &end, ""),
                Symbol { value } => self.edge(&start, &end, value),
                Concat { factors } => {
                    let mut current = start.clone();
                    for factor in factors {
                        let (a, b) = self.build(factor);
                        self.edge(&current, &a, "");
                        current = b;
                    }
                    self.edge(&current, &end, "");
                }
                Union { alternatives } => {
                    for alternative in alternatives {
                        let (a, b) = self.build(alternative);
                        self.edge(&start, &a, "");
                        self.edge(&b, &end, "");
                    }
                }
                Star { expression } => {
                    let (a, b) = self.build(expression);
                    self.edge(&start, &end, "");
                    self.edge(&start, &a, "");
                    self.edge(&b, &a, "");
                    self.edge(&b, &end, "");
                }
            }
            (start, end)
        }
    }
    let mut builder = Builder::default();
    let (initial, final_id) = builder.build(expression);
    for s in &mut builder.states {
        s.is_initial = s.id == initial;
        s.is_final = s.id == final_id;
    }
    AutomatonData {
        states: builder.states,
        transitions: builder.transitions,
        meta: Some(AutomatonMeta {
            comment: Some(format!(
                "Generated from regular expression {}",
                format_regular_expression(expression)
            )),
            ..Default::default()
        }),
        extra: Default::default(),
    }
}

pub fn evaluate_regular(request: Value) -> Result<Value, String> {
    fn ast(value: &Value) -> Result<RegularExpression, String> {
        serde_json::from_value(value.clone()).map_err(|e| format!("TypeError: {e}"))
    }
    fn source(value: &Value) -> Result<RegularExpression, String> {
        match value.as_str() {
            Some(s) => parse_regular_expression(s).map_err(|e| e.to_string()),
            None => ast(value),
        }
    }
    let result = match request["action"].as_str() {
        Some("parse") => {
            return serde_json::to_value(source(&request["source"])?).map_err(|e| e.to_string());
        }
        Some("format") => {
            return Ok(Value::String(format_regular_expression(&ast(
                &request["expression"],
            )?)));
        }
        Some("nfa") => {
            return serde_json::to_value(Automaton::Fa(regular_expression_to_nfa(&source(
                &request["source"],
            )?)))
            .map_err(|e| e.to_string());
        }
        Some(action @ ("union" | "concat" | "star")) => {
            let items: Vec<RegularExpression> =
                serde_json::from_value(request["expressions"].clone())
                    .map_err(|e| format!("TypeError: {e}"))?;
            match action {
                "union" => union(items),
                "concat" => concat(items),
                _ => star(
                    items
                        .into_iter()
                        .next()
                        .ok_or("TypeError: missing star expression")?,
                ),
            }
        }
        _ => return Ok(serde_json::json!({"$undefined":true})),
    };
    serde_json::to_value(result).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn syntax_offsets_are_code_points_and_operations_preserve_order() {
        let error = parse_regular_expression("(😀").unwrap_err();
        assert_eq!(error.offset, 2);
        assert_eq!(
            error.to_string(),
            "Missing closing parenthesis at position 3"
        );
        assert_eq!(
            format_regular_expression(&parse_regular_expression("a+a+∅+b").unwrap()),
            "a+b"
        );
        assert_eq!(parse_regular_expression("()+").unwrap(), Epsilon);
    }
    #[test]
    fn thompson_keeps_raw_ast_and_stable_ids() {
        let nfa = regular_expression_to_nfa(&Star {
            expression: Box::new(Empty),
        });
        assert_eq!(nfa.states.len(), 4);
        assert_eq!(nfa.transitions.len(), 4);
        assert_eq!(nfa.states[0].id, "re_s0");
        assert!(nfa.states[1].is_final);
    }
}
