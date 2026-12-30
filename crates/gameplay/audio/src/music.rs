use bevy::prelude::*;
use mota_event::{Action, Describe, GameEvent};
use mota_music::Track;
use serde::{Deserialize, Serialize};

/// 本局当前的背景音乐。音量由玩家的本机设置决定。
#[derive(Resource, Default, Clone, Copy, PartialEq, Eq, Reflect, Serialize, Deserialize)]
#[reflect(Resource)]
pub enum BackgroundMusic {
    /// 没有背景音乐。
    #[default]
    Stopped,
    /// 循环播放指定曲目。
    Playing(Track),
}

impl Describe for BackgroundMusic {
    fn describe(&self) -> String {
        match self {
            Self::Stopped => "停止背景音乐".to_owned(),
            Self::Playing(track) => format!("播放背景音乐「{}」", track.info().name),
        }
    }
}

impl<M: GameEvent> Action<M> for BackgroundMusic {
    type Params = Option<ResMut<'static, Self>>;

    fn execute(&self, _: &M, music: Option<ResMut<Self>>) -> Result {
        // 录像回放只重建游玩路线，没有本局音乐。
        if let Some(mut music) = music {
            music.set_if_neq(*self);
        }
        Ok(())
    }
}
