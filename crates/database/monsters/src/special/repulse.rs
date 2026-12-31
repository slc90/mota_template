use super::{Nearby, SpecialAttribute, StepEffect, StepOrder};
use crate::MonsterInfo;

/// 阻击。
pub struct Repulse(
    /// 每次阻击的伤害。
    pub u32,
);

impl SpecialAttribute for Repulse {
    fn name(&self) -> &'static str {
        "阻击"
    }

    fn effect(&self, _info: &MonsterInfo) -> String {
        format!("走到相邻四格时损失 {} 点生命，怪物后退一格。", self.0)
    }

    fn on_step(&self, nearby: &Nearby) -> Option<&dyn StepEffect> {
        nearby.adjacent().then_some(self)
    }
}

impl StepEffect for Repulse {
    fn order(&self, _: bevy::prelude::IVec2) -> StepOrder {
        StepOrder::Repulse
    }

    fn loss(&self, _: u32, _: &dyn Fn() -> Option<u64>) -> u32 {
        self.0
    }

    fn retreat(&self) -> bool {
        true
    }
}
