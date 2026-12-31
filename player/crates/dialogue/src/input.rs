use bevy::prelude::*;
use mota_dialogue::{DialogueQueue, Journal};
use player_audio::{PlayingVoice, VoicePlayback};
use player_keyboard::{HandleInput, KeyChange};
use player_lifecycle::Screen;
use std::time::Duration;

/// 阅读方式和当前发言的计时。选项光标的改变不会重新播放台词。
#[derive(Resource, Default, Reflect)]
#[reflect(Resource)]
pub(super) struct Reading {
    pub automatic: bool,
    position: Option<(usize, usize)>,
    elapsed: Duration,
}

/// 注册正常游玩和无窗口模式共用的对话操作。
pub fn install_input(app: &mut App) {
    app.init_resource::<Reading>()
        .register_type::<Reading>()
        .add_systems(
            HandleInput,
            handle.run_if(|key: Res<KeyChange>| key.screen == Screen::Playing && key.pressed),
        )
        .add_systems(
            Update,
            auto.after(player_keyboard::ReadKeyboard)
                .before(player_lifecycle::MapActivity)
                .run_if(resource_equals(Screen::Playing)),
        )
        .add_systems(PostUpdate, read.before(player_audio::PrepareAudio));
}

fn handle(
    key: Res<KeyChange>,
    mut queue: ResMut<DialogueQueue>,
    mut book: ResMut<Journal>,
    mut reading: ResMut<Reading>,
    mut commands: Commands,
) {
    let Some(prompt) = queue.pending.front() else {
        return;
    };
    let count = prompt.answers.len();
    match key.key {
        KeyCode::Enter => {
            if let Some(answer) = queue.advance(&mut book) {
                commands.trigger(answer);
            }
        }
        KeyCode::ArrowUp | KeyCode::ArrowDown if count > 0 => {
            let delta = if key.key == KeyCode::ArrowUp {
                count - 1
            } else {
                1
            };
            let next = (prompt.selected + delta) % count;
            queue.pending[0].selected = next;
        }
        KeyCode::ControlLeft | KeyCode::ControlRight if count == 0 => queue.skip(),
        KeyCode::KeyA => {
            reading.automatic = !reading.automatic;
            reading.elapsed = Duration::ZERO;
        }
        _ => {}
    }
}

fn read(
    queue: Option<Res<DialogueQueue>>,
    book: Option<Res<Journal>>,
    screen: Res<Screen>,
    mut reading: ResMut<Reading>,
    mut commands: Commands,
) {
    let prompt = queue
        .as_ref()
        .and_then(|q| q.pending.front())
        .filter(|_| *screen == Screen::Playing);
    let next = prompt.map(|p| p.position());
    if next == reading.position {
        return;
    }
    reading.position = next;
    reading.elapsed = Duration::ZERO;
    if next.is_none() {
        reading.automatic = false;
    }
    let voice = prompt.zip(book).and_then(|(p, b)| p.line(&b).voice);
    commands.trigger(VoicePlayback(voice));
}

fn auto(
    time: Res<Time>,
    mut reading: ResMut<Reading>,
    mut queue: ResMut<DialogueQueue>,
    book: Res<Journal>,
    voices: Query<(), With<PlayingVoice>>,
) {
    if !reading.automatic {
        return;
    }
    let Some(p) = queue.pending.front() else {
        return;
    };
    if !p.answers.is_empty() || reading.position != Some(p.position()) {
        return;
    }
    let line = p.line(&book);
    reading.elapsed += time.delta();
    if line.voice.is_some() {
        if !voices.is_empty() {
            return;
        }
    } else if reading.elapsed.as_millis() < 900 + 90 * line.text.chars().count() as u128 {
        return;
    }
    queue.pending.pop_front();
}
