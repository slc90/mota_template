//! Optimistic path fields rank candidates, never generate or suppress moves.
use crate::{project::Mission, style::Trial};
use mota_sim::*;
use std::{
    cmp::Reverse,
    collections::{BinaryHeap, VecDeque},
};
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
    rushing: bool,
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
            rushing: false,
        }
    }
    pub fn rush(mut self) -> Self {
        self.rushing = true;
        self
    }
    pub fn preference(&self, q: &Trial) -> Vec<i64> {
        if self.rushing {
            return self.fast(q);
        }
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
        let progress = 310 * f as i64 + if loaded { 700 } else { 0 };
        let toward = |d: i64| progress - 24 * d - 13 * time;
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
            120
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
        // Keep the cost of another floor comparable to walking across the map.
        // Otherwise *every* queue collapses onto the first stair crossing.
        let style = |mask| if q.bits & mask != 0u64 { 460 } else { 0 };
        let goal_pull = if extra { 620 } else { 0 };
        vec![
            direct + advantage,
            legal + advantage - alarm + 8 * hp + style(1),
            shortcut + style(8) + if breached { 140 } else { 0 },
            quiet + if has_tool { 250 } else { 0 } + style(16) + 40 * hp - alarm,
            via(scale, open) + if latched { 190 } else { 0 } + 18 * hp + style(768),
            via(bonus, extra) + goal_pull + advantage,
            via(cash, cash == 99) + 100 * gold + advantage,
            via(decoy, light) + if guard_busy { 125 } else { 0 } + advantage - alarm
                + 20 * hp
                + style(64),
            direct + advantage - alarm + 28 * hp + 48 * gold + goal_pull,
            legal + advantage + style(2) + 22 * gold,
            direct + advantage + style(32),
        ]
    }
}

// A weighted field on the current floor only. A blocker that can be removed
// incurs a surcharge; locks with no matching key are walls until acquisition.
// These are estimates, not claims about which interactions are feasible.
const FAR: i64 = 1000;
fn live_field(w: &World, s: &State, p: At) -> Vec<i64> {
    let floor = w.floor(p);
    let mut toll = vec![1; w.grid.area()];
    for (id, x) in w.specs.iter().enumerate() {
        let Some(a) = s.bodies[id].at() else { continue };
        if w.floor(a) != floor || id == w.player || !w.solid(s, id) {
            continue;
        }
        toll[w.cell(a)] = if x.lock > 0 {
            if s.held(w.player).any(|k| w.specs[k].key == x.lock) {
                2
            } else {
                FAR
            }
        } else if x.channel > 0 {
            // Estimate proximity contracts optimistically until an alarm.
            if !s.alarm && w.signals.iter().any(|k| k.channel == x.channel) {
                1
            } else {
                6
            }
        } else if x.patrol || x.damage > 0 {
            5
        } else if x.brittle > 0 || x.portable {
            3
        } else {
            FAR
        };
    }
    let mut cost = vec![FAR; w.grid.area()];
    cost[w.cell(p)] = 0;
    let mut todo = BinaryHeap::from([Reverse((0, p))]);
    while let Some(Reverse((d, a))) = todo.pop() {
        if cost[w.cell(a)] != d {
            continue;
        }
        for b in w.around(a) {
            let i = w.cell(b);
            if !w.walls[b] && d + toll[i] < cost[i] {
                cost[i] = d + toll[i];
                todo.push(Reverse((cost[i], b)));
            }
        }
    }
    cost
}

impl Guide<'_> {
    fn fast(&self, q: &Trial) -> Vec<i64> {
        let w = self.m.w();
        let s = &q.s;
        let p = w.player_at(s);
        let f = w.floor(p);
        let cost = live_field(w, s, p);
        // Pickups and deliveries work from a neighbouring tile, even for a
        // solid recipient. Stairs and pressure plates instead require entry.
        let reach = |a| {
            w.around(a)
                .map(|b| cost[w.cell(b)])
                .fold(cost[w.cell(a)], i64::min)
        };
        let (mut goal, mut key, mut goods, mut free, mut bonus) = (FAR, FAR, FAR, FAR, FAR);
        let (mut loaded, mut own_free) = (self.win.goods.is_empty(), false);
        let (mut scale, mut required, mut lure) = (FAR, false, 0);
        let mut latched = false;
        for (i, x) in w.specs.iter().enumerate() {
            let b = s.bodies[i];
            let needed = self.win.goods.contains(&x.tag);
            if b.place == Place::Held(w.player) && needed {
                loaded = true;
                own_free |= x.price == 0;
            }
            let Some(a) = b.at() else { continue };
            if w.floor(a) != f {
                continue;
            }
            if self.win.near.contains(&x.tag) {
                goal = goal.min(reach(a));
            }
            if x.exit.is_some_and(|dst| w.floor(dst) > f) {
                goal = goal.min(cost[w.cell(a)]);
            }
            if needed {
                goods = goods.min(reach(a));
                if x.price == 0 {
                    free = free.min(reach(a));
                }
            }
            if x.key > 0 {
                key = key.min(reach(a));
            }
            if self.extra.goods.contains(&x.tag) {
                bonus = bonus.min(reach(a));
            }
            if x.pressure == 0 {
                continue;
            }
            if b.active {
                latched = true;
                continue;
            }
            required |= self.win.active.contains(&x.tag);
            scale = scale.min(cost[w.cell(a)]);
            // A loud landing is useful if a sufficiently heavy investigator's
            // shortest path could cross the plate, not just if it heard us.
            for (j, npc) in w.specs.iter().enumerate() {
                let guard = s.bodies[j];
                let (Some(pos), Some((dst, ticks))) = (guard.at(), guard.target) else {
                    continue;
                };
                if !npc.patrol || npc.mass < x.pressure || w.floor(pos) != f {
                    continue;
                }
                let left = self.dist[a][w.cell(pos)];
                let via = left + self.dist[a][w.cell(dst)];
                if left <= i64::from(ticks) && via == self.dist[pos][w.cell(dst)] {
                    lure = lure.max(90 - 12 * left);
                }
            }
        }
        // When a supply is behind a locked door, seek a key rather than
        // converging every queue on the nearest alternative supply.
        let acquire = |d| if d < FAR { d } else { 12 + key.min(15) };
        let travel = if !loaded {
            acquire(goods)
        } else if required {
            scale
        } else {
            goal
        };
        let base = 480 * f as i64 - 14 * s.turn as i64;
        let score = |d: i64| base - 20 * d.min(30);
        let carry = 640 * i64::from(loaded);
        let quick = score(travel) + carry;
        let safe = quick - 240 * i64::from(s.alarm) - 24 * i64::from(w.start.hp - s.hp);
        let pressure = if latched { 100 } else { lure };
        let style = |bit| 1800 * i64::from(q.bits & bit != 0u64);
        let supply = if own_free || self.win.goods.is_empty() {
            safe
        } else {
            score(acquire(free))
        };
        let side = if loaded && !self.m.bonus(s) && bonus < FAR {
            score(bonus) + carry
        } else {
            safe
        };
        vec![
            quick,
            safe + style(1) + pressure,
            supply,
            safe,
            quick + pressure,
            side + 400 * i64::from(self.m.bonus(s)),
            safe + 18 * i64::from(s.gold),
            safe + pressure,
            quick - 5 * s.turn as i64 + pressure,
            quick + style(2) + pressure,
            quick + style(1),
        ]
    }
}
