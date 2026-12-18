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
pub fn tags(bits: u64) -> String {
    if bits == 0 {
        return "直接通行".into();
    }
    LABELS
        .iter()
        .enumerate()
        .filter_map(|(i, x)| (bits & (1 << i) != 0).then_some(*x))
        .collect::<Vec<_>>()
        .join(" · ")
}
#[derive(Clone, PartialEq, Eq)]
pub struct Trial {
    pub s: State,
    pub bits: u64,
}
impl Trial {
    pub fn advance(&self, m: &Mission, a: Action) -> Result<Self, String> {
        let w = m.w();
        let (s, events) = m.step(&self.s, a)?;
        let mut bits = self.bits;
        for ev in &events {
            let feature = match ev.fact {
                Fact::Intent(Action::Buy(_)) => 0,
                Fact::Offense(_) if matches!(a, Action::Take(_)) => 1,
                Fact::Intent(Action::Unlock(_)) => 2,
                Fact::Intent(Action::Break(_)) => {
                    if s.hp == self.s.hp {
                        4
                    } else {
                        3
                    }
                }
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
        Ok(Self { s, bits })
    }
}
