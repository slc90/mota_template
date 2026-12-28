use crate::state::{MapNode, OpenMap, SelectedCell, SelectedMap};
use bevy::prelude::*;
use mota_map_index::{MapId, spawn_map};

// 在同一次 World 更新中替换场景。相机和树与地图根没有父子关系。
pub(super) fn open_selected(world: &mut World) -> Result {
    let Some(node) = world.resource::<SelectedMap>().0 else {
        return Ok(());
    };
    if world
        .get_resource::<OpenMap>()
        .is_some_and(|map| map.node == node)
    {
        return Ok(());
    }
    let definition = world.get::<MapNode>(node).ok_or("所选地图节点已失效")?.0;
    let id = *world.get::<MapId>(node).ok_or("缺少地图索引")?;
    let root = spawn_map(world, id, definition)?;
    if let Err(error) = mota_map_render::show_map(world, root) {
        world.despawn(root);
        return Err(error);
    }
    if let Some(previous) = world.remove_resource::<OpenMap>() {
        world.despawn(previous.root);
    }
    world.insert_resource(OpenMap {
        node,
        root,
        name: definition.name,
    });
    world.insert_resource(SelectedCell::default());
    tracing::debug!(map_name = definition.name, ?node, "切换查看地图");
    Ok(())
}
