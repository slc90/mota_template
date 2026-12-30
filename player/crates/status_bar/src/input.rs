use bevy::prelude::*;
use mota_battle::BattleSkills;
use mota_characters::Hero;
use mota_dialogue::DialogueQueue;
use mota_game_world::Recording;
use mota_travel::PendingTravel;
use player_keyboard::{HandleInput, KeyChange};
use player_lifecycle::Screen;

pub(super) const SHORTCUTS: [(KeyCode, KeyCode, &str); 10] = [
    (KeyCode::Digit1, KeyCode::Numpad1, "1"),
    (KeyCode::Digit2, KeyCode::Numpad2, "2"),
    (KeyCode::Digit3, KeyCode::Numpad3, "3"),
    (KeyCode::Digit4, KeyCode::Numpad4, "4"),
    (KeyCode::Digit5, KeyCode::Numpad5, "5"),
    (KeyCode::Digit6, KeyCode::Numpad6, "6"),
    (KeyCode::Digit7, KeyCode::Numpad7, "7"),
    (KeyCode::Digit8, KeyCode::Numpad8, "8"),
    (KeyCode::Digit9, KeyCode::Numpad9, "9"),
    (KeyCode::Digit0, KeyCode::Numpad0, "0"),
];

/// 为地图技能栏绑定主键盘和小键盘的数字键。
pub fn install_input(app: &mut App) {
    app.add_systems(HandleInput, crate::characters::input);
    app.add_systems(
        HandleInput,
        toggle.run_if(|key: Res<KeyChange>| key.screen == Screen::Playing && key.pressed),
    );
}

fn toggle(
    key: Res<KeyChange>,
    mut skills: Single<&mut BattleSkills, With<Hero>>,
    dialogue: Res<DialogueQueue>,
    travel: Res<PendingTravel>,
    recording: Option<ResMut<Recording>>,
) {
    let Some(index) = SHORTCUTS
        .iter()
        .position(|&(main, pad, _)| key.key == main || key.key == pad)
    else {
        return;
    };
    let Some(&(skill, _)) = skills.active().get(index) else {
        return;
    };
    if !key
        .control
        .is_some_and(|control| mota_movement::can_act(control, &dialogue, &travel))
    {
        return;
    }
    if skills.toggle(skill)
        && let Some(mut recording) = recording
    {
        recording.skill_changed(skill);
    }
}
