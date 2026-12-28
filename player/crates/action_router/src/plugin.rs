use bevy::prelude::*;
use mota_project::{
    Hero,
    game::{DialogueQueue, HeroControl, MenuAccess, PendingTravel},
};
use player_keyboard::{HandleInput, MenuAction, ReadKeyboard};
use player_lifecycle::{MapActivity, Screen};

/// 在地图活动推进前，按当前界面分派键盘操作。
pub struct ActionRouterPlugin;

impl Plugin for ActionRouterPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(HandleInput, dispatch)
            .configure_sets(Update, MapActivity.after(ReadKeyboard));
    }
}

// 每个操作只按按下时的画面分派一次。切换后的画面从下一次按键开始接收输入。
fn dispatch(
    mut actions: MessageReader<MenuAction>,
    mut screen: ResMut<Screen>,
    hero: Query<&HeroControl, With<Hero>>,
    access: Option<Res<MenuAccess>>,
    dialogue: Option<Res<DialogueQueue>>,
    travel: Option<Res<PendingTravel>>,
    mut commands: Commands,
) {
    for &action in actions.read() {
        let next = match *screen {
            Screen::Title(choice) => player_title_screen::navigate(choice, action, &mut commands),
            Screen::Playing => {
                if !matches!(action, MenuAction::ToggleMenu)
                    || hero.single().ok() != Some(&HeroControl::Free)
                    || access.as_deref() != Some(&MenuAccess::Allowed)
                    || !dialogue.as_deref().is_some_and(|queue| queue.0.is_empty())
                    || !travel.as_deref().is_some_and(|pending| pending.0.is_none())
                {
                    continue;
                }
                player_game_menu::open()
            }
            Screen::GameMenu(choice) => player_game_menu::navigate(choice, action, &mut commands),
            Screen::Exiting => continue,
        };
        screen.set_if_neq(next);
    }
}
