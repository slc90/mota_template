use crate::{
    camera::View,
    tree::{MapNode, SelectedMap},
};
use bevy::prelude::*;
use mota_map::MapSize;
use mota_map_render::CellSize;

#[derive(Resource)]
pub(super) struct OpenMap {
    pub node: Entity,
    pub root: Entity,
}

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
    let Some(size) = world.get::<MapSize>(root) else {
        world.despawn(root);
        return Err(format!("地图「{}」缺少地图尺寸", definition.name).into());
    };
    let center =
        Vec2::new(size.width as f32, size.height as f32) * world.resource::<CellSize>().0 * 0.5;
    if let Some(previous) = world.remove_resource::<OpenMap>() {
        world.despawn(previous.root);
    }
    world.insert_resource(OpenMap { node, root });
    world.resource_mut::<View>().open(center);
    tracing::debug!(map_name = definition.name, ?node, "切换查看地图");
    Ok(())
}
