use crate::music::{self, Page, Track};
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
use mota_audio::{AudioOutput, Playback};
use std::time::Duration;
use viewer_widgets as ui;

const VOLUME: f32 = 0.7;

#[derive(Resource)]
pub(super) struct Player {
    selected: Option<(Entity, Track)>,
    playback: Option<Playback>,
    start: Duration,
    volume: f32,
    dragging: bool,
    failed: bool,
}

impl Player {
    pub fn selected(&self) -> Option<Entity> {
        self.selected.map(|(id, _)| id)
    }
    pub fn select(&mut self, id: Entity, track: Track) {
        if self.selected() != Some(id) {
            self.selected = Some((id, track));
            self.playback = None;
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
    app.add_plugins(WidgetrySliderPlugin)
        .insert_resource(Player {
            selected: None,
            playback: None,
            start: Duration::ZERO,
            volume: VOLUME,
            dragging: false,
            failed: false,
        })
        .add_systems(
            Update,
            (music::highlight.run_if(resource_changed::<Player>), update),
        );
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

fn toggle(event: On<PointerClick>, mut output: ResMut<AudioOutput>, mut state: ResMut<Player>) {
    if event.button != PointerButton::Primary {
        return;
    }
    let Some((_, track)) = state.selected else {
        return;
    };
    if let Some(playback) = &state.playback {
        if playback.paused() {
            playback.resume()
        } else {
            playback.pause()
        }
        return;
    }
    match output.music(track.info, state.start, state.volume) {
        Ok(playback) => {
            state.playback = Some(playback);
            state.failed = false;
        }
        Err(error) => {
            tracing::warn!(category = "music", asset_id = track.info.audio.path, %error,"无法播放音乐");
            state.failed = true;
        }
    }
}

fn volume(event: On<ValueChange<f32>>, mut state: ResMut<Player>) {
    state.volume = event.value;
    if let Some(playback) = &state.playback {
        playback.set_volume(event.value);
    }
}

fn begin_seek(_: On<SliderDragStarted>, mut state: ResMut<Player>) {
    state.dragging = true;
}

// 只有用户结束拖动时才定位，回写播放进度不会触发定位。
fn end_seek(event: On<SliderDragEnded>, mut state: ResMut<Player>) {
    if !state.dragging {
        return;
    }
    state.dragging = false;
    if event.outcome != SliderDragOutcome::Completed {
        return;
    }
    let Some((_, track)) = state.selected else {
        return;
    };
    let Some(duration) = track.duration else {
        return;
    };
    let target = duration.mul_f32(event.value);
    if let Some(playback) = &mut state.playback {
        if let Err(error) = playback.seek(target) {
            tracing::warn!(category = "music", asset_id = track.info.audio.path, %error,"无法定位音乐");
        }
    } else {
        state.start = target;
    }
}

fn update(
    mut commands: Commands,
    mut state: ResMut<Player>,
    page: Single<&ComputedNode, With<Page>>,
    progress: Single<(Entity, &WidgetrySliderState), With<Progress>>,
    mut labels: Query<(&Label, &mut Text)>,
    mut last: Local<Option<(u64, &'static str)>>,
) {
    let hidden = page.size().min_element() <= 0.;
    if let Some(playback) = &state.playback {
        if playback.finished() {
            state.playback = None;
            state.start = Duration::ZERO;
        } else if hidden && !playback.paused() {
            playback.pause();
        }
    }
    if hidden {
        *last = None;
        return;
    }
    let track = state.selected.map(|(_, track)| track);
    let total = track.and_then(|t| t.duration);
    let (id, slider) = *progress;
    let playback = state.playback.as_ref();
    let mut position = playback.map_or(state.start, Playback::position);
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
        if p.paused() { "继续" } else { "暂停" }
    } else {
        "播放"
    };
    let display = (position.as_secs(), action);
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
