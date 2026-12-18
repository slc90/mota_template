//! Project telemetry only. Never feeds into legality or victory.
use crate::project::Mission;
use mota_sim::*;
const LABELS: [&str; 12] = [
    "购买",
    "擅拿",
    "开锁",
    "破墙",
    "凿墙",
    "战斗",
    "引开",
    "自身压秤",
    "物件压秤",
    "巡卫压秤",
    "推箱",
    "搬甲",
];
// Final signatures occupy their own range, independent of the search hints.
const FINAL: u64 = 1 << 48;
const SHIFT: usize = 16;
const BOUGHT: u32 = 1;
const TAKEN: u32 = 2;
const FREE: u32 = 4;
const KEY: u32 = 8;
const SMASH: u32 = 16;
const DIG: u32 = 32;
const FIGHT: u32 = 64;
const LURE: u32 = 128;
const RELAY: u32 = 256;
const SCALE: u32 = 512;
const SELF: u32 = 1024;
const OBJECT: u32 = 2048;
const GUARD: u32 = 4096;
const ARMOR: u32 = 8192;
const PURCHASED_KEY: u32 = 16384;
const TAKEN_KEY: u32 = 32768;
const OUTCOMES: &[(u32, &str)] = &[
    (BOUGHT, "购买交付"),
    (TAKEN, "擅拿交付"),
    (FREE, "拾取交付"),
    (PURCHASED_KEY, "购买钥匙"),
    (TAKEN_KEY, "擅拿钥匙"),
    (KEY, "开锁通行"),
    (SMASH, "破墙通行"),
    (DIG, "凿墙通行"),
    (FIGHT, "战斗过岗"),
    (LURE, "引开过岗"),
    (RELAY, "信号门"),
    (SCALE, "秤门"),
    (SELF, "自身负重压秤"),
    (OBJECT, "物件压秤"),
    (GUARD, "巡卫压秤"),
    (ARMOR, "倒地者压秤"),
];

pub fn tags(bits: u64) -> String {
    let labels: Vec<_> = if bits & FINAL != 0 {
        let used = (bits >> SHIFT) as u32;
        OUTCOMES
            .iter()
            .filter_map(|&(flag, name)| (used & flag != 0).then_some(name))
            .collect()
    } else {
        LABELS
            .iter()
            .enumerate()
            .filter_map(|(i, &name)| (bits & (1 << i) != 0).then_some(name))
            .collect()
    };
    if labels.is_empty() {
        "直接通行".into()
    } else {
        labels.join(" · ")
    }
}

#[derive(Clone, PartialEq, Eq)]
pub struct Trial {
    pub s: State,
    pub bits: u64,
    // Copy on write only for first acquisition, latch or opening. Indexed by world ID.
    source: std::sync::Arc<Vec<u32>>,
    passed: u32,
    entering: Option<(At, u32)>,
}
impl Trial {
    pub fn new(s: State) -> Self {
        Self {
            source: std::sync::Arc::new(vec![0; s.bodies.len()]),
            s,
            bits: 0,
            passed: 0,
            entering: None,
        }
    }
    pub fn same_history(&self, other: &Self) -> bool {
        self.bits == other.bits
            && self.passed == other.passed
            && self.entering == other.entering
            && self.source == other.source
    }
    pub fn outcome(&self, m: &Mission) -> u64 {
        let used = self.passed | self.required(m.w(), &m.data.win);
        FINAL | (u64::from(used) << SHIFT)
    }
    fn required(&self, w: &World, c: &Condition) -> u32 {
        match c {
            Condition::All(cs) => cs.iter().fold(0, |mask, c| mask | self.required(w, c)),
            Condition::Any(cs) => cs
                .iter()
                .find(|p| p.matches(w, &self.s))
                .map_or(0, |p| self.required(w, p)),
            // Conditions do not choose a particular copy. Use one stable witness, not a new class for duplicates.
            Condition::Carries(tag) => self
                .s
                .held(w.player)
                .filter(|&i| w.specs[i].tag == *tag)
                .map(|i| {
                    if self.source[i] == 0 {
                        FREE
                    } else {
                        self.source[i]
                    }
                })
                .min()
                .unwrap_or(0),
            Condition::Active(tag) => w
                .specs
                .iter()
                .enumerate()
                .find(|(i, x)| x.tag == *tag && self.s.bodies[*i].active)
                .map_or(0, |(i, _)| self.source[i]),
            _ => 0,
        }
    }
    fn record(&mut self, i: Id, source: u32) {
        std::sync::Arc::make_mut(&mut self.source)[i] = source;
    }
    // A step onto a gate followed by retreat to the same tile isn't a crossing.
    fn walk(&mut self, w: &World, from: At, to: At) {
        if let Some((entry, mask)) = self.entering.take()
            && entry != to
        {
            self.passed |= mask;
        }
        let mut mask = 0;
        for i in w.start.here(to) {
            let x = &w.specs[i];
            if !x.solid {
                continue;
            }
            if x.patrol {
                mask |= if self.source[i] == FIGHT { FIGHT } else { LURE };
            } else if self.s.bodies[i].active {
                mask |= self.source[i];
            }
        }
        if mask != 0 {
            self.entering = Some((from, mask));
        }
    }
    pub fn advance(&self, m: &Mission, a: Action) -> Result<Self, String> {
        let w = m.w();
        let (s, events) = m.step(&self.s, a)?;
        let mut next = Self {
            s,
            bits: self.bits,
            source: self.source.clone(),
            passed: self.passed,
            entering: self.entering,
        };
        match a {
            Action::Buy(i) => next.record(i, BOUGHT),
            Action::Take(i) if w.specs[i].price > 0 && !self.s.bodies[i].claimed => {
                next.record(i, TAKEN)
            }
            Action::Break(i) => next.record(i, if self.s.hp == next.s.hp { DIG } else { SMASH }),
            Action::Unlock(i) => {
                let key = self
                    .s
                    .held(w.player)
                    .filter(|&j| w.specs[j].key == w.specs[i].lock)
                    .map(|j| match self.source[j] {
                        BOUGHT => PURCHASED_KEY,
                        TAKEN => TAKEN_KEY,
                        _ => 0,
                    })
                    .min()
                    .unwrap_or(0);
                next.record(i, KEY | key);
            }
            Action::Strike(i) if self.s.bodies[i].place == w.start.bodies[i].place => {
                next.record(i, FIGHT)
            }
            Action::Walk(to) => next.walk(w, w.player_at(&self.s), to),
            Action::Cross(_) => next.entering = None,
            _ => {}
        }
        let mut tick = false;
        let mut bits = self.bits;
        for ev in &events {
            match ev.fact {
                Fact::Tick => tick = true,
                Fact::Pressure(i, n) if n >= w.specs[i].pressure && next.source[i] == 0 => {
                    let load = pressure(w, &self.s, &next.s, i, tick);
                    next.record(i, load);
                }
                Fact::Opened(i) => {
                    let Some(Event {
                        fact: Fact::Pulse(_),
                        cause,
                    }) = ev.cause.map(|p| events[p])
                    else {
                        continue;
                    };
                    let source = match cause.map(|n| events[n].fact) {
                        Some(Fact::Pressure(sensor, _)) => SCALE | next.source[sensor],
                        _ => RELAY,
                    };
                    next.record(i, source);
                }
                _ => {}
            }
            let s = &next.s;
            let feature = match ev.fact {
                Fact::Intent(Action::Buy(_)) => 0,
                Fact::Offense(_) if matches!(a, Action::Take(_)) => 1,
                Fact::Intent(Action::Unlock(_)) => 2,
                Fact::Intent(Action::Break(_)) if s.hp == self.s.hp => 4,
                Fact::Intent(Action::Break(_)) => 3,
                Fact::Fell(_) => 5,
                Fact::Moved(i, _, _)
                    if w.specs[i].patrol && !s.bodies[i].down && s.bodies[i].target.is_some() =>
                {
                    6
                }
                Fact::Pressure(i, n) if n >= w.specs[i].pressure => {
                    let at = s.bodies[i].at().unwrap();
                    if s.here(at).any(|j| j == w.player) {
                        7
                    } else if s.here(at).any(|j| w.specs[j].patrol && !s.bodies[j].down) {
                        9
                    } else {
                        8
                    }
                }
                Fact::Intent(Action::Push(..)) => 10,
                Fact::Intent(Action::Take(id)) if s.bodies[id].down => 11,
                _ => continue,
            };
            bits |= 1 << feature;
        }
        next.bits = bits;
        Ok(next)
    }
}

// An action can latch a scale before patrols move on Tick. Restore their positions
// for that reading, but keep the player's new inventory and movement.
fn pressure(w: &World, before: &State, s: &State, i: Id, tick: bool) -> u32 {
    let at = s.bodies[i].at();
    let need = w.specs[i].pressure;
    let mut groups = [(GUARD, 0), (ARMOR, 0), (OBJECT, 0), (SELF, 0)];
    for (j, x) in w.specs.iter().enumerate() {
        let b = s.bodies[j];
        let live = x.patrol && !b.down;
        let pos = if live && !tick {
            before.bodies[j].at()
        } else {
            b.at()
        };
        let held = b.place == Place::Held(w.player) && s.bodies[w.player].at() == at;
        if !held && pos != at {
            continue;
        }
        let group = if live {
            0
        } else if b.down {
            1
        } else if held || j == w.player {
            3
        } else {
            2
        };
        groups[group].1 += x.mass;
    }
    // Don't count incidental extra weight when one source is sufficient.
    groups.sort_by_key(|&(_, mass)| std::cmp::Reverse(mass));
    let (mut total, mut flags) = (0, 0);
    for (flag, mass) in groups {
        total += mass;
        flags |= flag;
        if total >= need {
            break;
        }
    }
    flags
}
