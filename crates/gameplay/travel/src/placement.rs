use crate::Visited;
use bevy::prelude::*;
use mota_characters::Hero;
use mota_grid::{GridPosition, MapSize};
use mota_map_index::{CurrentMap, MapId};

/// 新游戏或跨层移动完成，勇士已经站在目标地图上。
#[derive(Event)]
pub struct MapEntered(pub Entity);

/// 在改变位置和访问记录前通知观察者准备换层。准备失败时保留原层。
#[derive(Event)]
pub struct PrepareTravel {
    /// 当前地图根实体。
    pub from: Entity,
    /// 目标地图根实体。
    pub to: Entity,
    /// 即将移入目标楼层的勇士。切换到已在该层的勇士时为空。
    pub arriving: Option<Entity>,
    /// 观察者准备失败时写入错误。
    pub result: Result,
}

/// 直接将勇士放到指定楼层的方格，只更新踏板，不触发沿途伤害或拾取。
pub fn place_hero(world: &mut World, map: MapId, position: GridPosition) -> Result {
    let root = world
        .query_filtered::<(Entity, &MapId), With<MapSize>>()
        .iter(world)
        .find_map(|(root, id)| (*id == map).then_some(root))
        .ok_or("找不到目标地图")?;
    place_on(world, root, position)
}

pub(super) fn place_on(world: &mut World, root: Entity, position: GridPosition) -> Result {
    let old = world.resource::<CurrentMap>().0;
    let map = *world.get::<MapId>(root).ok_or("传送目标不属于地图")?;
    let name = world.get::<Name>(root).ok_or("目标地图缺少名称")?.clone();
    let size = world.get::<MapSize>(root).ok_or("目标地图缺少尺寸")?;
    if position.x >= size.width || position.y >= size.height {
        return Err(format!("落点 ({}, {}) 超出「{}」范围", position.x, position.y, name).into());
    }
    let hero = world.query_filtered::<Entity, With<Hero>>().single(world)?;
    if old != root {
        prepare(world, old, root, Some(hero))?;
        world.entity_mut(hero).insert(ChildOf(root));
        world.entity_mut(root).insert(Visited);
        world.resource_mut::<CurrentMap>().0 = root;
        tracing::info!(
            map_id = map.0,
            map_name = name.as_str(),
            x = position.x,
            y = position.y,
            "已切换楼层"
        );
    }
    world.entity_mut(hero).insert(position);
    world.run_system_cached(mota_interaction::relocated)?;
    if old != root {
        world.trigger(MapEntered(root));
    }

    Ok(())
}

fn prepare(world: &mut World, from: Entity, to: Entity, arriving: Option<Entity>) -> Result {
    let mut request = PrepareTravel {
        from,
        to,
        arriving,
        result: Ok(()),
    };
    world.trigger_ref(&mut request);
    request.result?;
    world.flush();
    Ok(())
}

/// 将视野切到另一名勇士所在的楼层，不移动勇士或触发落脚事件。
pub fn focus_map(world: &mut World, root: Entity) -> Result {
    let old = world.resource::<CurrentMap>().0;
    if old != root {
        prepare(world, old, root, None)?;
        world.entity_mut(root).insert(Visited);
        world.insert_resource(CurrentMap(root));
        world.trigger(MapFocused(root));
    }
    Ok(())
}

/// 因角色切换而查看另一楼层。
#[derive(Event)]
pub struct MapFocused(pub Entity);

/// 找到同塔相邻楼层的楼梯落点，无需事先访问。
pub fn adjacent_landing(
    world: &World,
    root: Entity,
    direction: mota_maps::roles::StairLanding,
) -> Result<(MapId, GridPosition), &'static str> {
    use mota_maps::{
        Destination,
        roles::{NoFloorTools, StairLanding},
    };
    let floor = world.entity(root);
    if floor.contains::<NoFloorTools>() {
        return Err("本层禁止使用上楼器和下楼器");
    }
    let source = floor.components::<&Destination>();
    let (offset, reason) = match direction {
        StairLanding::FromBelow => (1, "本塔没有更高一层"),
        StairLanding::FromAbove => (-1, "本塔没有更低一层"),
    };
    let order = source.order.checked_add_signed(offset).ok_or(reason)?;
    let mut floors = world
        .try_query::<(&MapId, &Destination, &Children)>()
        .ok_or(reason)?;
    let (&map, _, children) = floors
        .iter(world)
        .find(|(_, dest, _)| dest.tower == source.tower && dest.order == order)
        .ok_or(reason)?;
    let position = children
        .iter()
        .find_map(|id| {
            (world.get::<StairLanding>(id) == Some(&direction))
                .then(|| world.entity(id).components::<&GridPosition>().clone())
        })
        .ok_or("相邻楼层没有对应的楼梯落点")?;
    Ok((map, position))
}
