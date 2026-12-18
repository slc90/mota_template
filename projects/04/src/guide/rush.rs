use super::{Guide, Trial};
use mota_sim::*;
use std::{cmp::Reverse, collections::BinaryHeap};

// Predict arrivals with the same obstacles and tie-breaking as the simulation.
// This is only a forecast: after another action the route may change.
fn arrivals(w: &World, s: &State, floor: usize) -> [u8; 256] {
    let mut eta = [u8::MAX; 256];
    if !w.specs.iter().enumerate().any(|(i, x)| {
        x.pressure > 0
            && !s.bodies[i].active
            && s.bodies[i].at().is_some_and(|a| w.floor(a) == floor)
    }) {
        return eta;
    }
    for (i, x) in w.specs.iter().enumerate() {
        let b = s.bodies[i];
        let (Some(at), Some((dst, ticks))) = (b.at(), b.target) else {
            continue;
        };
        if !x.patrol || b.down || w.floor(at) != floor || at == dst {
            continue;
        }
        let Some(path) = w.path(s, at, dst) else {
            continue;
        };
        for (t, &p) in path.iter().take(ticks as usize).enumerate() {
            for j in s.here(p) {
                let plate = &w.specs[j];
                if plate.pressure > 0
                    && !s.bodies[j].active
                    && x.mass + w.pressure(s, p) >= plate.pressure
                {
                    let time = &mut eta[plate.channel as usize];
                    *time = (*time).min(t as u8 + 1);
                }
            }
        }
    }
    eta
}

// A weighted field on the current floor only. A blocker that can be removed
// incurs a surcharge; locks with no matching key are walls until acquisition.
// These are estimates, not claims about which interactions are feasible.
const FAR: i64 = 1000;
fn live_field(w: &World, s: &State, p: At, eta: &[u8; 256]) -> Vec<i64> {
    let floor = w.floor(p);
    let mut opens = vec![0i64; w.grid.area()];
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
            } else if eta[x.channel as usize] != u8::MAX {
                opens[w.cell(a)] = i64::from(eta[x.channel as usize]);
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
    let mut todo = BinaryHeap::from([Reverse((0i64, p))]);
    while let Some(Reverse((d, a))) = todo.pop() {
        if cost[w.cell(a)] != d {
            continue;
        }
        for b in w.around(a) {
            let i = w.cell(b);
            // A latch opens after movement. Approach while the investigator
            // is on the way; enter no earlier than the following tick.
            let arrival = d.max(opens[i]) + toll[i];
            if !w.walls[b] && arrival < cost[i] {
                cost[i] = arrival;
                todo.push(Reverse((cost[i], b)));
            }
        }
    }
    cost
}

impl Guide<'_> {
    pub fn rush(mut self) -> Self {
        self.rushing = true;
        self
    }

    pub(super) fn fast(&self, q: &Trial) -> Vec<i64> {
        let w = self.m.w();
        let s = &q.s;
        let p = w.player_at(s);
        let f = w.floor(p);
        let eta = arrivals(w, s, f);
        let cost = live_field(w, s, p, &eta);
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
        let mut straight = FAR;
        let mut ahead = 0;
        for (i, x) in w.specs.iter().enumerate() {
            let b = s.bodies[i];
            let needed = self.win.goods.contains(&x.tag);
            if b.place == Place::Held(w.player) && needed {
                loaded = true;
                own_free |= x.price == 0;
            }
            let Some(a) = b.at() else { continue };
            // The pace lanes compare prefixes across floors by remaining
            // travel, so a long detour upstairs cannot bury a faster prefix.
            if w.floor(a) > f && x.exit.is_some_and(|dst| w.floor(dst) < w.floor(a)) {
                ahead += self.from_landing(w, a);
            }
            if w.floor(a) != f {
                continue;
            }
            if self.win.near.contains(&x.tag) {
                goal = goal.min(reach(a));
                straight = straight.min((self.dist[a][w.cell(p)] - 1).max(0));
            }
            if x.exit.is_some_and(|dst| w.floor(dst) > f) {
                goal = goal.min(cost[w.cell(a)]);
                straight = straight.min(self.dist[a][w.cell(p)] + 1);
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
            let ticks = eta[x.channel as usize];
            if ticks != u8::MAX {
                lure = lure.max(100 - 10 * i64::from(ticks));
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
                    lure = lure.max(35 - 6 * left);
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
        let pace = if loaded && straight < FAR {
            // Compare full remaining travel including stairs. Dropping a mandatory
            // article just before delivery must not outrank a promising prefix.
            -20 * (s.turn as i64 + straight + ahead) - (straight + ahead) + pressure / 12
        } else {
            -5000 + quick
        };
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
            pace - 24 * i64::from(w.start.hp - s.hp),
            quick + style(2) + pressure,
            pace + style(1),
        ]
    }
    fn from_landing(&self, w: &World, a: At) -> i64 {
        let mut best = FAR;
        for (i, x) in w.specs.iter().enumerate() {
            let Some(b) = w.start.bodies[i].at() else {
                continue;
            };
            if w.floor(a) != w.floor(b) {
                continue;
            }
            let d = self.dist[a][w.cell(b)];
            if x.exit.is_some_and(|dst| w.floor(dst) > w.floor(b)) {
                best = best.min(d + 1);
            }
            if self.win.near.contains(&x.tag) {
                best = best.min((d - 1).max(0));
            }
        }
        if best < FAR { best } else { 0 }
    }
}
