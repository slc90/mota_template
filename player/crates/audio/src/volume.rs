use bevy::{audio::Volume, prelude::*};
use player_config::PlayerConfig;

/// 与 AudioPlayer 一起放在播放实体上，决定使用哪一项音量。
#[derive(Component, Reflect)]
#[reflect(Component)]
#[require(PlaybackSettings)]
pub enum AudioChannel {
    /// 背景音乐。
    Music,
    /// 操作和事件音效。
    Sound,
}

/// 在 Bevy 开始播放前设置音量，并同步正在播放的声音。
pub struct VolumePlugin;

impl Plugin for VolumePlugin {
    fn build(&self, app: &mut App) {
        // Bevy 在变换传播之后创建 AudioSink。
        app.register_type::<AudioChannel>()
            .register_type::<PlaybackSettings>()
            .add_systems(PostUpdate, apply_volume.before(TransformSystems::Propagate));
    }
}

fn apply_volume(
    config: Res<PlayerConfig>,
    mut players: Query<(
        Ref<AudioChannel>,
        &mut PlaybackSettings,
        Option<&mut AudioSink>,
    )>,
) {
    for (channel, mut settings, sink) in &mut players {
        if !config.is_changed() && !channel.is_changed() && !settings.is_added() {
            continue;
        }
        let percent = match *channel {
            AudioChannel::Music => config.music_volume,
            AudioChannel::Sound => config.sound_volume,
        };
        let volume = Volume::Linear(f32::from(percent) / 100.);
        settings.volume = volume;
        if let Some(mut sink) = sink {
            sink.set_volume(volume);
        }
    }
}
