use bevy::prelude::*;
use mota_map_index::MapIndex;
use mota_project::{START_MAP, game::Adventure};

/// 从工程指定的起始地图创建新的一局。
pub fn start(world: &mut World) -> Result {
    let index = MapIndex::build(world, &mota_project::maps())?;
    let hero = player_map_scene::open_start(world, &index, START_MAP)?;
    world.insert_resource(Adventure::new(hero));
    world.insert_resource(index);
    Ok(())
}
