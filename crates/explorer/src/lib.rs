//! Bounded, deterministic, multi-queue graph search. See docs/v4/Search.md.
#![forbid(unsafe_code)]

mod archive;
mod arena;
mod report;
mod scheduler;
mod search;

pub use report::*;
pub use search::explore;

/// Implementations must be deterministic. State equality must include all data
/// affecting future actions, transitions, terminal conditions and objectives,
/// except depth when a shorter path is guaranteed no worse.
pub trait Domain {
    type State: Clone + Eq;
    type Action: Clone;
    /// A comparison class, not a fingerprint used to infer equality.
    type Key: Eq + std::hash::Hash;

    fn initial(&self) -> Self::State;
    fn key(&self, s: &Self::State) -> Self::Key;
    /// Append all legal actions to an empty buffer in a stable order.
    fn actions(&self, s: &Self::State, out: &mut Vec<Self::Action>);
    /// Errors for enumerated actions are recorded as rule violations.
    fn step(&self, s: &Self::State, a: &Self::Action) -> Result<Self::State, String>;
    /// A one-way loss observed on this edge. Report it without pruning: the
    /// objective may be optional. Only use proven domain-specific facts.
    fn loss(&self, _before: &Self::State, _after: &Self::State) -> Option<String> {
        None
    }
    fn evaluate(&self, s: &Self::State, depth: u32) -> Evaluation;
    /// True only if a can simulate every continuation of b without losing
    /// objectives or behavioral distinctions. Enabling this is optional.
    fn dominates(&self, _a: &Self::State, _b: &Self::State) -> bool {
        false
    }
}

#[derive(Clone, Debug, Default)]
pub struct Evaluation {
    pub goal: bool,
    /// Each fixed-position score gets its own max-priority queue.
    pub preferences: Vec<i64>,
    /// Fixed dimensionality; larger is better on every axis.
    pub metrics: Vec<i64>,
    /// Exact signature of the behavior so far, e.g. a mechanism bit set.
    pub behavior: u64,
    /// Novelty signals only. Never used as a proof of equivalence.
    pub features: Vec<u64>,
    pub violation: Option<String>,
}
