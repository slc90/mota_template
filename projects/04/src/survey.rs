use crate::{guide::Guide, project::Mission, style::Trial};
use explorer::{Budget, Domain, Evaluation, Report};
use mota_sim::*;
use std::hash::{DefaultHasher, Hash, Hasher};

pub fn limits(i: usize) -> Budget {
    let (max_expansions, max_steps, max_states) = [
        (2000, 20000, 14000),
        (16000, 180000, 96000),
        (64000, 760000, 320000),
    ][i];
    Budget {
        max_expansions,
        max_steps,
        max_states,
        max_depth: 72,
        ..Budget::default()
    }
}
pub fn run(m: &Mission, budget: Budget) -> Report<Action> {
    if budget.max_goals < 2
        || budget.max_states < 3
        || budget.max_expansions < 3
        || budget.max_steps < 3
    {
        return explorer::explore(&Guide::new(m), budget);
    }
    let split = |n: usize| n / 5 * 2 + n % 5 * 2 / 5;
    let quick = Budget {
        max_expansions: split(budget.max_expansions),
        max_states: split(budget.max_states),
        max_steps: split(budget.max_steps),
        max_goals: budget.max_goals / 2,
        ..budget
    };
    let broad = Budget {
        max_expansions: budget.max_expansions - quick.max_expansions,
        max_states: budget.max_states - quick.max_states,
        max_steps: budget.max_steps - quick.max_steps,
        max_goals: budget.max_goals - quick.max_goals,
        ..budget
    };
    let first = explorer::explore(&Guide::new(m).rush(), quick);
    let second = explorer::explore(&Guide::new(m), broad);
    let mut report = first.combine(second, budget.max_examples);
    report.frontier.sort_by_key(|route| route.actions.len());
    report
}
pub fn metrics(m: &Mission, s: &State) -> Vec<i64> {
    vec![
        -(s.turn as i64),
        s.hp as i64,
        s.gold as i64,
        i64::from(!s.alarm),
        i64::from(m.bonus(s)),
    ]
}
impl Domain for Guide<'_> {
    type State = Trial;
    type Action = Action;
    type Key = u64;
    fn initial(&self) -> Trial {
        Trial::new(self.m.w().start.clone())
    }
    fn key(&self, q: &Trial) -> u64 {
        // Just a bucket. Even on collisions, compare the actual structures below.
        let mut h = DefaultHasher::new();
        q.s.bodies.hash(&mut h);
        q.bits.hash(&mut h);
        h.finish()
    }
    fn dominates(&self, a: &Trial, b: &Trial) -> bool {
        let (x, y) = (&a.s, &b.s);
        // This project has no periodic hazards, timed contracts or spending checks
        // outside offers. Keep all resource differences; only trim extra ticks.
        a.same_history(b)
            && x.bodies == y.bodies
            && x.hp == y.hp
            && x.gold == y.gold
            && x.visited == y.visited
            && x.alarm == y.alarm
            && x.turn <= y.turn
            && !timed(&self.m.data.win)
            && !timed(&self.m.data.extra)
            && self.m.w().signals.iter().all(|k| !timed(&k.when))
    }
    fn actions(&self, q: &Trial, out: &mut Vec<Action>) {
        *out = self.m.engine.actions(&q.s)
    }
    fn step(&self, q: &Trial, a: &Action) -> Result<Trial, String> {
        q.advance(self.m, *a)
    }
    fn loss(&self, a: &Trial, b: &Trial) -> Option<String> {
        self.m.loss(&a.s, &b.s)
    }
    fn evaluate(&self, q: &Trial, _: u32) -> Evaluation {
        let w = self.m.w();
        let s = &q.s;
        let mut features = vec![
            w.player_at(s) as u64,
            0x100000 + q.bits,
            0x200000 + s.gold as u64,
            0x300000 + s.hp as u64,
        ];
        for (i, b) in s.bodies.iter().enumerate() {
            if *b != w.start.bodies[i] {
                let cat = match b.place {
                    Place::Held(_) => 1,
                    Place::Gone => 2,
                    _ if b.active => 3,
                    _ if b.down => 4,
                    _ if b.target.is_some() => 5,
                    _ => 6,
                };
                features.push(0x400000 + i as u64 * 8 + cat);
            }
        }
        Evaluation {
            goal: self.m.won(s),
            preferences: self.preference(q),
            metrics: metrics(self.m, s),
            behavior: if self.m.won(s) {
                q.outcome(self.m)
            } else {
                q.bits
            },
            features,
            violation: None,
        }
    }
}
fn timed(c: &Condition) -> bool {
    match c {
        Condition::All(v) | Condition::Any(v) => v.iter().any(timed),
        Condition::Not(p) => timed(p),
        Condition::By(_) => true,
        _ => false,
    }
}
