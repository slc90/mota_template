use bevy::prelude::*;
use mota_grid::MapSize;
use mota_map::MapDefinition;

/// 地图在工程目录深度优先遍历中的位置，与显示名称无关。
#[derive(
    Component,
    Reflect,
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Hash,
    serde::Serialize,
    serde::Deserialize,
)]
#[reflect(Component, Hash, PartialEq)]
pub struct MapId(pub usize);

/// 本局当前楼层的根实体。沿其 Children 访问楼层中的游戏对象。
#[derive(Resource, Reflect, Clone, Copy)]
#[reflect(Resource)]
pub struct CurrentMap(pub Entity);

/// 在同一份工程中跨场景重建保留的实例身份，不能跨工程版本持久化。
#[derive(
    Component,
    Reflect,
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Hash,
    serde::Serialize,
    serde::Deserialize,
)]
#[reflect(Component, Hash, PartialEq)]
pub struct InstanceHandle {
    /// 实例在工程定义中首次放置的地图。运行中的归属由 ChildOf 决定。
    pub map: MapId,
    /// 布局展开后在地图根的子对象中的位置。
    pub ordinal: usize,
    /// 掉落道具沿用来源怪物的布局序号，但拥有独立的交互身份。
    pub is_drop: bool,
}

/// 创建地图并在任何游戏状态被应用前绑定实例句柄。
pub fn spawn_map(world: &mut World, map: MapId, definition: &MapDefinition) -> Result<Entity> {
    let root = world
        .spawn_scene((definition.scene)())
        .map_err(|e| format!("无法打开地图「{}」：{e}", definition.name))?
        .id();
    if world.get::<MapSize>(root).is_none() {
        world.despawn(root);
        return Err(format!("地图「{}」缺少地图尺寸", definition.name).into());
    }
    world
        .entity_mut(root)
        .insert((map, Name::new(definition.name)));
    let objects: Vec<_> = world
        .get::<Children>(root)
        .into_iter()
        .flat_map(|children| children.iter())
        .collect();
    for (ordinal, entity) in objects.into_iter().enumerate() {
        world.entity_mut(entity).insert(InstanceHandle {
            map,
            ordinal,
            is_drop: false,
        });
    }
    Ok(root)
}
