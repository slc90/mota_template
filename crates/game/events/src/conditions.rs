use bevy::prelude::*;
use mota_characters::Hero;
use mota_control::{ControlOwner, HeroControl};
use mota_event::{Condition, FlowId};
use mota_interaction::Interact;

pub(super) struct Sealed;
impl Condition<crate::DragonSealReleased> for Sealed {
    fn check(&self, _: &crate::DragonSealReleased, w: &World) -> bool {
        w.try_query_filtered::<(), With<mota_maps::roles::DragonSealDoor>>()
            .is_some_and(|mut q| q.single(w).is_ok())
    }
}

/// 直接发送的交互消息也要遵守剧情、商店和换层的操作限制。
pub(super) struct CanInteract;

impl Condition<Interact> for CanInteract {
    fn check(&self, _: &Interact, world: &World) -> bool {
        let Some(mut heroes) = world.try_query_filtered::<(Entity, &HeroControl), With<Hero>>()
        else {
            return false;
        };
        let Ok((hero, control)) = heroes.single(world) else {
            return false;
        };
        let request = world.resource::<FlowId>();
        if let Some(owner) = world.get::<ControlOwner>(hero) {
            tracing::error!(?hero, holder = %owner, request = %request, "勇士已被其他流程接管，无法交互");
            return false;
        }
        if !matches!(control, HeroControl::Free | HeroControl::Interacting) {
            tracing::error!(?hero, holder = ?control, request = %request, "勇士当前无法交互");
            return false;
        }
        true
    }
}
