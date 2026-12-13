//! Native incremental runners. Text offsets and tape cells follow JS UTF-16.
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::Arc;

#[cfg(test)]
#[path = "runtime_tests.rs"]
mod tests;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RunnerKind {
    Dfa,
    Nfa,
    Pda,
    Tm,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    Running,
    Accepted,
    Rejected,
    Halted,
    Invalid,
    Canceled,
    Incomplete,
}
impl Status {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Running => "running",
            Self::Accepted => "accepted",
            Self::Rejected => "rejected",
            Self::Halted => "halted",
            Self::Invalid => "invalid",
            Self::Canceled => "canceled",
            Self::Incomplete => "incomplete",
        }
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorKind {
    InvalidBudget,
    Unsupported,
    InvalidMachine,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SimulationError {
    pub kind: ErrorKind,
    pub message: String,
}
impl std::fmt::Display for SimulationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}
impl std::error::Error for SimulationError {}
pub type Result<T> = std::result::Result<T, SimulationError>;
impl SimulationError {
    pub fn machine(message: impl Into<String>) -> Self {
        Self {
            kind: ErrorKind::InvalidMachine,
            message: message.into(),
        }
    }
    fn unsupported(message: &str) -> Self {
        Self {
            kind: ErrorKind::Unsupported,
            message: message.into(),
        }
    }
    pub fn bridge_message(self) -> String {
        if self.kind == ErrorKind::InvalidBudget {
            format!("RangeError: {}", self.message)
        } else {
            self.message
        }
    }
}
pub fn budget(value: f64, positive: bool) -> Result<usize> {
    if !value.is_finite() || value.fract() != 0.0 || value < if positive { 1.0 } else { 0.0 } {
        return Err(SimulationError {
            kind: ErrorKind::InvalidBudget,
            message: if positive {
                "maxSteps must be a positive integer"
            } else {
                "maxSteps must be a non-negative integer"
            }
            .into(),
        });
    }
    Ok(value as usize)
}
pub fn number(v: &Value) -> Option<f64> {
    v.as_f64()
        .or_else(|| match v.get("$num").and_then(Value::as_str) {
            Some("NaN") => Some(f64::NAN),
            Some("Infinity") => Some(f64::INFINITY),
            Some("-Infinity") => Some(f64::NEG_INFINITY),
            Some("-0") => Some(-0.0),
            _ => None,
        })
}
pub fn text(units: &[u16]) -> Value {
    match String::from_utf16(units) {
        Ok(s) => json!(s),
        Err(_) => json!({"$utf16":units}),
    }
}
fn units(v: &Value) -> Vec<u16> {
    if let Some(s) = v.as_str() {
        s.encode_utf16().collect()
    } else {
        v.get("$utf16")
            .and_then(Value::as_array)
            .map(|a| {
                a.iter()
                    .filter_map(|v| v.as_u64().map(|n| n as u16))
                    .collect()
            })
            .unwrap_or_default()
    }
}
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
struct State {
    id: String,
    #[serde(default)]
    is_initial: bool,
    #[serde(default)]
    is_final: bool,
}
#[derive(Debug, Clone)]
struct Edge {
    id: String,
    from: String,
    to: String,
    read: Vec<u16>,
    pop: Vec<u16>,
    push: Vec<u16>,
    actions: Vec<Action>,
}
#[derive(Debug, Clone)]
struct Action {
    read: Vec<u16>,
    write: Vec<u16>,
    direction: String,
}
fn string(v: &Value, key: &str) -> String {
    v[key].as_str().unwrap_or_default().to_owned()
}
fn action(v: &Value) -> Action {
    Action {
        read: units(&v["read"]),
        write: units(&v["write"]),
        direction: string(v, "move"),
    }
}
#[derive(Debug, Clone, Copy, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct TmOptions {
    pub accept_by_final_state: Option<bool>,
    pub accept_by_halting: Option<bool>,
    pub allow_stay: Option<bool>,
}
#[derive(Debug, Clone)]
struct Branch {
    state: String,
    index: usize,
    stack: Vec<u16>,
    last: Option<String>,
    path: Vec<String>,
}
impl Branch {
    fn new(state: String) -> Self {
        Self {
            state,
            index: 0,
            stack: vec![90],
            last: None,
            path: vec![],
        }
    }
    fn key(&self, pda: bool) -> String {
        let mut key = format!("{}\0{}", self.state, self.index);
        if pda {
            key.push('\0');
            for (i, u) in self.stack.iter().enumerate() {
                if i > 0 {
                    key.push('\u{1}')
                }
                key.push_str(&format!("{u:04x}"));
            }
        }
        key
    }
}
/// A stateful runner owns its machine and returns detached snapshots.
#[derive(Debug, Clone)]
pub struct Runner {
    kind: RunnerKind,
    input: Vec<u16>,
    initial_is_final: bool,
    states: Arc<HashMap<String, bool>>,
    edges: Arc<Vec<Edge>>,
    outgoing: Arc<HashMap<String, Vec<usize>>>,
    branches: Vec<Branch>,
    initial_branches: Vec<Branch>,
    initial_transitions: Vec<String>,
    step_index: usize,
    canceled: bool,
    halted: bool,
    accepted: bool,
    configuration_limit: bool,
    options: TmOptions,
    initial_tapes: Vec<Vec<u16>>,
    tapes: Vec<Vec<u16>>,
    heads: Vec<usize>,
    halt_reason: Option<bool>,
}
impl Runner {
    pub fn new(kind: RunnerKind, machine: &Value, input: &str, options: TmOptions) -> Result<Self> {
        let state_list: Vec<State> = serde_json::from_value(machine["states"].clone())
            .map_err(|e| SimulationError::machine(e.to_string()))?;
        let values = machine["transitions"]
            .as_array()
            .ok_or_else(|| SimulationError::machine("Missing transitions"))?;
        let edges: Vec<_> = values
            .iter()
            .map(|v| Edge {
                id: string(v, "id"),
                from: string(v, "from"),
                to: string(v, "to"),
                read: units(&v["read"]),
                pop: units(&v["pop"]),
                push: units(&v["push"]),
                actions: v
                    .get("tapeActions")
                    .and_then(Value::as_array)
                    .map(|a| a.iter().map(action).collect())
                    .unwrap_or_else(|| vec![action(v)]),
            })
            .collect();
        let tape_count = number(&machine["tapes"]).unwrap_or(1.0);
        if kind == RunnerKind::Tm {
            for state in &state_list {
                let es: Vec<_> = edges.iter().filter(|e| e.from == state.id).collect();
                let key = |e: &Edge| {
                    let mut key = vec![];
                    for (i, a) in e.actions.iter().enumerate() {
                        if i > 0 {
                            key.push(0);
                        }
                        if a.read.is_empty() {
                            key.push(9633);
                        } else {
                            key.extend(&a.read);
                        }
                    }
                    key
                };
                if es
                    .iter()
                    .any(|a| es.iter().any(|b| a.id != b.id && key(a) == key(b)))
                {
                    return Err(SimulationError::unsupported(
                        "Nondeterministic Turing machines are not supported yet",
                    ));
                }
            }
            if edges.iter().any(|e| e.actions.len() as f64 != tape_count) {
                return Err(SimulationError::unsupported(
                    "Every Turing transition must define one action per tape",
                ));
            }
            if edges.iter().flat_map(|e| &e.actions).any(|a| {
                a.read
                    .iter()
                    .chain(&a.write)
                    .any(|u| [33, 126, 125].contains(u))
            }) {
                return Err(SimulationError::unsupported(
                    "JFLAP Turing-machine shortcut syntax is not supported yet",
                ));
            }
            if edges
                .iter()
                .flat_map(|e| &e.actions)
                .any(|a| a.read.len() > 1 || a.write.len() > 1)
            {
                return Err(SimulationError::unsupported(
                    "Turing transitions must read and write one tape symbol",
                ));
            }
            if options.allow_stay == Some(false)
                && edges
                    .iter()
                    .flat_map(|e| &e.actions)
                    .any(|a| a.direction == "S")
            {
                return Err(SimulationError::unsupported(
                    "Stay moves are disabled by this execution profile",
                ));
            }
        }
        let initial = state_list
            .iter()
            .find(|s| s.is_initial)
            .ok_or_else(|| SimulationError::machine("No initial state"))?
            .id
            .clone();
        let mut outgoing: HashMap<String, Vec<usize>> = HashMap::new();
        for (i, e) in edges.iter().enumerate() {
            outgoing.entry(e.from.clone()).or_default().push(i);
        }
        let input: Vec<_> = input.encode_utf16().collect();
        let initial_tapes = if kind == RunnerKind::Tm {
            (0..tape_count.max(0.0) as usize)
                .map(|i| {
                    if i == 0 && !input.is_empty() {
                        input.clone()
                    } else {
                        vec![9633]
                    }
                })
                .collect()
        } else {
            vec![]
        };
        let initial_is_final = state_list
            .iter()
            .find(|s| s.is_initial)
            .is_some_and(|s| s.is_final);
        let mut runner = Self {
            kind,
            input,
            initial_is_final,
            states: Arc::new(state_list.into_iter().map(|s| (s.id, s.is_final)).collect()),
            edges: Arc::new(edges),
            outgoing: Arc::new(outgoing),
            branches: vec![Branch::new(initial)],
            initial_branches: vec![],
            initial_transitions: vec![],
            step_index: 0,
            canceled: false,
            halted: false,
            accepted: false,
            configuration_limit: false,
            options,
            initial_tapes,
            tapes: vec![],
            heads: vec![],
            halt_reason: None,
        };
        if kind == RunnerKind::Nfa {
            let (branches, executed) = runner.closure(runner.branches.clone());
            runner.branches = branches;
            runner.initial_transitions = executed;
        }
        runner.initial_branches = runner.branches.clone();
        runner.reset();
        Ok(runner)
    }
    /// Start an independent input while sharing the compiled machine and epsilon closure.
    pub fn for_input(&self, input: &str) -> Self {
        let mut runner = self.clone();
        runner.input = input.encode_utf16().collect();
        if self.kind == RunnerKind::Tm {
            runner.initial_tapes = (0..self.initial_tapes.len())
                .map(|i| {
                    if i == 0 && !runner.input.is_empty() {
                        runner.input.clone()
                    } else {
                        vec![9633]
                    }
                })
                .collect();
        }
        runner.reset();
        runner
    }
    pub fn reset(&mut self) {
        self.branches = self.initial_branches.clone();
        self.step_index = 0;
        self.canceled = false;
        self.halted = false;
        self.accepted = false;
        self.configuration_limit = false;
        self.tapes = self.initial_tapes.clone();
        self.heads = vec![0; self.tapes.len()];
        self.halt_reason = if self.kind == RunnerKind::Tm
            && self.initial_is_final
            && self.options.accept_by_final_state.unwrap_or(true)
        {
            Some(true)
        } else {
            None
        };
    }
    pub fn cancel(&mut self) {
        self.canceled = true;
    }
    fn is_final(&self, state: &str) -> bool {
        *self.states.get(state).unwrap_or(&false)
    }
    fn accepting(&self, b: &Branch) -> bool {
        b.index == self.input.len() && self.is_final(&b.state)
    }
    fn applicable(&self, b: &Branch, e: &Edge) -> bool {
        self.input[b.index..].starts_with(&e.read)
            && (self.kind != RunnerKind::Pda
                || b.stack
                    .iter()
                    .rev()
                    .take(e.pop.len())
                    .copied()
                    .eq(e.pop.iter().copied()))
            && (self.kind != RunnerKind::Pda || e.pop.len() <= b.stack.len())
    }
    fn indices(&self, state: &str) -> &[usize] {
        self.outgoing
            .get(state)
            .map(Vec::as_slice)
            .unwrap_or_default()
    }
    pub fn status(&self) -> Status {
        if self.canceled {
            return Status::Canceled;
        }
        match self.kind {
            RunnerKind::Tm => match self.halt_reason {
                Some(true) => Status::Accepted,
                Some(false) => {
                    if self.options.accept_by_halting.unwrap_or(false) {
                        Status::Accepted
                    } else {
                        Status::Halted
                    }
                }
                None => Status::Running,
            },
            RunnerKind::Dfa => {
                let b = &self.branches[0];
                if b.index == self.input.len() {
                    if self.is_final(&b.state) {
                        Status::Accepted
                    } else {
                        Status::Rejected
                    }
                } else if self.halted {
                    Status::Rejected
                } else {
                    Status::Running
                }
            }
            _ => {
                if self.accepted {
                    return Status::Accepted;
                }
                if self.configuration_limit {
                    return Status::Incomplete;
                }
                if self.branches.iter().any(|b| self.accepting(b)) {
                    return Status::Accepted;
                }
                if self.branches.iter().any(|b| {
                    self.indices(&b.state).iter().any(|&i| {
                        (self.kind == RunnerKind::Pda || !self.edges[i].read.is_empty())
                            && self.applicable(b, &self.edges[i])
                    })
                }) {
                    Status::Running
                } else {
                    Status::Rejected
                }
            }
        }
    }
    pub fn is_halted(&self) -> bool {
        if self.kind == RunnerKind::Dfa {
            self.canceled || self.halted || self.branches[0].index == self.input.len()
        } else {
            self.status() != Status::Running
        }
    }
    pub fn is_accepted(&self) -> bool {
        self.status() == Status::Accepted || (self.kind == RunnerKind::Pda && self.accepted)
    }
    fn closure(&self, seed: Vec<Branch>) -> (Vec<Branch>, Vec<String>) {
        let mut result = seed;
        let mut seen: HashSet<_> = result.iter().map(|b| b.key(false)).collect();
        let mut queue: VecDeque<_> = result.clone().into();
        let mut executed = vec![];
        while let Some(b) = queue.pop_front() {
            for &i in self.indices(&b.state) {
                let e = &self.edges[i];
                if !e.read.is_empty() {
                    continue;
                }
                let mut next = b.clone();
                next.state = e.to.clone();
                next.last = Some(e.id.clone());
                next.path.push(e.id.clone());
                if seen.insert(next.key(false)) {
                    queue.push_back(next.clone());
                    result.push(next);
                    if !executed.contains(&e.id) {
                        executed.push(e.id.clone());
                    }
                }
            }
        }
        (result, executed)
    }
    fn config(&self, b: &Branch) -> Value {
        let mut v = if self.kind == RunnerKind::Nfa {
            json!({"activeStates":[b.state],"remainingInput":text(&self.input[b.index..]),"inputIndex":b.index})
        } else {
            json!({"currentState":b.state,"remainingInput":text(&self.input[b.index..]),"inputIndex":b.index})
        };
        if self.kind == RunnerKind::Pda {
            v["stack"] = json!(b.stack.iter().map(|u| text(&[*u])).collect::<Vec<_>>());
        }
        v
    }
    pub fn current_config(&self) -> Value {
        if self.kind == RunnerKind::Tm {
            return json!({"currentState":self.branches[0].state,"tape":self.tapes.first().map(|t|t.iter().map(|u|text(&[*u])).collect::<Vec<_>>()).unwrap_or_default(),"headPosition":self.heads.first().copied().unwrap_or_default(),"tapes":self.tapes.iter().map(|t|t.iter().map(|u|text(&[*u])).collect::<Vec<_>>()).collect::<Vec<_>>(),"headPositions":self.heads,"stepCount":self.step_index});
        }
        if self.kind == RunnerKind::Nfa {
            let index = self
                .branches
                .iter()
                .map(|b| b.index)
                .min()
                .unwrap_or(self.input.len());
            let mut states = vec![];
            for b in &self.branches {
                if !states.contains(&b.state) {
                    states.push(b.state.clone());
                }
            }
            return json!({"activeStates":states,"remainingInput":text(&self.input[index..]),"inputIndex":index});
        }
        self.branches
            .first()
            .map(|b| self.config(b))
            .unwrap_or_else(
                || json!({"currentState":"","remainingInput":"","inputIndex":0,"stack":[]}),
            )
    }
    fn snapshot(&self, executed: Vec<String>) -> Value {
        let status = self.status();
        let config = self.current_config();
        let configurations:Vec<_>=self.branches.iter().map(|b| {
            let id=if self.kind==RunnerKind::Tm {json!(format!("{}\0{}\0{}",b.state,self.heads.iter().map(usize::to_string).collect::<Vec<_>>().join(","),self.step_index))}else if self.kind==RunnerKind::Pda {let mut u:Vec<_>=format!("{}\0{}\0",b.state,b.index).encode_utf16().collect();for (i,c) in b.stack.iter().enumerate() {if i>0{u.push(1)}u.push(*c)}text(&u)}else{json!(b.key(false))};
            let mut branch=json!({"id":id,"config":if self.kind==RunnerKind::Tm {config.clone()}else{self.config(b)},"path":b.last.iter().filter(|id|!id.is_empty()).collect::<Vec<_>>()});if let Some(last)=&b.last {branch["transitionId"]=json!(last)}branch
        }).collect();
        let mut step = json!({"config":config,"configurations":configurations,"transitionIds":executed,"status":status.as_str(),"stepIndex":self.step_index});
        if status == Status::Accepted
            && let Some(b) = self
                .branches
                .iter()
                .find(|b| self.kind == RunnerKind::Tm || self.accepting(b))
        {
            step["acceptingPath"] = json!(b.path);
        }
        step
    }
    pub fn current_step(&self) -> Value {
        self.snapshot(if self.kind == RunnerKind::Nfa && self.step_index == 0 {
            self.initial_transitions.clone()
        } else {
            vec![]
        })
    }
    fn advance(&mut self, track_path: bool) -> Vec<String> {
        if self.status() != Status::Running {
            return vec![];
        }
        if self.kind == RunnerKind::Tm {
            return self.advance_tm(track_path);
        }
        if self.kind == RunnerKind::Dfa {
            // A DFA has one branch: advance it in place instead of cloning the
            // complete witness at every step (quadratic on long inputs).
            let branch = &self.branches[0];
            let edge = self.indices(&branch.state).iter().copied().find(|&i| {
                !self.edges[i].read.is_empty() && self.applicable(branch, &self.edges[i])
            });
            let Some(i) = edge else {
                self.halted = true;
                return vec![];
            };
            let edge = &self.edges[i];
            let branch = &mut self.branches[0];
            branch.state.clone_from(&edge.to);
            branch.index += edge.read.len();
            branch.last = Some(edge.id.clone());
            if track_path {
                branch.path.push(edge.id.clone());
            } else {
                branch.path.clear();
            }
            self.step_index += 1;
            return vec![edge.id.clone()];
        }
        let mut next = vec![];
        let mut seen = HashSet::new();
        let mut executed = vec![];
        for b in &self.branches {
            for &i in self.indices(&b.state) {
                let e = &self.edges[i];
                if self.kind != RunnerKind::Pda && e.read.is_empty() {
                    continue;
                }
                if !self.applicable(b, e) {
                    continue;
                }
                let mut candidate = b.clone();
                candidate.state = e.to.clone();
                candidate.index += e.read.len();
                candidate.last = Some(e.id.clone());
                if track_path {
                    candidate.path.push(e.id.clone());
                } else {
                    candidate.path.clear();
                }
                if self.kind == RunnerKind::Pda {
                    candidate
                        .stack
                        .truncate(candidate.stack.len() - e.pop.len());
                    candidate.stack.extend(e.push.iter().rev());
                }
                if seen.insert(candidate.key(self.kind == RunnerKind::Pda)) {
                    next.push(candidate)
                }
                if !executed.contains(&e.id) {
                    executed.push(e.id.clone());
                }
                if next.len() > 1000 && self.kind == RunnerKind::Pda {
                    self.configuration_limit = true;
                    return executed;
                }
                if self.kind == RunnerKind::Dfa {
                    break;
                }
            }
        }
        if self.kind == RunnerKind::Dfa && next.is_empty() {
            self.halted = true;
            return executed;
        }
        if self.kind == RunnerKind::Nfa {
            let (closure, epsilon) = self.closure(next);
            next = closure;
            for e in epsilon {
                if !executed.contains(&e) {
                    executed.push(e)
                }
            }
        }
        self.branches = next;
        self.step_index += 1;
        if self.kind == RunnerKind::Pda {
            self.accepted = self.branches.iter().any(|b| self.accepting(b));
        }
        executed
    }
    fn advance_tm(&mut self, track_path: bool) -> Vec<String> {
        let edge = self
            .indices(&self.branches[0].state)
            .iter()
            .copied()
            .find(|&i| {
                self.edges[i].actions.iter().enumerate().all(|(t, a)| {
                    a.read.first().copied().unwrap_or(9633) == self.tapes[t][self.heads[t]]
                })
            });
        let Some(i) = edge else {
            self.halt_reason = Some(false);
            return vec![];
        };
        let e = &self.edges[i];
        for (t, a) in e.actions.iter().enumerate() {
            self.tapes[t][self.heads[t]] = a.write.first().copied().unwrap_or(9633);
            match a.direction.as_str() {
                "R" => self.heads[t] += 1,
                "L" => {
                    if self.heads[t] == 0 {
                        self.tapes[t].insert(0, 9633)
                    } else {
                        self.heads[t] -= 1
                    }
                }
                _ => {}
            }
            if self.heads[t] >= self.tapes[t].len() {
                self.tapes[t].push(9633)
            }
        }
        self.branches[0].state = e.to.clone();
        self.branches[0].last = Some(e.id.clone());
        if track_path {
            self.branches[0].path.push(e.id.clone());
        }
        self.step_index += 1;
        if self.is_final(&e.to) && self.options.accept_by_final_state.unwrap_or(true) {
            self.halt_reason = Some(true)
        }
        vec![e.id.clone()]
    }
    pub fn step(&mut self) -> Value {
        let executed = self.advance(true);
        self.snapshot(executed)
    }
    pub fn run(&mut self, max_steps: f64) -> Result<Value> {
        let limit = budget(max_steps, false)?;
        let mut steps = vec![];
        for _ in 0..limit {
            let step = self.step();
            let terminal = step["status"] != "running";
            steps.push(step);
            if terminal {
                break;
            }
        }
        let mut result = self.summary();
        result["steps"] = json!(steps);
        Ok(result)
    }
    fn summary(&self) -> Value {
        let status = self.status();
        let outcome = if status == Status::Running {
            Status::Incomplete
        } else {
            status
        };
        let mut result = json!({"accepted":outcome==Status::Accepted,"outcome":outcome.as_str(),"finalConfig":self.current_config()});
        if outcome == Status::Incomplete {
            result["incompleteReason"] = json!(if self.configuration_limit {
                "configuration-limit"
            } else {
                "step-limit"
            });
        }
        result
    }
    /// Run without materializing step snapshots or accepting paths, for batch callers.
    pub fn run_summary(&mut self, max_steps: f64) -> Result<Value> {
        let limit = budget(max_steps, false)?;
        if self.kind == RunnerKind::Dfa {
            // The batch result needs only the terminal configuration: keep state and
            // input offsets locally, avoiding branch/path allocations on every step.
            let initial_state = self.branches[0].state.clone();
            let mut state = initial_state.as_str();
            let mut index = self.branches[0].index;
            let mut last = None;
            for _ in 0..limit {
                if self.canceled || self.halted || index == self.input.len() {
                    break;
                }
                let edge = self
                    .indices(state)
                    .iter()
                    .map(|&i| &self.edges[i])
                    .find(|e| !e.read.is_empty() && self.input[index..].starts_with(&e.read));
                let Some(edge) = edge else {
                    self.halted = true;
                    break;
                };
                state = &edge.to;
                index += edge.read.len();
                last = Some(edge.id.as_str());
                self.step_index += 1;
            }
            self.branches[0].state = state.to_owned();
            self.branches[0].index = index;
            if let Some(last) = last {
                self.branches[0].last = Some(last.to_owned());
            }
            return Ok(self.summary());
        }
        for _ in 0..limit {
            self.advance(false);
            if self.status() != Status::Running {
                break;
            }
        }
        Ok(self.summary())
    }
    pub fn frame(&self, result: Option<Value>, step: Option<Value>) -> Value {
        json!({"currentStep":step.unwrap_or_else(||self.current_step()),"runResult":result,"isHalted":self.is_halted(),"isAccepted":self.is_accepted()})
    }
}
pub fn replay(
    kind: RunnerKind,
    machine: Value,
    input: String,
    actions: Vec<Value>,
    options: TmOptions,
) -> std::result::Result<Vec<Value>, String> {
    let mut runner =
        Runner::new(kind, &machine, &input, options).map_err(SimulationError::bridge_message)?;
    let mut frames = vec![runner.frame(None, None)];
    for action in actions {
        let mut run = None;
        let mut step = None;
        match action["type"].as_str() {
            Some("run") => {
                let limit = action.get("maxSteps").and_then(number).unwrap_or(10000.0);
                run = Some(runner.run(limit).map_err(SimulationError::bridge_message)?);
            }
            Some("step") => step = Some(runner.step()),
            Some("cancel") => runner.cancel(),
            Some("reset") => runner.reset(),
            _ => {}
        }
        frames.push(runner.frame(run, step));
    }
    Ok(frames)
}
