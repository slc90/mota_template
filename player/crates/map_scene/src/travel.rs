use crate::scene::place_on;
use bevy::prelude::*;
use mota_map::GridPosition;
use mota_project::{
    Hero,
    game::{HeroControl, PendingTravel},
};

/// 只有事件指定落脚对象后，才需要独占世界切换场景。
pub fn travel_pending(pending: Option<Res<PendingTravel>>) -> bool {
    pending.is_some_and(|request| request.0.is_some())
}

/// 消费一次事件请求，直接落在目标对象的当前方格，不再触发落点的楼梯。
pub fn travel(world: &mut World) {
    let Some(target) = world.resource_mut::<PendingTravel>().0.take() else {
        return;
    };
    if let Err(error) = arrive(world, target) {
        tracing::error!(?target, error = %error, "无法前往事件指定的落点");
    }
    if let Ok(mut control) = world
        .query_filtered::<&mut HeroControl, With<Hero>>()
        .single_mut(world)
        && *control == HeroControl::Travel
    {
        *control = HeroControl::Free;
    }
}

fn arrive(world: &mut World, target: Entity) -> Result {
    let map = world
        .get::<ChildOf>(target)
        .ok_or("传送目标缺少所属地图")?
        .parent();
    let position = world
        .get::<GridPosition>(target)
        .ok_or("传送目标缺少方格位置")?
        .clone();
    place_on(world, map, position)
}
