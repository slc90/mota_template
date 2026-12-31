use super::{Nearby, SpecialAttribute, StepEffect, StepOrder};
use crate::MonsterInfo;

/// 领域相对战斗格的范围。
#[derive(Clone, Copy)]
pub enum Area {
    /// 上下左右相邻四格。
    Cross,
    /// 以战斗格为中心，向各方向延伸的格数。
    Square(u32),
}

/// 领域。
pub struct Zone(
    /// 领域形状与范围。
    pub Area,
    /// 每步损失的生命。
    pub u32,
);

impl SpecialAttribute for Zone {
    fn name(&self) -> &'static str {
        "领域"
    }

    fn effect(&self, _info: &MonsterInfo) -> String {
        match self.0 {
            Area::Cross => format!("走到上下左右相邻的方格时损失 {} 点生命。", self.1),
            Area::Square(r) => format!("在周围 {r} 格内每走一步损失 {} 点生命。", self.1),
        }
    }

    fn on_step(&self, nearby: &Nearby) -> Option<&dyn StepEffect> {
        let inside = match self.0 {
            Area::Cross => nearby.adjacent(),
            Area::Square(r) => nearby.offset.abs().max_element() <= r as i32,
        };
        inside.then_some(self)
    }
}

impl StepEffect for Zone {
    fn order(&self, _: bevy::prelude::IVec2) -> StepOrder {
        StepOrder::Zone
    }

    fn loss(&self, _: u32, _: &dyn Fn() -> Option<u64>) -> u32 {
        self.1
    }
}
