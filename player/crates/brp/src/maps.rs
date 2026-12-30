use bevy::prelude::*;
use bevy_remote::{BrpError, BrpResult, error_codes::INVALID_PARAMS};
use mota_grid::GridPosition;
use mota_map_index::{MapId, MapIndex};
use player_lifecycle::Screen;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Serialize, JsonSchema)]
pub(super) struct Floor {
    map_id: usize,
    path: String,
}

pub(super) fn maps(_: In<Option<Value>>, index: Option<Res<MapIndex>>) -> BrpResult {
    let Some(index) = index else {
        return Ok(Value::Array(vec![]));
    };
    let floors = index
        .paths()
        .map(|(id, path)| Floor {
            map_id: id.0,
            path: path.to_owned(),
        })
        .collect::<Vec<_>>();
    serde_json::to_value(floors).map_err(|err| BrpError::internal(err.to_string()))
}

#[derive(Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct Landing {
    map_id: usize,
    x: u32,
    y: u32,
}

fn invalid(message: impl ToString) -> BrpError {
    BrpError {
        code: INVALID_PARAMS,
        message: message.to_string(),
        data: None,
    }
}

pub(super) fn place_hero(In(params): In<Option<Value>>, world: &mut World) -> BrpResult {
    if *world.resource::<Screen>() != Screen::Playing {
        return Err(invalid("只能在游玩画面切换地图和落点"));
    }
    if world.contains_resource::<mota_game_world::Recording>() {
        return Err(invalid("请在开始录像前设置勇士落点"));
    }
    let landing: Landing = serde_json::from_value(params.unwrap_or_default()).map_err(invalid)?;
    let Landing { map_id, x, y } = landing;
    mota_travel::place_hero(world, MapId(map_id), GridPosition { x, y }).map_err(invalid)?;
    serde_json::to_value(landing).map_err(|err| BrpError::internal(err.to_string()))
}
