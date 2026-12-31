use bevy::prelude::*;
use bevy_remote::{BrpError, BrpResult, error_codes::INVALID_PARAMS};
use mota_game_world::Recording;
use player_lifecycle::Screen;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::path::{Path, PathBuf};

#[derive(Deserialize, JsonSchema)]
#[serde(tag = "action", rename_all = "snake_case", deny_unknown_fields)]
pub(super) enum Request {
    Start,
    Status,
    Save { name: String },
    Cancel,
}

#[derive(Serialize, JsonSchema)]
pub(super) struct Status {
    recording: bool,
    steps: usize,
    path: Option<PathBuf>,
}

pub(super) fn recording(In(params): In<Option<Value>>, world: &mut World) -> BrpResult {
    let request = serde_json::from_value(params.unwrap_or_default()).map_err(|error| BrpError {
        code: INVALID_PARAMS,
        message: error.to_string(),
        data: None,
    })?;
    execute(request, world).map_err(|error| BrpError::internal(error.to_string()))
}

fn execute(request: Request, world: &mut World) -> Result<Value> {
    let count = |world: &World| {
        world
            .get_resource::<Recording>()
            .map_or(0, Recording::steps)
    };
    let mut path = None;
    let mut steps = count(world);
    let screen = *world.resource::<Screen>();
    if (matches!(request, Request::Start) && screen != Screen::Playing)
        || (matches!(request, Request::Save { .. })
            && !matches!(screen, Screen::Playing | Screen::GameOver))
    {
        return Err("请在游玩画面开始或保存录像".into());
    }
    match request {
        Request::Start => Recording::start(world)?,
        Request::Status => {}
        Request::Cancel => {
            world.remove_resource::<Recording>();
            steps = 0;
        }
        Request::Save { name } => {
            let base = name.strip_suffix(".mrep").unwrap_or(&name);
            if Path::new(base).file_name() != Some(base.as_ref()) || base.contains(':') {
                return Err("请只提供录像名称，不含目录".into());
            }
            let file = std::env::current_exe()?
                .with_file_name("replays")
                .join(format!("{base}.mrep"));
            Recording::save(world, &file)?;
            path = Some(file);
        }
    }
    Ok(serde_json::to_value(Status {
        recording: world.contains_resource::<Recording>(),
        steps,
        path,
    })?)
}
