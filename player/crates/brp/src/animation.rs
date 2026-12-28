use bevy::prelude::*;
use bevy_remote::{BrpError, BrpResult};
use mota_map_index::InstanceHandle;
use mota_map_render::MapAnimation;
use schemars::JsonSchema;
use serde::Serialize;
use serde_json::Value;

/// 直接从时间轴和精灵读取，区分动画序列位置和实际显示的图集帧。
#[derive(Serialize, JsonSchema)]
pub(super) struct Frame {
    map_id: usize,
    ordinal: usize,
    sequence_index: usize,
    atlas_index: Option<usize>,
}

pub(super) fn animations(
    _: In<Option<Value>>,
    objects: Query<&InstanceHandle>,
    animations: Query<(&ChildOf, &MapAnimation, &Sprite)>,
) -> BrpResult {
    let frames = animations
        .iter()
        .filter_map(|(owner, clip, sprite)| {
            let handle = objects.get(owner.parent()).ok()?;
            Some(Frame {
                map_id: handle.map.0,
                ordinal: handle.ordinal,
                sequence_index: clip.index(),
                atlas_index: sprite.texture_atlas.as_ref().map(|atlas| atlas.index),
            })
        })
        .collect::<Vec<_>>();
    serde_json::to_value(frames).map_err(|err| BrpError::internal(err.to_string()))
}
