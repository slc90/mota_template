use bevy::prelude::*;
use player_keyboard::{HandleInput, KeyChange};
use player_lifecycle::Screen;

/// 注册当前功能的按键处理。
pub fn install_input(app: &mut App) {
    app.add_systems(
        HandleInput,
        handle.run_if(|key: Res<KeyChange>| {
            key.pressed
                && (matches!(key.screen, Screen::FloorSelect(_))
                    || (key.screen == Screen::Playing
                        && !matches!(key.control, Some(mota_control::HeroControl::Shopping))
                        && key.key == KeyCode::KeyG))
        }),
    );
}

fn handle(
    key: Res<KeyChange>,
    mut screen: ResMut<Screen>,
    mut floors: crate::FloorTravel,
    mut control: Single<&mut mota_control::HeroControl, With<mota_characters::Hero>>,
    dialogue: Res<mota_dialogue::DialogueQueue>,
    travel: Res<mota_travel::PendingTravel>,
) {
    if let Screen::FloorSelect(selected) = key.screen {
        screen.set_if_neq(floors.navigate(selected, key.key, &mut control));
    } else if mota_movement::can_act(**control, &dialogue, &travel)
        && let Some(next) = floors.open()
    {
        *screen = next;
    }
}
