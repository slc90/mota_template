use bevy::prelude::*;
use mota_attributes::Health;
use mota_event::Condition;
use mota_interaction::{Sourced, current_object, hero_component};
use mota_monsters::Monster;

/// 勇士当前生命严格高于给定值。
pub struct HealthAbove(pub u32);
impl<M: Sourced> Condition<M> for HealthAbove {
    fn check(&self, _: &M, w: &World) -> bool {
        hero_component::<Health>(w).is_some_and(|hero| hero.0 > self.0)
    }
}

/// 检查来源怪物是否仍在本层。
pub struct PresentMonster;
impl<M: Sourced> Condition<M> for PresentMonster {
    fn check(&self, msg: &M, world: &World) -> bool {
        current_object(world, msg.source())
            .is_some_and(|entity| world.get::<Monster>(entity).is_some())
    }
}

/// 按从一开始的阶段序号判断当前入场阶段。
pub struct InPhase(pub usize);
impl Condition<crate::PhaseCleared> for InPhase {
    fn check(&self, msg: &crate::PhaseCleared, world: &World) -> bool {
        current_object(world, msg.source())
            .and_then(|entity| world.get::<crate::MonsterProgress>(entity))
            .is_some_and(|progress| progress.cleared() + 1 == self.0)
    }
}
