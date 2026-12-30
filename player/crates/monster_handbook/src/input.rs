use bevy::prelude::*;
use player_keyboard::{HandleInput, KeyChange};
use player_lifecycle::Screen;

/// 注册当前功能的按键处理。
pub fn install_input(app: &mut App) {
    app.add_systems(
        HandleInput,
        handle.run_if(|key: Res<KeyChange>| {
            matches!(key.screen, Screen::MonsterHandbook(_)) && key.pressed
        }),
    );
}

fn handle(key: Res<KeyChange>, handbook: crate::Handbook, mut screen: ResMut<Screen>) {
    let Some(action) = key.menu() else {
        return;
    };
    if let Screen::MonsterHandbook(index) = key.screen {
        screen.set_if_neq(handbook.navigate(index, action));
    }
}
