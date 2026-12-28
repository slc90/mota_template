use bevy::prelude::*;
use mota_map_index::{MapIndex, spawn_map};

/// 创建新的一局，按勇士所在位置打开初始楼层。
pub fn start(world: &mut World) -> Result {
    let maps = mota_project::maps();
    let index = MapIndex::build(world, &maps)?;
    let [hero] = index.with::<mota_project::Hero>() else {
        return Err("无法确定起始楼层，整座塔应放置一名勇士".into());
    };
    let map = hero.map;
    let definition = maps.items().nth(map.0).ok_or("找不到勇士所在的地图")?;
    spawn_map(world, map, *definition)?;
    world.insert_resource(mota_project::game::Adventure::default());
    world.insert_resource(index);
    world.insert_resource(maps);
    tracing::info!(map_id = map.0, "已开始新游戏");
    Ok(())
}
