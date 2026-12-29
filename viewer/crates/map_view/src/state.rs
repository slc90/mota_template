use bevy::prelude::*;
use mota_grid::GridPosition;
use mota_map::MapDefinition;

#[derive(Component)]
pub(crate) struct MapNode(pub &'static MapDefinition);

// 目录选择可能因场景加载失败而与当前打开的地图不同。
#[derive(Resource, Default)]
pub(crate) struct SelectedMap(pub Option<Entity>);

#[derive(Resource)]
pub(crate) struct OpenMap {
    pub node: Entity,
    pub root: Entity,
    pub name: &'static str,
}

#[derive(Resource, Default)]
pub(crate) struct SelectedCell {
    pub position: Option<GridPosition>,
    pub focus: Option<mota_map_index::InstanceHandle>,
}
