//! Collision-free allocation with explicit, serializable counters.
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::fmt;

#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IdGenerator {
    pub state_counter: u64,
    pub transition_counter: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IdKind {
    State,
    Transition,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IdReference {
    pub id: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum IdAction {
    State { existing: Vec<IdReference> },
    Transition { existing: Vec<IdReference> },
    Reset,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IdCounterExhausted;

impl fmt::Display for IdCounterExhausted {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ID counter exhausted")
    }
}
impl std::error::Error for IdCounterExhausted {}

impl IdGenerator {
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    pub fn allocate(
        &mut self,
        kind: IdKind,
        existing: &[IdReference],
    ) -> Result<String, IdCounterExhausted> {
        let used: HashSet<&str> = existing.iter().map(|item| item.id.as_str()).collect();
        let (prefix, counter) = match kind {
            IdKind::State => ('s', &mut self.state_counter),
            IdKind::Transition => ('t', &mut self.transition_counter),
        };
        loop {
            let id = format!("{prefix}{counter}");
            *counter = counter.checked_add(1).ok_or(IdCounterExhausted)?;
            if !used.contains(id.as_str()) {
                return Ok(id);
            }
        }
    }
}

pub fn replay_ids(actions: &[IdAction]) -> Result<Vec<Option<String>>, IdCounterExhausted> {
    let mut generator = IdGenerator::default();
    actions
        .iter()
        .map(|action| match action {
            IdAction::Reset => {
                generator.reset();
                Ok(None)
            }
            IdAction::State { existing } => generator.allocate(IdKind::State, existing).map(Some),
            IdAction::Transition { existing } => {
                generator.allocate(IdKind::Transition, existing).map(Some)
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn skips_collisions_and_resumes_serialized_counters_independently() {
        let mut generator = IdGenerator::default();
        let existing = vec![
            IdReference { id: "s0".into() },
            IdReference { id: "s1".into() },
        ];
        assert_eq!(generator.allocate(IdKind::State, &existing).unwrap(), "s2");
        assert_eq!(generator.allocate(IdKind::Transition, &[]).unwrap(), "t0");
        let mut restored: IdGenerator =
            serde_json::from_value(serde_json::to_value(generator).unwrap()).unwrap();
        assert_eq!(restored.allocate(IdKind::State, &[]).unwrap(), "s3");
        restored.reset();
        assert_eq!(restored.allocate(IdKind::State, &[]).unwrap(), "s0");
        assert_eq!(restored.allocate(IdKind::Transition, &[]).unwrap(), "t0");
    }

    #[test]
    fn counter_exhaustion_never_wraps_to_an_existing_id() {
        let mut generator = IdGenerator {
            state_counter: u64::MAX,
            transition_counter: 0,
        };
        assert_eq!(
            generator.allocate(IdKind::State, &[]),
            Err(IdCounterExhausted)
        );
        assert_eq!(generator.state_counter, u64::MAX);
    }
}
