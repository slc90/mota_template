use bevy::prelude::*;
use player_keyboard::{HandleInput, KeyChange, MenuAction};
use player_lifecycle::Screen;

/// 注册当前功能的按键处理。
pub fn install_input(app: &mut App) {
    app.add_systems(
        HandleInput,
        handle.run_if(|key: Res<KeyChange>| {
            key.screen == Screen::GameOver && matches!(key.menu(), Some(MenuAction::Confirm))
        }),
    );
}

fn handle(mut screen: ResMut<Screen>) {
    *screen = Screen::Exiting;
}
