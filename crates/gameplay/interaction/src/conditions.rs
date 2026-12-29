use crate::Sourced;
use bevy::prelude::*;
use mota_characters::Hero;
use mota_event::{Condition, EventTarget, Predicate, Target};
use mota_map_index::{CurrentMap, InstanceHandle, MapIndex};

/// 读取本局勇士的一项组件。
pub fn hero_component<T: Component>(world: &World) -> Option<&T> {
    world
        .try_query_filtered::<&T, With<Hero>>()?
        .single(world)
        .ok()
}

/// 检查事件来源是否带有指定角色标记。
pub struct Source<T: EventTarget>(pub T);
impl<M: Sourced, T: EventTarget> Condition<M> for Source<T> {
    fn check(&self, msg: &M, world: &World) -> bool {
        world
            .resource::<MapIndex>()
            .with::<T>()
            .contains(&msg.source())
    }
    fn predicate(&self) -> Predicate {
        Predicate::Source(Target::all::<T>())
    }
}

/// 取得当前楼层尚未移除的来源对象。
pub fn current_object(world: &World, id: InstanceHandle) -> Option<Entity> {
    let children = world.get::<Children>(world.resource::<CurrentMap>().0)?;
    children
        .iter()
        .find(|&entity| world.get::<InstanceHandle>(entity) == Some(&id))
}

/// 检查交互目标是否仍在当前地图。
pub struct OnCurrentMap;
impl Condition<crate::Interact> for OnCurrentMap {
    fn check(&self, msg: &crate::Interact, world: &World) -> bool {
        current_object(world, msg.0).is_some()
    }
}
