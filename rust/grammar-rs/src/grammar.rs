use serde::{Deserialize, Serialize};
use std::{
    collections::{HashMap, HashSet},
    fmt,
};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GrammarProduction {
    pub left: String,
    pub right: String,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Grammar {
    pub start_symbol: String,
    pub productions: Vec<GrammarProduction>,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum GrammarClassification {
    Regular,
    ContextFree,
    ContextSensitive,
    Unrestricted,
}
impl GrammarClassification {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Regular => "regular",
            Self::ContextFree => "context-free",
            Self::ContextSensitive => "context-sensitive",
            Self::Unrestricted => "unrestricted",
        }
    }
}
fn utf16_len(value: &str) -> usize {
    value.encode_utf16().count()
}
fn variables(grammar: &Grammar) -> Vec<String> {
    let mut seen = HashSet::new();
    grammar
        .productions
        .iter()
        .map(|p| p.left.clone())
        .filter(|name| seen.insert(name.clone()))
        .collect()
}
fn tokens(right: &str, variables: &[String]) -> Vec<String> {
    let mut names = variables.to_vec();
    names.sort_by_key(|name| std::cmp::Reverse(utf16_len(name)));
    let mut result = vec![];
    let mut rest = right;
    while !rest.is_empty() {
        if let Some(name) = names
            .iter()
            .find(|name| !name.is_empty() && rest.starts_with(name.as_str()))
        {
            result.push(name.clone());
            rest = &rest[name.len()..];
        } else if let Some(symbol) = rest.chars().next() {
            result.push(symbol.to_string());
            rest = &rest[symbol.len_utf8()..];
        }
    }
    result
}
pub fn classify_grammar(grammar: &Grammar) -> GrammarClassification {
    use GrammarClassification::*;
    if grammar.productions.iter().any(|p| p.left.is_empty()) {
        return Unrestricted;
    }
    let context_free = grammar
        .productions
        .iter()
        .all(|p| p.left.chars().count() == 1 && p.left.chars().any(|c| c.is_ascii_uppercase()));
    if !context_free {
        return if grammar
            .productions
            .iter()
            .all(|p| p.right.is_empty() || utf16_len(&p.right) >= utf16_len(&p.left))
        {
            ContextSensitive
        } else {
            Unrestricted
        };
    }
    let variables = variables(grammar);
    if grammar.productions.iter().all(|p| {
        let tokens = tokens(&p.right, &variables);
        let indexes: Vec<_> = tokens
            .iter()
            .enumerate()
            .filter(|(_, t)| variables.contains(t))
            .map(|(i, _)| i)
            .collect();
        indexes.is_empty() || (indexes.len() == 1 && indexes[0] + 1 == tokens.len())
    }) {
        Regular
    } else {
        ContextFree
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum GrammarError {
    ContextFreeRequired,
    InvalidBudget,
    ItemLimit(f64),
    ChomskyRequired,
}
impl fmt::Display for GrammarError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ContextFreeRequired => {
                f.write_str("Earley parsing requires a context-free grammar")
            }
            Self::InvalidBudget => f.write_str("RangeError: maxItems must be a positive integer"),
            Self::ItemLimit(n) => write!(f, "Parser item limit of {n} exceeded"),
            Self::ChomskyRequired => f.write_str("CYK requires Chomsky normal form"),
        }
    }
}
impl std::error::Error for GrammarError {}

#[derive(Debug, Clone)]
struct Item {
    left: String,
    right: Vec<String>,
    dot: usize,
    origin: usize,
}
fn add(
    chart: &mut [Vec<Item>],
    seen: &mut [HashSet<String>],
    count: &mut usize,
    max: f64,
    index: usize,
    item: Item,
) -> Result<bool, GrammarError> {
    let key = format!(
        "{}\u{1}{}\u{1}{}\u{1}{}",
        item.left,
        item.right.join("\u{1}"),
        item.dot,
        item.origin
    );
    if !seen[index].insert(key) {
        return Ok(false);
    }
    chart[index].push(item);
    *count += 1;
    if *count as f64 > max {
        return Err(GrammarError::ItemLimit(max));
    }
    Ok(true)
}
pub fn recognize_context_free(
    grammar: &Grammar,
    input: &str,
    max_items: f64,
) -> Result<bool, GrammarError> {
    if classify_grammar(grammar) == GrammarClassification::Unrestricted
        || grammar
            .productions
            .iter()
            .any(|p| p.left.chars().count() != 1)
    {
        return Err(GrammarError::ContextFreeRequired);
    }
    if !max_items.is_finite() || max_items.fract() != 0.0 || max_items < 1.0 {
        return Err(GrammarError::InvalidBudget);
    }
    let variables = variables(grammar);
    let rules: Vec<_> = grammar
        .productions
        .iter()
        .map(|p| (p.left.clone(), tokens(&p.right, &variables)))
        .collect();
    let symbols: Vec<_> = input.chars().map(|c| c.to_string()).collect();
    let mut chart = vec![vec![]; symbols.len() + 1];
    let mut seen = vec![HashSet::new(); symbols.len() + 1];
    let mut count = 0;
    add(
        &mut chart,
        &mut seen,
        &mut count,
        max_items,
        0,
        Item {
            left: "__START__".into(),
            right: vec![grammar.start_symbol.clone()],
            dot: 0,
            origin: 0,
        },
    )?;
    for index in 0..=symbols.len() {
        let mut agenda = chart[index].clone();
        let mut cursor = 0;
        while cursor < agenda.len() {
            let item = agenda[cursor].clone();
            cursor += 1;
            match item.right.get(item.dot).filter(|s| !s.is_empty()) {
                Some(next) if variables.contains(next) => {
                    for (left, right) in rules.iter().filter(|(left, _)| left == next) {
                        let candidate = Item {
                            left: left.clone(),
                            right: right.clone(),
                            dot: 0,
                            origin: index,
                        };
                        if add(
                            &mut chart,
                            &mut seen,
                            &mut count,
                            max_items,
                            index,
                            candidate.clone(),
                        )? {
                            agenda.push(candidate);
                        }
                    }
                }
                Some(next) => {
                    if symbols.get(index) == Some(next) {
                        add(
                            &mut chart,
                            &mut seen,
                            &mut count,
                            max_items,
                            index + 1,
                            Item {
                                dot: item.dot + 1,
                                ..item.clone()
                            },
                        )?;
                    }
                }
                None => {
                    for parent in chart[item.origin].clone() {
                        if parent.right.get(parent.dot) == Some(&item.left) {
                            let candidate = Item {
                                dot: parent.dot + 1,
                                ..parent
                            };
                            if add(
                                &mut chart,
                                &mut seen,
                                &mut count,
                                max_items,
                                index,
                                candidate.clone(),
                            )? {
                                agenda.push(candidate);
                            }
                        }
                    }
                }
            }
        }
    }
    Ok(chart[symbols.len()]
        .iter()
        .any(|item| item.left == "__START__" && item.dot == 1 && item.origin == 0))
}

pub fn recognize_cyk(grammar: &Grammar, input: &str) -> Result<bool, GrammarError> {
    let variables = variables(grammar);
    let mut unary: HashMap<String, HashSet<String>> = HashMap::new();
    let mut binary: HashMap<String, HashSet<String>> = HashMap::new();
    let mut epsilon = false;
    for p in &grammar.productions {
        let tokens = tokens(&p.right, &variables);
        if tokens.is_empty() && p.left == grammar.start_symbol {
            epsilon = true;
            continue;
        }
        if tokens.len() == 1 && !variables.contains(&tokens[0]) {
            unary
                .entry(tokens[0].clone())
                .or_default()
                .insert(p.left.clone());
        } else if tokens.len() == 2 && tokens.iter().all(|t| variables.contains(t)) {
            binary
                .entry(tokens.join("\0"))
                .or_default()
                .insert(p.left.clone());
        } else {
            return Err(GrammarError::ChomskyRequired);
        }
    }
    let symbols: Vec<_> = input.chars().map(|c| c.to_string()).collect();
    let n = symbols.len();
    if n == 0 {
        return Ok(epsilon);
    }
    let mut table = vec![vec![HashSet::new(); n + 1]; n];
    for (i, symbol) in symbols.iter().enumerate() {
        if let Some(values) = unary.get(symbol) {
            table[i][1] = values.clone();
        }
    }
    for length in 2..=n {
        for start in 0..=n - length {
            for split in 1..length {
                for left in table[start][split].clone() {
                    for right in table[start + split][length - split].clone() {
                        if let Some(values) = binary.get(&format!("{left}\0{right}")) {
                            table[start][length].extend(values.iter().cloned());
                        }
                    }
                }
            }
        }
    }
    Ok(table[0][n].contains(&grammar.start_symbol))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn grammar(rules: &[(&str, &str)]) -> Grammar {
        Grammar {
            start_symbol: "S".into(),
            productions: rules
                .iter()
                .map(|(l, r)| GrammarProduction {
                    left: (*l).into(),
                    right: (*r).into(),
                })
                .collect(),
        }
    }
    #[test]
    fn earley_handles_epsilon_and_item_limits() {
        let g = grammar(&[("S", "aSb"), ("S", "")]);
        assert!(recognize_context_free(&g, "aabb", 1000.0).unwrap());
        assert!(!recognize_context_free(&g, "abbb", 1000.0).unwrap());
        assert!(matches!(
            recognize_context_free(&g, "", 1.0),
            Err(GrammarError::ItemLimit(_))
        ));
    }
    #[test]
    fn cyk_and_utf16_classification_match_contract() {
        let g = grammar(&[("S", "AB"), ("A", "😀"), ("B", "b")]);
        assert!(recognize_cyk(&g, "😀b").unwrap());
        assert_eq!(
            classify_grammar(&grammar(&[("ab", "😀")])),
            GrammarClassification::ContextSensitive
        );
    }
}
