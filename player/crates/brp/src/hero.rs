use bevy::prelude::*;
use bevy_remote::{BrpError, BrpResult};
use mota_attributes::Health;
use mota_characters::{CharacterDefinition, Facing, Hero};
use mota_control::HeroControl;
use mota_game_world::UndoHistory;
use mota_grid::GridPosition;
use mota_map_index::{MapId, MapIndex};
use schemars::JsonSchema;
use serde::Serialize;
use serde_json::Value;

/// 只读取运行中的角色与归属楼层，预览地图和过场镜头不会改变结果。
#[derive(Serialize, JsonSchema)]
pub(super) struct HeroState {
    entity: u64,
    name: &'static str,
    map_id: usize,
    path: String,
    x: u32,
    y: u32,
    facing: String,
    control: String,
    health: u32,
    can_undo: bool,
}

pub(super) fn hero(
    _: In<Option<Value>>,
    heroes: Query<
        (
            Entity,
            &CharacterDefinition,
            &ChildOf,
            &GridPosition,
            &Facing,
            &HeroControl,
            &Health,
        ),
        With<Hero>,
    >,
    floors: Query<&MapId>,
    index: Option<Res<MapIndex>>,
    history: Option<Res<UndoHistory>>,
) -> BrpResult {
    let Some(index) = index else {
        return Ok(Value::Null);
    };
    let (entity, character, parent, pos, facing, control, hp) = heroes
        .single()
        .map_err(|e| BrpError::internal(e.to_string()))?;
    let &map = floors
        .get(parent.parent())
        .map_err(|e| BrpError::internal(e.to_string()))?;
    let path = index
        .path(map)
        .ok_or_else(|| BrpError::internal("当前地图不在工程目录中".to_owned()))?;
    serde_json::to_value(HeroState {
        entity: entity.to_bits(),
        name: character.name,
        map_id: map.0,
        path: path.to_owned(),
        x: pos.x,
        y: pos.y,
        facing: format!("{facing:?}"),
        control: format!("{control:?}"),
        health: hp.0,
        can_undo: history.is_some_and(|history| history.can_undo()),
    })
    .map_err(|e| BrpError::internal(e.to_string()))
}
