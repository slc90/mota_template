//! Optimistic path fields rank candidates, never generate or suppress moves.
use crate::{project::Mission, style::Trial};
use mota_sim::*;
use std::collections::VecDeque;
#[derive(Default)]
struct Focus {
    near: Vec<String>,
    goods: Vec<String>,
    active: Vec<String>,
}
impl Focus {
    fn learn(&mut self, p: &Condition) {
        match p {
            Condition::All(v) | Condition::Any(v) => {
                for c in v {
                    self.learn(c)
                }
            }
            Condition::Near(tag) => self.near.push(tag.clone()),
            Condition::Carries(tag) => self.goods.push(tag.clone()),
            Condition::Active(tag) => self.active.push(tag.clone()),
            _ => {}
        }
    }
}
/// Optimistically allow every movable or destructible body; only permanent walls block.
fn field(w: &World, start: At) -> Vec<i64> {
    let mut cost = vec![99; w.grid.area()];
    cost[w.cell(start)] = 0;
    let mut q = VecDeque::from([start]);
    while let Some(i) = q.pop_front() {
        for j in w.around(i) {
            if !w.walls[j] && cost[w.cell(j)] == 99 {
                cost[w.cell(j)] = cost[w.cell(i)] + 1;
                q.push_back(j);
            }
        }
    }
    cost
}
pub struct Guide<'a> {
    pub m: &'a Mission,
    dist: Vec<Vec<i64>>,
    win: Focus,
    extra: Focus,
}
impl<'a> Guide<'a> {
    pub fn new(m: &'a Mission) -> Self {
        let w = m.w();
        let dist = (0..w.walls.len()).map(|i| field(w, i)).collect();
        let mut win = Focus::default();
        win.learn(&m.data.win);
        let mut extra = Focus::default();
        extra.learn(&m.data.extra);
        Self {
            m,
            dist,
            win,
            extra,
        }
    }
    pub fn preference(&self, q: &Trial) -> Vec<i64> {
        let w = self.m.w();
        let s = &q.s;
        let p = w.player_at(s);
        let f = w.floor(p);
        let c = w.cell(p);
        let mut goal = 99;
        let mut goods = 99;
        let mut bonus = 99;
        let mut scale = 99;
        let mut wall = 99;
        let mut lock = 99;
        let mut key = 99;
        let mut tool = 99;
        let mut decoy = 99;
        let mut cash = 99;
        let (mut has_key, mut has_tool, mut loaded, mut light, mut extra) = (
            false,
            false,
            self.win.goods.is_empty(),
            false,
            self.m.bonus(s),
        );
        let mut latched = false;
        let mut lock_open = false;
        let mut breached = false;
        let mut guard_busy = false;
        for (id, x) in w.specs.iter().enumerate() {
            let b = s.bodies[id];
            if b.place == Place::Held(w.player) {
                has_key |= x.key > 0;
                has_tool |= x.tool;
                light |= x.mass <= 2;
                loaded |= self.win.goods.contains(&x.tag);
                extra |= self.extra.goods.contains(&x.tag);
            }
            let Some(a) = b.at() else { continue };
            if w.floor(a) != f {
                continue;
            }
            let d = self.dist[a][c];
            if self.win.near.contains(&x.tag) || x.exit.is_some_and(|i| w.floor(i) > f) {
                goal = goal.min(d)
            }
            if self.win.goods.contains(&x.tag) {
                goods = goods.min(d)
            }
            if self.extra.goods.contains(&x.tag) {
                bonus = bonus.min(d)
            }
            if x.key > 0 {
                key = key.min(d)
            }
            if x.tool {
                tool = tool.min(d)
            }
            if x.coins > 0 {
                cash = cash.min(d)
            }
            if x.portable && x.mass <= 2 {
                decoy = decoy.min(d)
            }
            if x.pressure > 0 {
                latched |= b.active;
                scale = scale.min(d)
            }
            if x.lock > 0 {
                lock_open |= b.active;
                lock = lock.min(d)
            }
            if x.brittle > 0 {
                breached |= b.active;
                wall = wall.min(d)
            }
            guard_busy |= x.patrol && (b.target.is_some() || b.down);
        }
        let time = s.turn as i64;
        let progress = 1800 * f as i64 + if loaded { 1300 } else { 0 };
        let toward = |d: i64| progress - 24 * d - 7 * time;
        let gate = if !loaded {
            goods
        } else if !self.win.active.is_empty() && !latched {
            scale
        } else {
            goal
        };
        let direct = toward(gate);
        let open = lock_open || latched || breached;
        let advantage = if open {
            180
        } else if has_key && lock != 99 {
            60
        } else {
            0
        };
        let alarm = if s.alarm { 260 } else { 0 };
        let hp = s.hp as i64;
        let gold = s.gold as i64;
        let via = |d, done| {
            if !loaded || done || d == 99 {
                direct
            } else {
                toward(d)
            }
        };
        let legal = if !loaded || lock == 99 || open {
            direct
        } else if has_key {
            toward(lock) + 120
        } else {
            toward(key)
        };
        let shortcut = if !loaded || open || wall == 99 {
            direct
        } else {
            toward(wall)
        };
        let quiet = if !has_tool && tool != 99 && !open && loaded {
            toward(tool)
        } else {
            shortcut
        };
        vec![
            direct + advantage,
            legal + advantage - alarm + 8 * hp,
            shortcut + if breached { 240 } else { 0 },
            quiet + if has_tool { 210 } else { 0 } + 28 * hp - alarm,
            via(scale, open) + if latched { 230 } else { 0 } + 18 * hp,
            via(bonus, extra) + if extra { 420 } else { 0 } + advantage,
            via(cash, cash == 99) + 50 * gold + advantage,
            via(decoy, light) + if guard_busy { 135 } else { 0 } + advantage - alarm + 20 * hp,
            direct + advantage - alarm + 24 * hp + 20 * gold + if extra { 200 } else { 0 },
        ]
    }
}
