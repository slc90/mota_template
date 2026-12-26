use bevy::prelude::Scene;
use mota_group::{Group, GroupEntry};

/// 按工程定义的顺序组织地图与子分组。
pub type MapGroup = Group<MapDefinition>;

/// 目录中可重复打开的地图，浏览目录时只读取名称。
#[derive(Clone, Copy)]
pub struct MapDefinition {
    /// 地图树中的名称，同名地图可位于不同分组。
    pub name: &'static str,
    /// 每次打开时创建一份独立的场景。
    pub scene: fn() -> Box<dyn Scene>,
}

impl From<MapDefinition> for GroupEntry<MapDefinition> {
    fn from(map: MapDefinition) -> Self {
        Self::Item(map)
    }
}
