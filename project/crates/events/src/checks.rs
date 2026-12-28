use crate::{DialogueQueue, Inventory, Sourced, state::RemovedObjects};
use bevy::prelude::*;
use mota_event::{Condition, EventTarget, Predicate, Target};
use mota_map_index::MapIndex;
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

pub(super) struct Present;
impl<M: Sourced> Condition<M> for Present {
    fn check(&self, msg: &M, w: &World) -> bool {
        !w.resource::<RemovedObjects>().0.contains(&msg.source())
    }
}

pub(super) struct HasKey;
impl<M: Sourced> Condition<M> for HasKey {
    fn check(&self, _: &M, w: &World) -> bool {
        hero_component::<Inventory>(w).is_some_and(|bag| bag.yellow_keys > 0)
    }
}
