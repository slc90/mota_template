//! Search types. All counters are local to one deterministic run.
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Budget {
    pub max_expansions: usize,
    pub max_steps: usize,
    pub max_states: usize,
    pub max_depth: u32,
    /// Sample limit per finding category.
    pub max_examples: usize,
    /// Stop at this many distinct frontier vectors. Also caps behavior representatives.
    pub max_goals: usize,
}

impl Default for Budget {
    fn default() -> Self {
        Self {
            max_expansions: 10_000,
            max_steps: 100_000,
            max_states: 40_000,
            max_depth: 80,
            max_examples: 4,
            max_goals: 256,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Stop {
    #[default]
    QueueEmpty,
    ExpansionBudget,
    StepBudget,
    StateBudget,
    GoalBudget,
    Mixed,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct LaneStats {
    pub expansions: usize,
    pub steps: usize,
    pub admitted: usize,
    pub goals: usize,
    pub frontier_insertions: usize,
    pub duplicates: usize,
    pub dominated: usize,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Stats {
    pub stop: Stop,
    /// Original efforts if this report was assembled from independent runs.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub runs: Vec<Stats>,
    pub expansions: usize,
    pub steps: usize,
    pub states: usize,
    pub duplicates: usize,
    pub dominated: usize,
    pub superseded: usize,
    pub depth_cutoffs: usize,
    pub cycles: usize,
    pub suspected_cycles: usize,
    pub stutters: usize,
    pub losses: usize,
    pub suspected_dead_ends: usize,
    pub no_actions: usize,
    pub violations: usize,
    pub goals: usize,
    pub features: usize,
    pub deepest: u32,
    /// One per preference, followed by the novelty lane.
    pub lanes: Vec<LaneStats>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Finding {
    Cycle,
    SuspectedCycle,
    SuspectedDeadEnd,
    NoActions,
    Irreversible,
    Violation,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Route<A> {
    pub actions: Vec<A>,
    pub metrics: Vec<i64>,
    pub behavior: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Example<A> {
    pub kind: Finding,
    pub route: Route<A>,
    pub detail: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Report<A> {
    pub stats: Stats,
    pub frontier: Vec<Route<A>>,
    pub diverse: Vec<Route<A>>,
    pub examples: Vec<Example<A>>,
}
