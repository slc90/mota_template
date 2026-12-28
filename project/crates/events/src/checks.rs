use crate::{DialogueQueue, Inventory, Sourced};
use bevy::prelude::*;
use mota_event::{Condition, EventTarget, Predicate, Target};
use mota_map_index::{CurrentMap, InstanceHandle, MapIndex};
use mota_project_database::monsters::Monster;
use mota_project_database::{attributes::Health, characters::Hero};

fn hero_component<T: Component>(world: &World) -> Option<&T> {
    world
        .try_query_filtered::<&T, With<Hero>>()?
        .single(world)
        .ok()
}

pub(super) struct Source<T: EventTarget>(pub T);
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

pub(super) struct HasSword;
impl<M: Sourced> Condition<M> for HasSword {
    fn check(&self, _: &M, w: &World) -> bool {
        hero_component::<Inventory>(w).is_some_and(|bag| bag.sword)
    }
}

pub(super) struct HealthAbove(pub u32);
impl<M: Sourced> Condition<M> for HealthAbove {
    fn check(&self, _: &M, w: &World) -> bool {
        hero_component::<Health>(w).is_some_and(|hero| hero.0 > self.0)
    }
}

pub(super) struct DialogueClosed;
impl<M: Sourced> Condition<M> for DialogueClosed {
    fn check(&self, _: &M, w: &World) -> bool {
        w.resource::<DialogueQueue>().0.is_empty()
    }
}

// 只在当前楼层的直接子对象中确认交互来源。被移除的对象不能再次结算。
fn current_object(world: &World, id: InstanceHandle) -> Option<Entity> {
    let children = world.get::<Children>(world.resource::<CurrentMap>().0)?;
    children
        .iter()
        .find(|&entity| world.get::<InstanceHandle>(entity) == Some(&id))
}

pub(super) struct OnCurrentMap;
impl Condition<crate::Interact> for OnCurrentMap {
    fn check(&self, msg: &crate::Interact, world: &World) -> bool {
        current_object(world, msg.0).is_some()
    }
}

pub(super) struct PresentMonster;
impl Condition<crate::MonsterDefeated> for PresentMonster {
    fn check(&self, msg: &crate::MonsterDefeated, world: &World) -> bool {
        current_object(world, msg.0).is_some_and(|entity| world.get::<Monster>(entity).is_some())
    }
}

pub(super) struct HasKey;
impl<M: Sourced> Condition<M> for HasKey {
    fn check(&self, _: &M, w: &World) -> bool {
        hero_component::<Inventory>(w).is_some_and(|bag| bag.yellow_keys > 0)
    }
}
