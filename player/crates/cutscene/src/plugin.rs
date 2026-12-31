use bevy::prelude::*;
use mota_cutscene::{Clip, Stage, advance};
use mota_dialogue::DialogueQueue;
use mota_event::{AdvanceEvents, GameTick};
use player_keyboard::{HandleInput, KeyChange, ReadKeyboard};
use player_lifecycle::{Screen, StartGame};

/// 注册独立于图形的过场操作。未指定开场时直接开始新游戏。
pub fn install(app: &mut App, opening: Option<&'static Clip>) {
    app.init_resource::<Stage>()
        .register_type::<Stage>()
        .add_systems(HandleInput, skip)
        .add_systems(
            Update,
            (
                move |mut stage: ResMut<Stage>| {
                    if stage.clip().is_none()
                        && let Some(clip) = opening
                    {
                        stage.play(clip)
                    }
                },
                advance,
                enter_map,
            )
                .chain()
                .after(ReadKeyboard)
                .run_if(resource_equals(Screen::Opening)),
        )
        .add_systems(
            GameTick,
            (mota_cutscene::direct, advance)
                .chain()
                .before(AdvanceEvents)
                .run_if(in_game)
                .run_if(|queue: Option<Res<DialogueQueue>>| {
                    queue
                        .as_deref()
                        .and_then(|q| q.pending.front())
                        .is_none_or(|p| p.answers.is_empty())
                }),
        )
        .add_systems(GameTick, skip_lines.after(AdvanceEvents).run_if(in_game));
}
fn in_game(screen: Res<Screen>) -> bool {
    matches!(*screen, Screen::Playing | Screen::Replay)
}

fn enter_map(mut stage: ResMut<Stage>, mut commands: Commands) {
    if stage.done() {
        *stage = Stage::default();
        commands.run_schedule(StartGame);
    }
}
fn skip(key: Res<KeyChange>, mut stage: ResMut<Stage>, queue: Option<ResMut<DialogueQueue>>) {
    if key.pressed
        && key.key == KeyCode::Escape
        && matches!(key.screen, Screen::Opening | Screen::Playing)
    {
        stage.skip(queue.map(ResMut::into_inner));
    }
}
fn skip_lines(mut stage: ResMut<Stage>, mut queue: ResMut<DialogueQueue>) {
    if stage.skipping && !queue.pending.is_empty() {
        stage.skip(Some(&mut queue))
    }
}

/// 装配过场画面。
pub struct CutscenePlugin;
impl Plugin for CutscenePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            PostUpdate,
            crate::view::display
                .after(player_map_scene::PositionCamera)
                .before(bevy::ui::UiSystems::Prepare),
        );
    }
}
