use bevy::prelude::*;
use mota_project::{
    Hero,
    game::{DialogueQueue, HeroControl, MenuAccess, PendingTravel},
};
use player_keyboard::{HandleInput, KeyChange, MenuAction, ReadKeyboard};
use player_lifecycle::{MapActivity, Screen};

/// 在地图活动推进前，按当前界面分派键盘操作。
pub struct ActionRouterPlugin;

impl Plugin for ActionRouterPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            HandleInput,
            dispatch.before(player_movement::HandleMovement),
        )
        .configure_sets(Update, MapActivity.after(ReadKeyboard));
    }
}

// 每个操作只按按下时的画面分派一次。切换后的画面从下一次按键开始接收输入。
fn dispatch(
    mut actions: MessageReader<KeyChange>,
    mut movement: MessageWriter<player_movement::MoveInput>,
    mut screen: ResMut<Screen>,
    handbook: player_monster_handbook::Handbook,
    hero: Query<&HeroControl, With<Hero>>,
    access: Option<Res<MenuAccess>>,
    mut dialogue: Option<ResMut<DialogueQueue>>,
    travel: Option<Res<PendingTravel>>,
    mut commands: Commands,
) {
    for &change in actions.read() {
        if *screen == Screen::Playing && player_movement::route(change, &mut movement) {
            continue;
        }
        if !change.pressed {
            continue;
        }
        let action = match change.key {
            KeyCode::ArrowUp => MenuAction::Previous,
            KeyCode::ArrowDown => MenuAction::Next,
            KeyCode::Enter => MenuAction::Confirm,
            KeyCode::Escape | KeyCode::KeyX => MenuAction::ToggleMenu,
            _ => continue,
        };
        let next = match *screen {
            Screen::Title(choice) => player_title_screen::navigate(choice, action, &mut commands),
            Screen::Playing => {
                if matches!(action, MenuAction::Confirm)
                    && let Some(queue) = dialogue.as_deref_mut()
                    && !queue.0.is_empty()
                {
                    queue.0.pop_front();
                    continue;
                }
                let (Ok(control), Some(dialogue), Some(travel)) =
                    (hero.single(), dialogue.as_deref(), travel.as_deref())
                else {
                    continue;
                };
                if !matches!(action, MenuAction::ToggleMenu)
                    || !control.can_act(dialogue, travel)
                    || access.as_deref() != Some(&MenuAccess::Allowed)
                {
                    continue;
                }
                player_game_menu::open()
            }
            Screen::GameMenu(choice) => player_game_menu::navigate(choice, action, &handbook),
            Screen::MonsterHandbook(index) => handbook.navigate(index, action),
            Screen::MonsterDetail(index) => match action {
                MenuAction::ToggleMenu => Screen::MonsterHandbook(index),
                _ => continue,
            },
            Screen::GameOver if matches!(action, MenuAction::Confirm) => Screen::Exiting,
            Screen::GameOver | Screen::Exiting => continue,
        };
        screen.set_if_neq(next);
    }
}
