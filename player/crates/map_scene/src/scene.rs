use bevy::prelude::*;
use mota_map::{GridPosition, MapDefinition, MapSize};
use mota_map_index::{CurrentMap, MapId, MapIndex};
use mota_map_render::{hide_map, show_map};
use mota_project::{Hero, attributes::*, game::Visited};

/// 校验全塔唯一的勇士并显示起始楼层。
pub fn open_start(
    world: &mut World,
    index: &MapIndex,
    roots: &[Entity],
    start: &'static MapDefinition,
) -> Result<Entity> {
    let id = index
        .id(start)
        .ok_or_else(|| format!("起始地图「{}」未登记", start.name))?;
    let root = *roots.get(id.0).ok_or("起始地图缺少根实体")?;
    let (hero, parent) = world
        .query_filtered::<(Entity, &ChildOf), With<Hero>>()
        .single(world)
        .map_err(|_| "整座塔应放置一名勇士")?;
    if parent.parent() != root {
        return Err(format!("勇士应放置在起始地图「{}」", start.name).into());
    }
    if world
        .query::<(
            &Level,
            &Health,
            &Attack,
            &Defense,
            &Shield,
            &Experience,
            &Gold,
        )>()
        .get(world, hero)
        .is_err()
    {
        return Err("起始地图的勇士缺少初始属性".into());
    }
    show_map(world, root)?;
    world.entity_mut(root).insert(Visited);
    world.insert_resource(CurrentMap(root));
    tracing::info!(map_id = id.0, map_name = start.name, "已进入起始地图");
    Ok(hero)
}

/// 直接将勇士放到指定楼层的方格，不触发移动和地图交互。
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
        // 在勇士换层前一并释放他的旧精灵。素材解析失败时恢复原楼层。
        hide_map(world, old);
        world.entity_mut(hero).insert(ChildOf(root));
        if let Err(error) = show_map(world, root) {
            world.entity_mut(hero).insert(ChildOf(old));
            show_map(world, old)?;
            return Err(error);
        }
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
    Ok(())
}
