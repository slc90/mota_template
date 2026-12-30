use bevy::prelude::*;
use player_keyboard::{HandleInput, KeyChange};
use player_lifecycle::{Headless, Screen, TitleChoice};

/// 注册当前功能的按键处理。
pub fn install_input(app: &mut App) {
    app.add_systems(
        HandleInput,
        handle.run_if(|key: Res<KeyChange>| matches!(key.screen, Screen::Title(_)) && key.pressed),
    );
}

fn handle(
    key: Res<KeyChange>,
    mut screen: ResMut<Screen>,
    headless: Option<Res<Headless>>,
    mut commands: Commands,
) {
    if let Screen::Title(choice) = key.screen
        && let Some(action) = key.menu()
    {
        let mut next = crate::navigate(choice, action, &mut commands);
        // 无窗口模式无法打开系统文件选择窗口。
        if headless.is_some() && next == Screen::Title(TitleChoice::Replay) {
            next = crate::navigate(TitleChoice::Replay, action, &mut commands);
        }
        screen.set_if_neq(next);
    }
}
