use bevy::prelude::*;
use mota_map::MapSize;
use mota_map_index::{MapIndex, spawn_map};
use mota_map_render::CellSize;
use player_window::GameCanvas;

/// 创建新的一局，按勇士所在位置打开初始楼层。
pub fn start(world: &mut World) -> Result {
    let maps = mota_project::maps();
    let index = MapIndex::build(world, &maps)?;
    let [hero] = index.with::<mota_project::Hero>() else {
        return Err("无法确定起始楼层，整座塔应放置一名勇士".into());
    };
    let map = hero.map;
    let definition = maps.items().nth(map.0).ok_or("找不到勇士所在的地图")?;
    let root = spawn_map(world, map, *definition)?;
    let size = world.get::<MapSize>(root).ok_or("起始地图缺少尺寸")?;
    let extent = Vec2::new(size.width as f32, size.height as f32) * world.resource::<CellSize>().0;
    let camera = world
        .resource::<GameCanvas>()
        .camera(extent, ClearColorConfig::Default);
    world.spawn((
        camera,
        Transform::from_translation((extent * 0.5).extend(0.)),
    ));
    world.insert_resource(mota_project::game::Adventure::default());
    world.insert_resource(index);
    world.insert_resource(maps);
    tracing::info!(map_id = map.0, "已开始新游戏");
    Ok(())
}
