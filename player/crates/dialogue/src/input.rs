use bevy::prelude::*;
use player_keyboard::{HandleInput, KeyChange, MenuAction};
use player_lifecycle::Screen;

/// 注册当前功能的按键处理。
pub fn install_input(app: &mut App) {
    app.add_systems(
        HandleInput,
        handle.run_if(|key: Res<KeyChange>| {
            key.screen == Screen::Playing
                && !matches!(key.control, Some(mota_control::HeroControl::Shopping))
                && matches!(key.menu(), Some(MenuAction::Confirm))
        }),
    );
}

fn handle(
    mut queue: ResMut<mota_dialogue::DialogueQueue>,
    mut journal: ResMut<mota_dialogue::Journal>,
    mut commands: Commands,
) {
    if !queue.pending.is_empty()
        && let Some(answer) = queue.advance(&mut journal)
    {
        commands.trigger(answer);
    }
}
