use bevy::prelude::*;
use mota_map_index::MapIndex;
use mota_project::{START_MAP, game::begin_game};

/// 从工程指定的起始地图创建新的一局。
pub fn start(world: &mut World) -> Result {
    let (index, roots) = MapIndex::spawn_all(world, &mota_project::maps())?;
    let hero = match player_map_scene::open_start(world, &index, &roots, START_MAP) {
        Ok(hero) => hero,
        Err(error) => {
            for root in roots {
                world.despawn(root);
            }
            return Err(error);
        }
    };
    begin_game(world, hero);
    world.insert_resource(index);
    Ok(())
}
