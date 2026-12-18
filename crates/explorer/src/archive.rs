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
