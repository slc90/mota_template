use super::{Nearby, SpecialAttribute, StepEffect, StepOrder};
use crate::MonsterInfo;
use bevy::prelude::IVec2;

/// 夹击。
pub struct Pincer {
    /// 固定伤害，零表示半血。
    pub damage: u32,
    /// 是否按单只怪物的战斗损失封顶。
    pub capped: bool,
}

impl SpecialAttribute for Pincer {
    fn name(&self) -> &'static str {
        "夹击"
    }

    fn effect(&self, _info: &MonsterInfo) -> String {
        let amount = if self.damage == 0 {
            "当前生命的一半".into()
        } else {
            format!("{} 点生命", self.damage)
        };
        let cap = if self.capped {
            "，不超过与其中一只战斗的预计损失"
        } else {
            ""
        };
        format!("走到两只同种怪物之间时损失{amount}{cap}。")
    }

    fn on_step(&self, nearby: &Nearby) -> Option<&dyn StepEffect> {
        // 每对只由右侧或上方的怪物触发一次。
        ((nearby.offset == IVec2::X || nearby.offset == IVec2::Y) && (nearby.opposite)())
            .then_some(self)
    }
}

impl StepEffect for Pincer {
    fn order(&self, offset: bevy::prelude::IVec2) -> StepOrder {
        if offset.x != 0 {
            StepOrder::Horizontal
        } else {
            StepOrder::Vertical
        }
    }

    fn loss(&self, health: u32, forecast: &dyn Fn() -> Option<u64>) -> u32 {
        let damage = if self.damage == 0 {
            health / 2
        } else {
            self.damage
        };
        if self.capped
            && let Some(limit) = forecast()
        {
            return u64::from(damage).min(limit) as u32;
        }
        damage
    }
}
