use crate::music::{self, Page, Track};
use bevy::audio::AddAudioSource;
use bevy::audio::Volume;
use bevy::{
    picking::cursor::EntityCursor, prelude::*, text::FontSize, ui_widgets::ValueChange,
    window::SystemCursorIcon,
};
use bevy_widgetry::{
    slider::{
        SliderDragEnded, SliderDragOutcome, SliderDragStarted, WidgetrySlider,
        WidgetrySliderHeadless, WidgetrySliderPlugin, WidgetrySliderState,
    },
    text::WidgetryText,
};
use mota_audio::MusicStream;
use std::time::Duration;
use viewer_widgets as ui;

const VOLUME: f32 = 0.7;

#[derive(Resource)]
pub(super) struct Player {
    pub(super) selected: Option<Entity>,
    playback: Option<Entity>,
    start: Duration,
    volume: f32,
    dragging: bool,
    failed: bool,
}

impl Player {
    pub fn select(&mut self, commands: &mut Commands, id: Entity) {
        if self.selected != Some(id) {
            if let Some(entity) = self.playback.take() {
                commands.entity(entity).try_despawn();
            }
            self.selected = Some(id);
            self.start = Duration::ZERO;
            self.dragging = false;
            self.failed = false;
        }
    }
}

#[derive(Component)]
struct Progress;

#[derive(Component)]
enum Label {
    Title,
    Toggle,
    Time,
    Volume,
}

pub(super) fn install(app: &mut App) {
    app.add_audio_source::<MusicStream>()
        .add_plugins(WidgetrySliderPlugin)
        .add_systems(Last, crate::audio_list::metadata.before(update))
        .insert_resource(Player {
            selected: None,
            playback: None,
            start: Duration::ZERO,
            volume: VOLUME,
            dragging: false,
            failed: false,
        })
        .add_systems(Update, music::highlight.run_if(resource_changed::<Player>))
        .add_systems(Last, update);
}

pub(super) fn bar() -> impl Scene {
    bsn! {
        Name("MusicPlayer")
        Node{align_items:AlignItems::Center,column_gap:px(16),flex_shrink:0.,padding:UiRect::all(px(16))}
        BackgroundColor(ui::PANEL)
        Children[
            Text("暂无音乐") WidgetryText TextFont{font_size:FontSize::Px(17.)} template(|_|Ok(Label::Title)) Node{width:px(210),min_width:px(0)}
            --
            Name("TogglePlayback") Node{width:px(90),height:px(38),justify_content:JustifyContent::Center,align_items:AlignItems::Center,border_radius:BorderRadius::all(px(6)),flex_shrink:0.}
            BackgroundColor(ui::SELECTED) template(|_|Ok(EntityCursor::System(SystemCursorIcon::Pointer))) on(toggle)
            Children[Text("播放") WidgetryText TextFont{font_size:FontSize::Px(16.)} template(|_|Ok(Label::Toggle)) Pickable::IGNORE]
            --
            Name("Progress") @WidgetrySlider { @max:1. }
            Node{flex_grow:1.,flex_basis:px(0),min_width:px(60)}
            template(|_|Ok(Progress)) on(begin_seek) on(end_seek)
            --
            Text("00:00 / --:--") WidgetryText TextFont{font_size:FontSize::Px(16.)} template(|_|Ok(Label::Time)) Node{width:px(123),flex_shrink:0.}
            --
            Text("音量") WidgetryText TextFont{font_size:FontSize::Px(16.)}
            --
            Name("Volume") @WidgetrySlider { @max:1.,@value:{Some(VOLUME)} } Node{width:px(128)} on(volume)
            --
            Text("") WidgetryText TextFont{font_size:FontSize::Px(16.)} template(|_|Ok(Label::Volume)) Node{width:px(45),flex_shrink:0.}
        ]
    }
}

fn toggle(
    event: On<PointerClick>,
    mut commands: Commands,
    mut state: ResMut<Player>,
    tracks: Query<&Track>,
    sinks: Query<&AudioSink>,
    mut streams: ResMut<Assets<MusicStream>>,
) {
    if event.button != PointerButton::Primary {
        return;
    }
    if let Some(id) = state.playback {
        if let Ok(sink) = sinks.get(id) {
            sink.toggle_playback();
        }
        return;
    }
    let Some(track) = state.selected.and_then(|id| tracks.get(id).ok()) else {
        return;
    };
    if let Err(error) = track.info.metadata() {
        tracing::warn!(asset_id = track.info.path, %error, "无法试听音乐");
        state.failed = true;
        return;
    };
    // 使用整首曲目的时间轴。等 AudioSink 就绪后再定位，保留向起播点之前回拖的能力。
    let settings = PlaybackSettings::DESPAWN
        .with_volume(Volume::Linear(state.volume))
        .paused();
    state.playback = Some(
        commands
            .spawn((
                AudioPlayer(streams.add(MusicStream::Preview(track.info))),
                settings,
            ))
            .id(),
    );
    state.failed = false;
}

fn volume(
    event: On<ValueChange<f32>>,
    mut state: ResMut<Player>,
    mut sinks: Query<&mut AudioSink>,
) {
    state.volume = event.value;
    if let Some(id) = state.playback
        && let Ok(mut sink) = sinks.get_mut(id)
    {
        sink.set_volume(Volume::Linear(event.value));
    }
}

fn begin_seek(_: On<SliderDragStarted>, mut state: ResMut<Player>) {
    state.dragging = true;
}

// 只有用户结束拖动时才定位，回写播放进度不会触发定位。
fn end_seek(
    event: On<SliderDragEnded>,
    mut state: ResMut<Player>,
    tracks: Query<&Track>,
    sinks: Query<&AudioSink>,
) {
    if !state.dragging {
        return;
    }
    state.dragging = false;
    if event.outcome != SliderDragOutcome::Completed {
        return;
    }
    let Some(track) = state.selected.and_then(|id| tracks.get(id).ok()) else {
        return;
    };
    let Some(duration) = track.duration else {
        return;
    };
    let target = duration.mul_f32(event.value).min(duration);
    if let Some(id) = state.playback
        && let Ok(sink) = sinks.get(id)
    {
        seek(sink, track, target);
    } else {
        state.start = target;
    }
}

fn seek(sink: &AudioSink, track: &Track, target: Duration) {
    if let Err(error) = sink.try_seek(target) {
        tracing::warn!(
            category = "music",
            asset_id = track.info.path,
            %error,
            "无法定位音乐"
        );
    }
}

fn update(
    mut commands: Commands,
    mut state: ResMut<Player>,
    page: Single<&ComputedNode, With<Page>>,
    tracks: Query<&Track>,
    players: Query<Option<Ref<AudioSink>>, With<AudioPlayer<MusicStream>>>,
    progress: Single<(Entity, &WidgetrySliderState), With<Progress>>,
    mut labels: Query<(&Label, &mut Text)>,
    mut last: Local<Option<(u64, &'static str, Option<Duration>)>>,
) {
    let hidden = page.size().min_element() <= 0.;
    let track = state.selected.and_then(|id| tracks.get(id).ok());
    // Bevy 在 PostUpdate 创建 AudioSink，或在播完后移除实体。
    let playback = state.playback.and_then(|id| match players.get(id) {
        Ok(Some(sink)) => {
            if sink.is_added() {
                if !state.start.is_zero()
                    && let Some(track) = track
                {
                    seek(&sink, track, state.start);
                }
                if !hidden {
                    sink.play();
                }
            } else if hidden && !sink.is_paused() {
                sink.pause();
            }
            Some(sink)
        }
        Ok(None) => {
            commands.entity(id).despawn();
            state.playback = None;
            state.failed = true;
            if let Some(track) = track {
                tracing::warn!(
                    category = "music",
                    asset_id = track.info.path,
                    "未能创建音乐播放通道"
                );
            }
            None
        }
        Err(_) => {
            state.playback = None;
            state.start = Duration::ZERO;
            None
        }
    });
    if hidden {
        *last = None;
        return;
    }
    let total = track.and_then(|t| t.duration);
    let (id, slider) = *progress;
    let mut position = playback
        .as_ref()
        .map_or(state.start, |sink| sink.position())
        .min(total.unwrap_or(Duration::MAX));
    if state.dragging {
        position = total.unwrap_or_default().mul_f32(slider.value());
    } else {
        let ratio = total
            .filter(|d| !d.is_zero())
            .map_or(0., |d| position.as_secs_f32() / d.as_secs_f32());
        if slider.value() != ratio {
            WidgetrySliderHeadless::set_value(&mut commands, id, ratio);
        }
    }
    let action = if state.failed {
        "重试"
    } else if let Some(p) = playback {
        if p.is_paused() { "继续" } else { "暂停" }
    } else {
        "播放"
    };
    let display = (position.as_secs(), action, total);
    if !state.is_changed() && *last == Some(display) {
        return;
    }
    *last = Some(display);
    for (label, mut text) in &mut labels {
        let value = match label {
            Label::Title => track.map_or("暂无音乐", |t| t.info.name).to_owned(),
            Label::Toggle => action.to_owned(),
            Label::Time => format!(
                "{} / {}",
                music::time(position),
                total.map(music::time).as_deref().unwrap_or("--:--")
            ),
            Label::Volume => format!("{:.0}%", state.volume * 100.),
        };
        if text.0 != value {
            text.0 = value;
        }
    }
}
