//! Small, read-only predicates over a local snapshot. No authoring of routes.
use crate::*;
use serde::Deserialize;
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Condition {
    All(Vec<Condition>),
    Any(Vec<Condition>),
    Not(Box<Condition>),
    Carries(String),
    Near(String),
    Active(String),
    Down(String),
    Quiet,
    MinGold(i32),
    MinHp(i32),
    By(u32),
}
impl Condition {
    pub fn validate(&self, w: &World) -> Result<(), String> {
        match self {
            Self::All(v) | Self::Any(v) => {
                if v.is_empty() {
                    return Err("空条件组".into());
                }
                for p in v {
                    p.validate(w)?
                }
            }
            Self::Not(p) => p.validate(w)?,
            Self::Carries(tag) | Self::Near(tag) | Self::Active(tag) | Self::Down(tag) => {
                if tag.is_empty() || !w.specs.iter().any(|x| &x.tag == tag) {
                    return Err(format!("未绑定的对象标签 {tag}"));
                }
            }
            _ => {}
        }
        Ok(())
    }
    pub fn matches(&self, w: &World, s: &State) -> bool {
        match self {
            Self::All(v) => v.iter().all(|p| p.matches(w, s)),
            Self::Any(v) => v.iter().any(|p| p.matches(w, s)),
            Self::Not(p) => !p.matches(w, s),
            Self::Carries(tag) => s.held(w.player).any(|i| w.specs[i].tag == *tag),
            Self::Near(tag) => w.specs.iter().enumerate().any(|(i, x)| {
                x.tag == *tag
                    && s.bodies[i]
                        .at()
                        .is_some_and(|a| w.dist(a, w.player_at(s)) <= 1)
            }),
            Self::Active(tag) => s
                .bodies
                .iter()
                .enumerate()
                .any(|(i, b)| b.active && w.specs[i].tag == *tag),
            Self::Down(tag) => s
                .bodies
                .iter()
                .enumerate()
                .any(|(i, b)| b.down && w.specs[i].tag == *tag),
            Self::Quiet => !s.alarm,
            Self::MinGold(n) => s.gold >= *n,
            Self::MinHp(n) => s.hp >= *n,
            Self::By(n) => s.turn <= *n,
        }
    }
}
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Signal {
    pub when: Condition,
    pub channel: u8,
}
/// At the turn boundary, only send signals with an outstanding receiver.
pub const CONTRACTS: Rule = Rule {
    name: "contracts",
    offer: |_, _, _| {},
    react: |t, f| {
        if let Fact::Tick = f {
            for k in &t.w.signals {
                let wanted = t.w.specs.iter().enumerate().any(|(i, x)| {
                    x.channel == k.channel && x.pressure == 0 && !t.state.bodies[i].active
                });
                if wanted && k.when.matches(t.w, &t.state) {
                    t.emit(Fact::Pulse(k.channel))
                }
            }
        }
    },
};
