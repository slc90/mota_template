use crate::{AudioChannel, volume::apply_volume};
use bevy::prelude::*;
use mota_audio::EmbeddedAudio;
use mota_game_audio::{BackgroundMusic, PlaySound, Track};
use std::collections::HashMap;

/// 在有音频输出的 Player 中播放音乐和音效，并同步本机音量。
pub struct PlaybackPlugin;

impl Plugin for PlaybackPlugin {
    fn build(&self, app: &mut App) {
        // Bevy 在变换传播之后创建 AudioSink，先让新实体取得当前音量。
        app.register_type::<AudioChannel>()
            .register_type::<PlaybackSettings>()
            .add_observer(play_sound)
            .add_systems(
                PostUpdate,
                (sync_music, apply_volume)
                    .chain()
                    .before(TransformSystems::Propagate),
            )
            .add_systems(Last, discard_unplayed);
    }
}

// 按素材路径复用解码检查和音源句柄。每个播放系统有各自的缓存。
#[derive(Default)]
struct Sources(HashMap<&'static str, Option<Handle<AudioSource>>>);

impl Sources {
    fn load(
        &mut self,
        audio: EmbeddedAudio,
        assets: &mut Assets<AudioSource>,
    ) -> Option<AudioPlayer> {
        self.0
            .entry(audio.path)
            .or_insert_with(|| match audio.load(assets) {
                Ok(loaded) => Some(loaded.source),
                Err(error) => {
                    tracing::warn!(asset_id = audio.path, %error, "无法加载音频");
                    None
                }
            })
            .clone()
            .map(AudioPlayer::new)
    }
}

#[derive(Component)]
struct PlayingMusic(Track);

fn sync_music(
    music: Option<Res<BackgroundMusic>>,
    current: Option<Single<(Entity, &PlayingMusic)>>,
    mut sources: Local<Sources>,
    mut assets: ResMut<Assets<AudioSource>>,
    mut commands: Commands,
) {
    if music.as_ref().is_some_and(|m| !m.is_changed()) {
        return;
    }
    let desired = music.as_deref().copied().unwrap_or_default();
    if let Some(current) = current {
        let (entity, playing) = *current;
        if desired == BackgroundMusic::Playing(playing.0) {
            return;
        }
        commands.entity(entity).despawn();
    }
    if let BackgroundMusic::Playing(track) = desired {
        let info = track.info();
        if let Some(player) = sources.load(info.audio, &mut assets) {
            commands.spawn((
                Name::new(info.audio.path),
                PlayingMusic(track),
                AudioChannel::Music,
                player,
                PlaybackSettings::LOOP,
            ));
        }
    }
}

// 每个事件创建独立的播放实体。回放跳步可能在同一帧执行整段路线。
fn play_sound(
    request: On<PlaySound>,
    screen: Res<player_lifecycle::Screen>,
    mut sources: Local<Sources>,
    mut assets: ResMut<Assets<AudioSource>>,
    mut commands: Commands,
) {
    if *screen == player_lifecycle::Screen::Replay {
        return;
    }
    let audio = request.0.audio;
    if let Some(player) = sources.load(audio, &mut assets) {
        commands.spawn((
            Name::new(audio.path),
            AudioChannel::Sound,
            player,
            PlaybackSettings::DESPAWN,
        ));
    }
}

// 嵌入文件在创建播放实体前已经加载。无输出设备时 Bevy 不会产生播放通道。
fn discard_unplayed(
    pending: Query<(Entity, &Name), (Added<AudioChannel>, Without<AudioSink>)>,
    mut commands: Commands,
) {
    for (entity, path) in &pending {
        tracing::warn!(asset_id = path.as_str(), "音频输出不可用，跳过播放");
        commands.entity(entity).despawn();
    }
}
