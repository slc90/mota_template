use bevy::prelude::*;
use bevy_remote::{BrpError, BrpResult};
use player_audio::AudioChannel;
use schemars::JsonSchema;
use serde::Serialize;
use serde_json::Value;

/// 每次读取实际的播放通道，便于区分选曲和音频输出。
#[derive(Serialize, JsonSchema)]
pub(super) struct Playing {
    entity: u64,
    channel: &'static str,
    path: String,
    seconds: f32,
    volume: f32,
}

pub(super) fn playing(
    _: In<Option<Value>>,
    players: Query<(Entity, &AudioChannel, &Name, &AudioSink)>,
) -> BrpResult {
    let active: Vec<_> = players
        .iter()
        .map(|(entity, channel, name, sink)| Playing {
            entity: entity.to_bits(),
            channel: match channel {
                AudioChannel::Music => "music",
                AudioChannel::Sound => "sound",
                AudioChannel::Voice => "voice",
            },
            path: name.to_string(),
            seconds: sink.position().as_secs_f32(),
            volume: sink.volume().to_linear(),
        })
        .collect();
    serde_json::to_value(active).map_err(|err| BrpError::internal(err.to_string()))
}
