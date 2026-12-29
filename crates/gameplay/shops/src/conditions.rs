use crate::ShopVisit;
use bevy::prelude::*;
use mota_control::ControlOwner;
use mota_event::{Condition, FlowId};
use mota_interaction::{Interact, current_object, hero_component};

/// 检查交互来源是否为本层金币商店。
pub struct AtGoldShop;
impl Condition<Interact> for AtGoldShop {
    fn check(&self, msg: &Interact, world: &World) -> bool {
        current_object(world, msg.0)
            .is_some_and(|entity| world.get::<mota_shops::GoldShop>(entity).is_some())
    }
}

/// 玩家已确认购买或离开。
pub struct ShopAnswered;
impl Condition<Interact> for ShopAnswered {
    fn check(&self, _: &Interact, world: &World) -> bool {
        // 未取得操作权的流程直接跳过，不能等候或消费另一次交易的选择。
        if !hero_component::<ControlOwner>(world)
            .is_some_and(|owner| owner.contains(*world.resource::<FlowId>()))
        {
            return true;
        }
        matches!(
            hero_component::<ShopVisit>(world),
            Some(ShopVisit::Buy(_) | ShopVisit::Leave)
        )
    }
}
