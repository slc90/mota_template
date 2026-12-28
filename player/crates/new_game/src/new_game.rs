use bevy::prelude::*;
use mota_map_index::MapIndex;
use mota_project::{START_MAP, game::begin_game};

/// 从工程指定的起始地图创建新的一局。
pub fn start(world: &mut World) -> Result {
    let index = MapIndex::build(world, &mota_project::maps())?;
    let hero = player_map_scene::open_start(world, &index, START_MAP)?;
    begin_game(world, hero);
    world.insert_resource(index);
    Ok(())
}
