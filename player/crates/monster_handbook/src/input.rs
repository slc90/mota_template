use bevy::prelude::*;
use player_keyboard::{HandleInput, KeyChange, MenuAction};
use player_lifecycle::Screen;

/// 注册当前功能的按键处理。
pub fn install_input(app: &mut App) {
    app.add_systems(
        HandleInput,
        handle.run_if(|key: Res<KeyChange>| {
            matches!(
                key.screen,
                Screen::MonsterHandbook(_) | Screen::MonsterDetail(_)
            ) && key.pressed
        }),
    );
}

fn handle(key: Res<KeyChange>, handbook: crate::Handbook, mut screen: ResMut<Screen>) {
    let Some(action) = key.menu() else {
        return;
    };
    let next = match key.screen {
        Screen::MonsterHandbook(index) => handbook.navigate(index, action),
        Screen::MonsterDetail(index) if matches!(action, MenuAction::ToggleMenu) => {
            Screen::MonsterHandbook(index)
        }
        _ => return,
    };
    screen.set_if_neq(next);
}
