//! Keep one route per efficient objective vector and, separately, per behavior.
use crate::{Evaluation, Report, Route, Stats};

fn covers(a: &[i64], b: &[i64]) -> bool {
    a.iter().zip(b).all(|(x, y)| x >= y)
}

impl<A: Clone> Report<A> {
    pub(crate) fn empty() -> Self {
        Self {
            stats: Stats::default(),
            frontier: Vec::new(),
            diverse: Vec::new(),
            examples: Vec::new(),
        }
    }

    pub(crate) fn goal(
        &mut self,
        eval: &Evaluation,
        length: usize,
        build: impl FnOnce() -> Route<A>,
    ) -> bool {
        self.stats.goals += 1;
        let insert = !self.frontier.iter().any(|r| {
            covers(&r.metrics, &eval.metrics)
                && (r.metrics != eval.metrics || r.actions.len() <= length)
        });
        let position = self
            .diverse
            .iter()
            .position(|r| r.behavior == eval.behavior);
        let representative = position.is_none_or(|i| {
            let r = &self.diverse[i];
            eval.metrics > r.metrics || (eval.metrics == r.metrics && length < r.actions.len())
        });
        if insert || representative {
            let route = build();
            if insert {
                self.frontier.retain(|r| !covers(&eval.metrics, &r.metrics));
                self.frontier.push(route.clone());
            }
            if representative {
                if let Some(i) = position {
                    self.diverse[i] = route;
                } else {
                    self.diverse.push(route);
                }
            }
        }
        insert
    }
}
impl<A: Clone + PartialEq> Report<A> {
    /// Combine searches over the same domain and objective directions. Counts
    /// measure work (including features rediscovered in another pass). Lane
    /// identities are local to a pass. Do not recount re-archived witnesses.
    pub fn combine(mut self, other: Self, per_kind: usize) -> Self {
        let left = std::mem::take(&mut self.stats);
        let right = other.stats;
        for r in other.frontier.into_iter().chain(other.diverse) {
            let e = Evaluation {
                behavior: r.behavior,
                metrics: r.metrics.clone(),
                ..Default::default()
            };
            self.goal(&e, r.actions.len(), || r);
        }
        for e in other.examples {
            let same = || self.examples.iter().filter(|x| x.kind == e.kind);
            if same().count() < per_kind && !same().any(|x| x.route.actions == e.route.actions) {
                self.examples.push(e)
            }
        }
        self.stats = Stats {
            stop: if left.stop == right.stop {
                left.stop
            } else {
                crate::Stop::Mixed
            },
            expansions: left.expansions + right.expansions,
            steps: left.steps + right.steps,
            states: left.states + right.states,
            duplicates: left.duplicates + right.duplicates,
            dominated: left.dominated + right.dominated,
            superseded: left.superseded + right.superseded,
            depth_cutoffs: left.depth_cutoffs + right.depth_cutoffs,
            cycles: left.cycles + right.cycles,
            suspected_cycles: left.suspected_cycles + right.suspected_cycles,
            suspected_dead_ends: left.suspected_dead_ends + right.suspected_dead_ends,
            no_actions: left.no_actions + right.no_actions,
            stutters: left.stutters + right.stutters,
            losses: left.losses + right.losses,
            violations: left.violations + right.violations,
            goals: left.goals + right.goals,
            features: left.features + right.features,
            deepest: left.deepest.max(right.deepest),
            lanes: left.lanes.iter().chain(&right.lanes).cloned().collect(),
            runs: vec![left, right],
        };
        self
    }
}
