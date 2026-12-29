use crate::placement::place_on;
use crate::{PendingTravel, TravelTarget};
use bevy::prelude::*;
use mota_characters::Hero;
use mota_control::HeroControl;
use mota_grid::GridPosition;

/// 只有事件指定落脚目标后，才需要独占世界切换场景。
pub fn travel_pending(pending: Option<Res<PendingTravel>>) -> bool {
    pending.is_some_and(|request| request.0.is_some())
}

/// 消费一次事件请求，直接落在事件指定的方格，不再触发落点的楼梯。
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

fn arrive(world: &mut World, target: TravelTarget) -> Result {
    let target = match target {
        TravelTarget::Floor(root) => {
            let landing = world
                .get::<mota_maps::Destination>(root)
                .ok_or("目标楼层没有传送落脚点")?
                .landing
                .clone();
            return place_on(world, root, landing);
        }
        TravelTarget::Object(entity) => entity,
    };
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
