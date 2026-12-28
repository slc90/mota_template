use bevy::prelude::*;
use mota_map::{GridPosition, MapDefinition, MapSize};
use mota_map_index::{MapId, MapIndex, spawn_map};
use mota_map_render::show_map;
use mota_project::{Hero, attributes::*};

/// 打开起始地图，返回本局唯一且具有属性的勇士。
pub fn open_start(
    world: &mut World,
    index: &MapIndex,
    start: &'static MapDefinition,
) -> Result<Entity> {
    let id = index
        .id(start)
        .ok_or_else(|| format!("起始地图「{}」未登记", start.name))?;
    let root = spawn_map(world, id, start)?;
    let heroes = heroes_on(world, root).collect::<Vec<_>>();
    let [hero] = heroes.as_slice() else {
        world.despawn(root);
        return Err(format!("起始地图「{}」应放置一名勇士", start.name).into());
    };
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
        .get(world, *hero)
        .is_err()
    {
        world.despawn(root);
        return Err("起始地图的勇士缺少初始属性".into());
    }
    if let Err(error) = show_map(world, root) {
        world.despawn(root);
        return Err(error);
    }
    tracing::info!(map_id = id.0, map_name = start.name, "已进入起始地图");
    Ok(*hero)
}

fn heroes_on(world: &World, root: Entity) -> impl Iterator<Item = Entity> + '_ {
    world
        .get::<Children>(root)
        .into_iter()
        .flat_map(|children| children.iter())
        .filter(|entity| world.get::<Hero>(*entity).is_some())
}

/// 直接将勇士放到指定楼层的方格，不触发移动和地图交互。
pub fn place_hero(world: &mut World, map: MapId, position: GridPosition) -> Result {
    let (old, &current) = world
        .query_filtered::<(Entity, &MapId), With<MapSize>>()
        .single(world)?;
    let hero = heroes_on(world, old).next().ok_or("当前楼层缺少勇士")?;
    let (definition, size) = world
        .resource::<MapIndex>()
        .map(map)
        .ok_or("找不到目标地图")?;
    if position.x >= size.width || position.y >= size.height {
        return Err(format!(
            "落点 ({}, {}) 超出「{}」范围",
            position.x, position.y, definition.name
        )
        .into());
    }
    if current != map {
        let root = spawn_map(world, map, definition)?;
        // 重访起始楼层时，布局里的初始勇士由本局勇士替代。
        for initial in heroes_on(world, root).collect::<Vec<_>>() {
            world.despawn(initial);
        }
        if let Err(error) = show_map(world, root) {
            world.despawn(root);
            return Err(error);
        }
        world.entity_mut(hero).insert(ChildOf(root));
        world.despawn(old);
        tracing::info!(
            map_id = map.0,
            map_name = definition.name,
            x = position.x,
            y = position.y,
            "已切换楼层"
        );
    }
    world.entity_mut(hero).insert(position);
    Ok(())
}
