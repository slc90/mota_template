use crate::{Adventure, Sourced};
use bevy::prelude::*;
use mota_event::{Condition, EventTarget, Predicate, Target};
use mota_map_index::MapIndex;
use mota_project_database::characters::HeroAttributes;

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
        w.resource::<Adventure>().sword
    }
}

pub(super) struct HealthAbove(pub u32);
impl<M: Sourced> Condition<M> for HealthAbove {
    fn check(&self, _: &M, w: &World) -> bool {
        w.get::<HeroAttributes>(w.resource::<Adventure>().hero)
            .is_some_and(|hero| hero.health > self.0)
    }
}

pub(super) struct DialogueClosed;
impl<M: Sourced> Condition<M> for DialogueClosed {
    fn check(&self, _: &M, w: &World) -> bool {
        w.resource::<Adventure>().dialogue.is_empty()
    }
}

pub(super) struct Present;
impl<M: Sourced> Condition<M> for Present {
    fn check(&self, msg: &M, w: &World) -> bool {
        !w.resource::<Adventure>().removed.contains(&msg.source())
    }
}

pub(super) struct HasKey;
impl<M: Sourced> Condition<M> for HasKey {
    fn check(&self, _: &M, w: &World) -> bool {
        w.resource::<Adventure>().keys > 0
    }
}
