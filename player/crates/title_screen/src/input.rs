use bevy::prelude::*;
use player_keyboard::{HandleInput, KeyChange};
use player_lifecycle::Screen;

/// 注册当前功能的按键处理。
pub fn install_input(app: &mut App) {
    app.add_systems(
        HandleInput,
        handle.run_if(|key: Res<KeyChange>| matches!(key.screen, Screen::Title(_)) && key.pressed),
    );
}

fn handle(key: Res<KeyChange>, mut screen: ResMut<Screen>, mut commands: Commands) {
    if let Screen::Title(choice) = key.screen
        && let Some(action) = key.menu()
    {
        screen.set_if_neq(crate::navigate(choice, action, &mut commands));
    }
}
