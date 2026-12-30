use bevy::prelude::*;
use mota_audio::SoundInfo;
use mota_event::{Action, Describe, GameEvent};

/// 每次执行都从头播放一次指定音效，不等待其他声音结束。
#[derive(Event, Clone, Copy)]
pub struct PlaySound(pub SoundInfo);

impl Describe for PlaySound {
    fn describe(&self) -> String {
        format!("播放音效「{}」", self.0.name)
    }
}

impl<M: GameEvent> Action<M> for PlaySound {
    type Params = Commands<'static, 'static>;

    fn execute(&self, _: &M, mut commands: Commands) -> Result {
        commands.trigger(*self);
        Ok(())
    }
}
