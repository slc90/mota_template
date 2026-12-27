use crate::state::{MapNode, OpenMap, SelectedCell, SelectedMap};
use bevy::prelude::*;
use mota_map::MapSize;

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
    let root = world
        .spawn_scene((definition.scene)())
        .map_err(|error| format!("无法打开地图「{}」：{error}", definition.name))?
        .id();
    if world.get::<MapSize>(root).is_none() {
        world.despawn(root);
        return Err(format!("地图「{}」缺少地图尺寸", definition.name).into());
    }
    if let Some(previous) = world.remove_resource::<OpenMap>() {
        world.despawn(previous.root);
    }
    world.insert_resource(OpenMap {
        node,
        root,
        name: definition.name,
    });
    world.resource_mut::<SelectedCell>().0 = None;
    tracing::debug!(map_name = definition.name, ?node, "切换查看地图");
    Ok(())
}
