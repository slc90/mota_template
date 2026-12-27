use crate::{Adventure, Sourced};
use bevy::prelude::*;
use mota_event::{Condition, EventTarget, Predicate, Target};
use mota_map_index::MapIndex;

#[derive(Condition)]
#[viewer("来源为{0}")]
pub(super) struct Source<T: EventTarget>(pub T);
impl<M: Sourced, T: EventTarget> Condition<M> for Source<T> {
    fn check(&self, msg: &M, world: &World) -> bool {
        world
            .resource::<MapIndex>()
            .with::<T>()
            .contains(&msg.source())
    }
    fn predicate(&self) -> Predicate {
        Predicate::Source {
            role: Target::all::<T>(),
            verb: M::VERB,
        }
    }
}
#[derive(Condition)]
#[viewer("持有宝剑")]
pub(super) struct HasSword;
impl<M: Sourced> Condition<M> for HasSword {
    fn check(&self, _: &M, w: &World) -> bool {
        w.resource::<Adventure>().sword
    }
}
#[derive(Condition)]
#[viewer("生命高于 {0}")]
pub(super) struct HealthAbove(pub u32);
impl<M: Sourced> Condition<M> for HealthAbove {
    fn check(&self, _: &M, w: &World) -> bool {
        w.resource::<Adventure>().health > self.0
    }
}
#[derive(Condition)]
#[viewer("对话结束")]
pub(super) struct DialogueClosed;
impl<M: Sourced> Condition<M> for DialogueClosed {
    fn check(&self, _: &M, w: &World) -> bool {
        w.resource::<Adventure>().dialogue.is_empty()
    }
}
#[derive(Condition)]
#[viewer("本次击败尚未结算")]
pub(super) struct Present;
impl<M: Sourced> Condition<M> for Present {
    fn check(&self, msg: &M, w: &World) -> bool {
        !w.resource::<Adventure>().removed.contains(&msg.source())
    }
}

#[derive(Condition)]
#[viewer("持有黄钥匙")]
pub(super) struct HasKey;
impl<M: Sourced> Condition<M> for HasKey {
    fn check(&self, _: &M, w: &World) -> bool {
        w.resource::<Adventure>().keys > 0
    }
}
