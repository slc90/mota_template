use crate::arena::{Admission, Arena};
use crate::scheduler::Scheduler;
use crate::{Budget, Domain, Evaluation, Example, Finding, LaneStats, Report, Route, Stop};

type Edge<'a, D> = Option<(usize, &'a <D as Domain>::Action)>;

/// Run one deterministic search. Goals are terminal. Empty queues do not
/// constitute an impossibility proof, particularly with a depth cutoff.
pub fn explore<D: Domain>(domain: &D, budget: Budget) -> Report<D::Action> {
    let mut run = Run {
        domain,
        budget,
        arena: Arena::new(),
        queue: Scheduler::default(),
        report: Report::empty(),
        axes: 0,
        lane: 0,
    };
    let stop = run.search();
    run.report.stats.stop = stop;
    run.report.stats.features = run.queue.features();
    run.report
}

struct Run<'a, D: Domain> {
    domain: &'a D,
    budget: Budget,
    arena: Arena<D>,
    queue: Scheduler,
    report: Report<D::Action>,
    axes: usize,
    lane: usize,
}

impl<D: Domain> Run<'_, D> {
    fn full(&self) -> Option<Stop> {
        let b = self.budget;
        if self.report.frontier.len() >= b.max_goals || self.report.diverse.len() >= b.max_goals {
            Some(Stop::GoalBudget)
        } else if self.arena.nodes.len() >= b.max_states {
            Some(Stop::StateBudget)
        } else {
            None
        }
    }

    fn search(&mut self) -> Stop {
        if let Some(stop) = self.full() {
            return stop;
        }
        self.visit(self.domain.initial(), 0, None);
        let mut actions = Vec::new();
        loop {
            if let Some(stop) = self.full() {
                return stop;
            }
            let nodes = &mut self.arena.nodes;
            let Some((id, lane)) = self.queue.pop(|i| nodes[i].pending) else {
                return Stop::QueueEmpty;
            };
            self.lane = lane;
            let stats = &mut self.report.stats;
            if stats.expansions >= self.budget.max_expansions {
                return Stop::ExpansionBudget;
            }
            let node = &mut nodes[id];
            node.pending = false;
            let depth = node.depth;
            stats.expansions += 1;
            stats.lanes[lane].expansions += 1;
            self.domain.actions(&node.state, &mut actions);
            if actions.is_empty() {
                self.at_node(
                    id,
                    Finding::NoActions,
                    "非目标状态，合法动作列表为空".into(),
                );
                continue;
            }
            let total = actions.len();
            let mut returns = 0;
            for action in actions.drain(..) {
                if let Some(stop) = self.full() {
                    return stop;
                }
                let stats = &mut self.report.stats;
                if stats.steps >= self.budget.max_steps {
                    return Stop::StepBudget;
                }
                stats.steps += 1;
                stats.lanes[lane].steps += 1;
                let parent = &self.arena.nodes[id].state;
                let edge = Some((id, &action));
                match self.domain.step(parent, &action) {
                    Ok(next) => {
                        if self.visit(next, depth + 1, edge) {
                            returns += 1;
                        }
                    }
                    Err(error) => {
                        let eval = self.domain.evaluate(parent, depth);
                        self.finding(Finding::Violation, edge, &eval, || {
                            format!("动作执行失败：{error}")
                        });
                    }
                }
            }
            if returns == total {
                self.at_node(
                    id,
                    Finding::SuspectedDeadEnd,
                    format!("全部 {total} 个合法动作均返回本路径已有状态或被其支配"),
                );
            }
        }
    }

    // Returns true only for witnessed returns to an ancestor (including self).
    fn visit(&mut self, state: D::State, depth: u32, edge: Edge<'_, D>) -> bool {
        let eval = self.domain.evaluate(&state, depth);
        let stats = &mut self.report.stats;
        stats.deepest = stats.deepest.max(depth);
        if edge.is_none() {
            self.axes = eval.metrics.len();
            stats
                .lanes
                .resize_with(eval.preferences.len() + 1, LaneStats::default);
        }
        if let Some(reason) = &eval.violation {
            self.finding(Finding::Violation, edge, &eval, || reason.clone());
            return false;
        }
        if self.axes != eval.metrics.len() || stats.lanes.len() != eval.preferences.len() + 1 {
            self.finding(Finding::Violation, edge, &eval, || {
                "评估指标或偏好维数不一致".into()
            });
            return false;
        }
        if eval.goal {
            let arena = &self.arena;
            let inserted = self.report.goal(&eval, depth as usize, || match edge {
                Some((id, action)) => arena.route(id, Some(action), &eval),
                None => Route {
                    actions: vec![],
                    metrics: eval.metrics.clone(),
                    behavior: eval.behavior,
                },
            });
            if edge.is_some() {
                let lane = &mut self.report.stats.lanes[self.lane];
                lane.goals += 1;
                lane.frontier_insertions += usize::from(inserted);
            }
            return false;
        }
        if let Some((id, _)) = edge
            && let Some(detail) = self.domain.loss(&self.arena.nodes[id].state, &state)
        {
            self.finding(Finding::Irreversible, edge, &eval, || detail);
        }
        let stats = &mut self.report.stats;
        if depth >= self.budget.max_depth {
            stats.depth_cutoffs += 1;
            return false;
        }
        let lane = &mut stats.lanes[self.lane];
        let (target, kind) = match self
            .arena
            .admit(self.domain, state, depth, eval.behavior, edge)
        {
            Admission::Accepted { id, superseded } => {
                stats.states += 1;
                stats.superseded += superseded;
                if edge.is_some() {
                    lane.admitted += 1;
                }
                self.queue.push(id, &eval.preferences, &eval.features);
                return false;
            }
            Admission::Duplicate(i) => {
                stats.duplicates += 1;
                lane.duplicates += 1;
                (i, Finding::Cycle)
            }
            Admission::Dominated(i) => {
                stats.dominated += 1;
                lane.dominated += 1;
                (i, Finding::SuspectedCycle)
            }
        };
        if let Some((id, _)) = edge
            && let Some(at) = self.arena.repeats(id, target)
        {
            if id == target && kind == Finding::SuspectedCycle {
                stats.stutters += 1;
                return true;
            }
            self.finding(kind, edge, &eval, || {
                if kind == Finding::Cycle {
                    format!("第 {depth} 步与第 {at} 步完整状态相同")
                } else {
                    format!("第 {depth} 步被第 {at} 步祖先状态支配，并非严格相等")
                }
            });
            return true;
        }
        false
    }

    fn at_node(&mut self, id: usize, kind: Finding, detail: String) {
        let node = &self.arena.nodes[id];
        let eval = self.domain.evaluate(&node.state, node.depth);
        self.sample(kind, Some((id, None)), &eval, || detail);
    }

    fn finding(
        &mut self,
        kind: Finding,
        edge: Edge<'_, D>,
        eval: &Evaluation,
        detail: impl FnOnce() -> String,
    ) {
        self.sample(kind, edge.map(|(id, a)| (id, Some(a))), eval, detail);
    }

    fn sample(
        &mut self,
        kind: Finding,
        end: Option<(usize, Option<&D::Action>)>,
        eval: &Evaluation,
        detail: impl FnOnce() -> String,
    ) {
        let stats = &mut self.report.stats;
        let count = match kind {
            Finding::Cycle => &mut stats.cycles,
            Finding::SuspectedCycle => &mut stats.suspected_cycles,
            Finding::NoActions => &mut stats.no_actions,
            Finding::SuspectedDeadEnd => &mut stats.suspected_dead_ends,
            Finding::Violation => &mut stats.violations,
            Finding::Irreversible => &mut stats.losses,
        };
        *count += 1;
        if *count <= self.budget.max_examples {
            let route = match end {
                Some((id, tail)) => self.arena.route(id, tail, eval),
                None => Route {
                    actions: vec![],
                    metrics: eval.metrics.clone(),
                    behavior: eval.behavior,
                },
            };
            self.report.examples.push(Example {
                kind,
                route,
                detail: detail(),
            });
        }
    }
}
