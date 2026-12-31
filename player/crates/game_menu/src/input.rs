use bevy::prelude::*;
use mota_characters::Hero;
use player_keyboard::{HandleInput, KeyChange, MenuAction};
use player_lifecycle::{GameMenuChoice, ItemFocus, Screen};

/// 注册当前功能的按键处理。
pub fn install_input(app: &mut App) {
    app.add_systems(
        HandleInput,
        crate::book::input.run_if(|key: Res<KeyChange>| {
            key.pressed && matches!(key.screen, Screen::DialogueBook(_))
        }),
    );
    app.add_systems(player_keyboard::AfterInput, crate::items::preview);
    app.add_systems(
        HandleInput,
        handle.run_if(|key: Res<KeyChange>| {
            key.pressed
                && (matches!(
                    key.screen,
                    Screen::Items(_) | Screen::Equipment(_) | Screen::GameMenu(_)
                ) || (key.screen == Screen::Playing
                    && !matches!(key.control, Some(mota_control::HeroControl::Shopping))
                    && matches!(key.menu(), Some(MenuAction::ToggleMenu))))
        }),
    );
}

fn handle(
    mut commands: Commands,
    key: Res<KeyChange>,
    mut screen: ResMut<Screen>,
    handbook: player_monster_handbook::Handbook,
    inventory: Single<
        (
            Entity,
            &mota_inventory::Inventory,
            &mota_inventory::Equipped,
        ),
        With<Hero>,
    >,
    floors: player_floor_travel::FloorTravel,
    control: Single<&mota_control::HeroControl, With<Hero>>,
    access: Res<mota_control::MenuAccess>,
    dialogue: Res<mota_dialogue::DialogueQueue>,
    travel: Res<mota_travel::PendingTravel>,
) {
    let (hero, bag, equipped) = *inventory;
    let next = match key.screen {
        Screen::Equipment(selection) => {
            crate::equipment::browse(selection, key.key, hero, bag, equipped, &mut commands)
        }
        Screen::Items(selection)
            if selection.focus == ItemFocus::Sidebar && key.key != KeyCode::Enter =>
        {
            let Some(action) = key.menu() else { return };
            crate::navigate(Some(GameMenuChoice::Items), action, &handbook)
        }
        Screen::Items(selection) => crate::items::browse_items(
            selection,
            key.key,
            (hero, bag),
            || floors.open(),
            &mut commands,
        ),
        Screen::GameMenu(choice) => {
            let Some(action) = key.menu() else {
                return;
            };
            crate::navigate(choice, action, &handbook)
        }
        Screen::Playing
            if *access == mota_control::MenuAccess::Allowed
                && mota_movement::can_act(**control, &dialogue, &travel) =>
        {
            crate::open()
        }
        _ => return,
    };
    screen.set_if_neq(next);
}
