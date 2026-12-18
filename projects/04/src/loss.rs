//! One-sided bounds for this project's installed rules. No inference from
//! blocked paths. Revisit these proofs when adding clocks, respawns or income.
use crate::project::Mission;
use mota_sim::{Condition, Place, State, World};

fn impossible(w: &World, s: &State, c: &Condition) -> bool {
    match c {
        Condition::All(xs) => xs.iter().any(|x| impossible(w, s, x)),
        Condition::Any(xs) => xs.iter().all(|x| impossible(w, s, x)),
        Condition::Carries(tag) | Condition::Near(tag) => !w
            .specs
            .iter()
            .enumerate()
            .any(|(i, x)| x.tag == *tag && s.bodies[i].place != Place::Gone),
        Condition::Quiet => s.alarm,
        Condition::MinHp(n) => s.hp < *n,
        Condition::MinGold(n) => {
            // A deliberately generous upper bound including unreachable bags.
            let remaining: i64 = w
                .specs
                .iter()
                .enumerate()
                .filter(|(i, _)| s.bodies[*i].place != Place::Gone)
                .map(|(_, x)| i64::from(x.coins))
                .sum();
            i64::from(s.gold) + remaining < i64::from(*n)
        }
        Condition::By(n) => s.turn > *n,
        _ => false,
    }
}
impl Mission {
    pub fn missed(&self, s: &State, extra: bool) -> bool {
        impossible(
            self.w(),
            s,
            if extra {
                &self.data.extra
            } else {
                &self.data.win
            },
        )
    }
    pub fn loss(&self, a: &State, b: &State) -> Option<String> {
        for (extra, label, desc) in [
            (false, "主目标", &self.data.goal),
            (true, "额外委托", &self.data.bonus),
        ] {
            if self.missed(b, extra) && !self.missed(a, extra) {
                return Some(format!(
                    "第 {} 回合后，继续前进已无法完成{label}：{desc}。可退回上一步重新选择。",
                    b.turn
                ));
            }
        }
        None
    }
}
