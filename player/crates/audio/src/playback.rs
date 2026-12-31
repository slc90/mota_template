use crate::{AudioChannel, volume::apply_volume};
use bevy::audio::AddAudioSource;
use bevy::prelude::*;
use mota_audio::{AudioClip, MusicStream};
use mota_game_audio::{BackgroundMusic, PlaySound, Track};
use std::collections::HashMap;

/// 在有音频输出的 Player 中播放音乐、音效和语音，并同步本机音量。
pub struct PlaybackPlugin;

/// 在此集合之前发起语音请求，让新实体在首帧就使用设定音量。
#[derive(SystemSet, Clone, Debug, Hash, PartialEq, Eq)]
pub struct PrepareAudio;

impl Plugin for PlaybackPlugin {
    fn build(&self, app: &mut App) {
        // Bevy 在变换传播之后创建 AudioSink，先让新实体取得当前音量。
        app.add_audio_source::<MusicStream>()
            .register_type::<AudioChannel>()
            .register_type::<PlaybackSettings>()
            .init_resource::<Effects>()
            .add_systems(Startup, preload)
            .add_observer(play_sound)
            .add_observer(voice)
            .add_systems(
                PostUpdate,
                (sync_music, apply_volume)
                    .chain()
                    .in_set(PrepareAudio)
                    .before(TransformSystems::Propagate),
            )
            .add_systems(Last, discard_unplayed);
    }
}

// 常用短音效在启动时准备，可并发播放。语音仅由播放实体持有。
#[derive(Resource, Default)]
struct Effects(HashMap<&'static str, Handle<AudioSource>>);

fn preload(mut assets: ResMut<Assets<AudioSource>>, mut effects: ResMut<Effects>) {
    for sound in mota_sounds::PRELOADED {
        if let Some(source) = load(sound.audio, &mut assets) {
            effects.0.insert(sound.audio.path, source);
        }
    }
}

fn load(audio: AudioClip, assets: &mut Assets<AudioSource>) -> Option<Handle<AudioSource>> {
    match audio.load(assets) {
        Ok(source) => Some(source),
        Err(error) => {
            tracing::warn!(asset_id = audio.path, %error, "无法加载音频");
            None
        }
    }
}

#[derive(Component)]
struct PlayingMusic(Track);

fn sync_music(
    music: Option<Res<BackgroundMusic>>,
    current: Option<Single<(Entity, &PlayingMusic)>>,
    mut assets: ResMut<Assets<MusicStream>>,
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
        commands.spawn((
            Name::new(info.path),
            PlayingMusic(track),
            AudioChannel::Music,
            AudioPlayer(assets.add(MusicStream::Background(info))),
            PlaybackSettings::DESPAWN,
        ));
    }
}

// 每个事件创建独立的播放实体。回放跳步可能在同一帧执行整段路线。
fn play_sound(
    request: On<PlaySound>,
    stage: Res<mota_cutscene::Stage>,
    screen: Res<player_lifecycle::Screen>,
    effects: Res<Effects>,
    mut assets: ResMut<Assets<AudioSource>>,
    mut commands: Commands,
) {
    if *screen == player_lifecycle::Screen::Replay || stage.skipping {
        return;
    }
    let audio = request.0.audio;
    if let Some(source) = effects
        .0
        .get(audio.path)
        .cloned()
        .or_else(|| load(audio, &mut assets))
    {
        commands.spawn((
            Name::new(audio.path),
            AudioChannel::Sound,
            AudioPlayer::new(source),
            PlaybackSettings::DESPAWN,
        ));
    }
}

// 音源与播放实体同时创建。无输出设备时 Bevy 不会产生播放通道。
fn discard_unplayed(
    pending: Query<(Entity, &Name), (Added<AudioChannel>, Without<AudioSink>)>,
    mut commands: Commands,
) {
    for (entity, path) in &pending {
        tracing::warn!(asset_id = path.as_str(), "音频输出不可用，跳过播放");
        commands.entity(entity).despawn();
    }
}

/// 从头播放指定台词，传入空值时停止当前语音。
#[derive(Event)]
pub struct VoicePlayback(pub Option<mota_voices::Voice>);

/// 播完即移除的语音实体，自动阅读据此推进。
#[derive(Component)]
pub struct PlayingVoice;

fn voice(
    request: On<VoicePlayback>,
    mut last: Local<Option<Entity>>,
    mut assets: ResMut<Assets<AudioSource>>,
    mut commands: Commands,
) {
    if let Some(entity) = last.take() {
        commands.entity(entity).try_despawn();
    }
    if let Some(clip) = request.0 {
        let audio = clip.clip().audio;
        if let Some(source) = load(audio, &mut assets) {
            *last = Some(
                commands
                    .spawn((
                        Name::new(audio.path),
                        PlayingVoice,
                        AudioChannel::Voice,
                        AudioPlayer::new(source),
                        PlaybackSettings::DESPAWN,
                    ))
                    .id(),
            );
        }
    }
}
