use super::{
    models::*,
    regular::{self, RegularExpression as Re},
};
use std::collections::{HashMap, HashSet, VecDeque};

fn sorted(mut values: Vec<String>) -> Vec<String> {
    values.sort_by(|a, b| a.encode_utf16().cmp(b.encode_utf16()));
    values
}
fn unique(values: impl IntoIterator<Item = String>) -> Vec<String> {
    let mut seen = HashSet::new();
    values
        .into_iter()
        .filter(|value| seen.insert(value.clone()))
        .collect()
}
fn key(left: &str, right: &str) -> String {
    format!("{left}\0{right}")
}
fn generated(states: Vec<AutomatonState>, transitions: Vec<FaTransition>) -> FiniteAutomaton {
    AutomatonData {
        states,
        transitions,
        meta: None,
        extra: Default::default(),
    }
}

fn normalize(input: &FiniteAutomaton) -> FiniteAutomaton {
    let mut result = input.clone();
    result.transitions.clear();
    for t in &input.transitions {
        let symbols: Vec<_> = t.read.chars().collect();
        if symbols.len() <= 1 {
            result.transitions.push(t.clone());
            continue;
        }
        let mut from = t.from.clone();
        for (index, symbol) in symbols.iter().enumerate() {
            let last = index + 1 == symbols.len();
            let to = if last {
                t.to.clone()
            } else {
                format!("expand_{}_{}", t.id, index)
            };
            if !last {
                result.states.push(regular::state(
                    to.clone(),
                    to.clone(),
                    0.0,
                    0.0,
                    false,
                    false,
                ));
            }
            result.transitions.push(regular::edge(
                format!("{}_{}", t.id, index),
                from,
                to.clone(),
                symbol.to_string(),
            ));
            from = to;
        }
    }
    result
}

pub fn determinize(input: &FiniteAutomaton) -> Result<FiniteAutomaton, String> {
    let a = normalize(input);
    let initial = a
        .states
        .iter()
        .find(|s| s.is_initial)
        .ok_or("Cannot determinize an automaton without an initial state")?;
    let alphabet = sorted(unique(
        a.transitions
            .iter()
            .filter(|t| !t.read.is_empty())
            .map(|t| t.read.clone()),
    ));
    let mut by_from: HashMap<&str, Vec<&FaTransition>> = HashMap::new();
    for t in &a.transitions {
        by_from.entry(&t.from).or_default().push(t);
    }
    let closure = |seed: Vec<String>| {
        let mut result = unique(seed);
        let mut seen: HashSet<String> = result.iter().cloned().collect();
        let mut queue: VecDeque<_> = result.clone().into();
        while let Some(id) = queue.pop_front() {
            for t in by_from.get(id.as_str()).into_iter().flatten() {
                if t.read.is_empty() && seen.insert(t.to.clone()) {
                    result.push(t.to.clone());
                    queue.push_back(t.to.clone());
                }
            }
        }
        sorted(result)
    };
    let mut subsets = vec![closure(vec![initial.id.clone()])];
    let mut indexes = HashMap::from([(subsets[0].join("\0"), 0)]);
    let mut transitions = vec![];
    let mut index = 0;
    while index < subsets.len() {
        let subset = subsets[index].clone();
        for symbol in &alphabet {
            let seeds = subset
                .iter()
                .flat_map(|id| {
                    by_from
                        .get(id.as_str())
                        .into_iter()
                        .flatten()
                        .filter(|t| t.read == *symbol)
                        .map(|t| t.to.clone())
                })
                .collect();
            let targets = closure(seeds);
            if targets.is_empty() {
                continue;
            }
            let target_key = targets.join("\0");
            let next = match indexes.get(&target_key) {
                Some(next) => *next,
                None => {
                    let next = subsets.len();
                    indexes.insert(target_key, next);
                    subsets.push(targets);
                    next
                }
            };
            transitions.push(regular::edge(
                format!("dfa_t{}", transitions.len()),
                format!("dfa_s{index}"),
                format!("dfa_s{next}"),
                symbol.clone(),
            ));
        }
        index += 1;
    }
    let source: HashMap<_, _> = a.states.iter().map(|s| (s.id.as_str(), s)).collect();
    let states = subsets
        .iter()
        .enumerate()
        .map(|(i, subset)| {
            regular::state(
                format!("dfa_s{i}"),
                format!(
                    "{{{}}}",
                    subset
                        .iter()
                        .map(|id| source
                            .get(id.as_str())
                            .map_or(id.as_str(), |s| s.name.as_str()))
                        .collect::<Vec<_>>()
                        .join(",")
                ),
                (100 + i % 6 * 130) as f64,
                (100 + i / 6 * 100) as f64,
                i == 0,
                subset
                    .iter()
                    .any(|id| source.get(id.as_str()).is_some_and(|s| s.is_final)),
            )
        })
        .collect();
    Ok(generated(states, transitions))
}

pub fn minimize_dfa(input: &FiniteAutomaton) -> Result<FiniteAutomaton, String> {
    let a = determinize(input)?;
    let alphabet = sorted(unique(a.transitions.iter().map(|t| t.read.clone())));
    // determinize emits only reachable subsets and always creates dfa_s0.
    let initial = &a.states[0].id;
    let transitions: HashMap<_, _> = a
        .transitions
        .iter()
        .map(|t| (key(&t.from, &t.read), t.to.clone()))
        .collect();
    let mut partitions: Vec<Vec<String>> = [false, true]
        .into_iter()
        .map(|final_state| {
            a.states
                .iter()
                .filter(|s| s.is_final == final_state)
                .map(|s| s.id.clone())
                .collect::<Vec<_>>()
        })
        .filter(|group| !group.is_empty())
        .collect();
    loop {
        let group_of: HashMap<_, _> = partitions
            .iter()
            .enumerate()
            .flat_map(|(i, g)| g.iter().map(move |id| (id.as_str(), i)))
            .collect();
        let mut next = vec![];
        let mut changed = false;
        for group in &partitions {
            let mut buckets: Vec<(String, Vec<String>)> = vec![];
            for id in group {
                let signature = alphabet
                    .iter()
                    .map(|symbol| {
                        transitions
                            .get(&key(id, symbol))
                            .and_then(|target| group_of.get(target.as_str()))
                            .map_or("-1".into(), |i| i.to_string())
                    })
                    .collect::<Vec<_>>()
                    .join(",");
                if let Some((_, bucket)) = buckets.iter_mut().find(|(s, _)| *s == signature) {
                    bucket.push(id.clone());
                } else {
                    buckets.push((signature, vec![id.clone()]));
                }
            }
            changed |= buckets.len() > 1;
            next.extend(buckets.into_iter().map(|(_, group)| group));
        }
        partitions = next;
        if !changed {
            break;
        }
    }
    let group_of: HashMap<_, _> = partitions
        .iter()
        .enumerate()
        .flat_map(|(i, g)| g.iter().map(move |id| (id.as_str(), i)))
        .collect();
    let source: HashMap<_, _> = a.states.iter().map(|s| (s.id.as_str(), s)).collect();
    let states = partitions
        .iter()
        .enumerate()
        .map(|(i, g)| {
            regular::state(
                format!("min_s{i}"),
                g.iter()
                    .map(|id| {
                        source
                            .get(id.as_str())
                            .map_or(id.as_str(), |s| s.name.as_str())
                    })
                    .collect::<Vec<_>>()
                    .join(" / "),
                (100 + i % 6 * 130) as f64,
                (100 + i / 6 * 100) as f64,
                g.contains(initial),
                g.iter()
                    .any(|id| source.get(id.as_str()).is_some_and(|s| s.is_final)),
            )
        })
        .collect();
    let mut edges = vec![];
    for (i, group) in partitions.iter().enumerate() {
        for symbol in &alphabet {
            if let Some(target) = transitions.get(&key(&group[0], symbol)) {
                edges.push(regular::edge(
                    format!("min_t{}", edges.len()),
                    format!("min_s{i}"),
                    format!("min_s{}", group_of[target.as_str()]),
                    symbol.clone(),
                ));
            }
        }
    }
    Ok(generated(states, edges))
}

pub fn finite_automaton_to_regular_expression(a: &FiniteAutomaton) -> Result<String, String> {
    let initials: Vec<_> = a.states.iter().filter(|s| s.is_initial).collect();
    let finals: Vec<_> = a.states.iter().filter(|s| s.is_final).collect();
    if initials.len() != 1 {
        return Err("FA-to-RE conversion requires exactly one initial state".into());
    }
    if finals.is_empty() {
        return Ok("∅".into());
    }
    let start = "__gnfa_start";
    let end = "__gnfa_end";
    let ids: Vec<_> = std::iter::once(start)
        .chain(a.states.iter().map(|s| s.id.as_str()))
        .chain(std::iter::once(end))
        .collect();
    let mut labels: HashMap<String, Re> = HashMap::new();
    fn add(labels: &mut HashMap<String, Re>, from: &str, to: &str, expression: Re) {
        let k = key(from, to);
        let previous = labels.get(&k).cloned().unwrap_or(Re::Empty);
        labels.insert(k, regular::union(vec![previous, expression]));
    }
    add(&mut labels, start, &initials[0].id, Re::Epsilon);
    for s in finals {
        add(&mut labels, &s.id, end, Re::Epsilon);
    }
    for t in &a.transitions {
        let expression = if t.read.is_empty() {
            Re::Epsilon
        } else {
            regular::concat(
                t.read
                    .chars()
                    .map(|c| Re::Symbol {
                        value: c.to_string(),
                    })
                    .collect(),
            )
        };
        add(&mut labels, &t.from, &t.to, expression);
    }
    for remove in a.states.iter().map(|s| s.id.as_str()) {
        let remaining: Vec<_> = ids.iter().copied().filter(|id| *id != remove).collect();
        for from in &remaining {
            for to in &remaining {
                let left = labels.get(&key(from, remove)).cloned();
                let right = labels.get(&key(remove, to)).cloned();
                if let (Some(left), Some(right)) = (left, right) {
                    let loop_expression = labels
                        .get(&key(remove, remove))
                        .cloned()
                        .unwrap_or(Re::Epsilon);
                    add(
                        &mut labels,
                        from,
                        to,
                        regular::concat(vec![left, regular::star(loop_expression), right]),
                    );
                }
            }
        }
        for id in &ids {
            labels.remove(&key(id, remove));
            labels.remove(&key(remove, id));
        }
    }
    Ok(regular::format_regular_expression(
        &labels.get(&key(start, end)).cloned().unwrap_or(Re::Empty),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn transformation_ids_and_minimal_state_count_are_stable() {
        let input = regular::regular_expression_to_nfa(
            &regular::parse_regular_expression("(a+b)*abb").unwrap(),
        );
        let min = minimize_dfa(&input).unwrap();
        assert_eq!(min.states.len(), 4);
        assert!(min.states.iter().any(|s| s.is_initial));
        let re = finite_automaton_to_regular_expression(&min).unwrap();
        assert!(!re.is_empty());
    }
    #[test]
    fn missing_initial_is_an_error_even_without_final_states() {
        let input = FiniteAutomaton::default();
        assert!(determinize(&input).is_err());
        assert!(finite_automaton_to_regular_expression(&input).is_err());
    }
}
