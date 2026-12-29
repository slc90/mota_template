use bevy::prelude::*;
use mota_project::{
    GOLD_SHOP, Hero,
    game::{DialogueQueue, HeroControl, MenuAccess, PendingTravel, ShopVisit},
};
use player_keyboard::{HandleInput, KeyChange, MenuAction, ReadKeyboard};
use player_lifecycle::{MapActivity, Screen};

/// 在地图活动推进前，按当前界面分派键盘操作。
pub struct ActionRouterPlugin;

impl Plugin for ActionRouterPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            HandleInput,
            (
                dispatch,
                player_floor_travel::sync_preview.run_if(resource_changed::<Screen>),
            )
                .chain()
                .before(player_movement::HandleMovement),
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
    mut hero: Query<&mut HeroControl, With<Hero>>,
    bag: Query<&mota_project::game::Inventory, With<Hero>>,
    access: Option<Res<MenuAccess>>,
    mut dialogue: Option<ResMut<DialogueQueue>>,
    travel: Option<Res<PendingTravel>>,
    mut floors: player_floor_travel::FloorTravel,
    mut commands: Commands,
) {
    for &change in actions.read() {
        if *screen == Screen::Playing {
            // 商店仍在地图上显示，先让它接收方向键，避免选择时触发行走。
            if let Ok(mut control) = hero.single_mut()
                && let HeroControl::Shopping(visit) = *control
            {
                if change.pressed
                    && let Some(action) = menu_action(change.key)
                {
                    control.set_if_neq(HeroControl::Shopping(shop_action(visit, action)));
                }
                continue;
            }
            if player_movement::route(change, &mut movement) {
                continue;
            }
        }
        if !change.pressed {
            continue;
        }
        if let Screen::FloorSelect(selected) = *screen {
            if let Ok(mut control) = hero.single_mut() {
                screen.set_if_neq(floors.navigate(selected, change.key, &mut control));
            }
            continue;
        }
        if *screen == Screen::Playing && change.key == KeyCode::KeyG {
            if let (Ok(control), Some(queue), Some(pending)) =
                (hero.single(), dialogue.as_deref(), travel.as_deref())
                && control.can_act(queue, pending)
                && let Some(next) = floors.open()
            {
                *screen = next;
            }
            continue;
        }
        let Some(action) = menu_action(change.key) else {
            continue;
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
            Screen::GameMenu(choice) => {
                let Ok(inventory) = bag.single() else {
                    continue;
                };
                player_game_menu::navigate(choice, action, &handbook, inventory)
            }
            Screen::Items(index) => {
                let Ok(inventory) = bag.single() else {
                    continue;
                };
                if matches!(action, MenuAction::Confirm)
                    && inventory.items().nth(index)
                        == Some(mota_project::game::Possession::Teleporter)
                    && let Some(next) = floors.open()
                {
                    next
                } else {
                    player_game_menu::browse_items(index, action, inventory)
                }
            }
            Screen::MonsterHandbook(index) => handbook.navigate(index, action),
            Screen::MonsterDetail(index) => match action {
                MenuAction::ToggleMenu => Screen::MonsterHandbook(index),
                _ => continue,
            },
            Screen::GameOver if matches!(action, MenuAction::Confirm) => Screen::Exiting,
            Screen::FloorSelect(_) | Screen::GameOver | Screen::Exiting => continue,
        };
        screen.set_if_neq(next);
    }
}

fn menu_action(key: KeyCode) -> Option<MenuAction> {
    match key {
        KeyCode::ArrowUp => Some(MenuAction::Previous),
        KeyCode::ArrowDown => Some(MenuAction::Next),
        KeyCode::Enter => Some(MenuAction::Confirm),
        KeyCode::Escape | KeyCode::KeyX => Some(MenuAction::ToggleMenu),
        _ => None,
    }
}

fn shop_action(visit: ShopVisit, action: MenuAction) -> ShopVisit {
    use ShopVisit::*;
    let count = GOLD_SHOP.offers.len();
    match (visit, action) {
        (Choosing(i), MenuAction::Previous) => Choosing((i + count - 1) % count),
        (Choosing(i), MenuAction::Next) => Choosing((i + 1) % count),
        (Choosing(i), MenuAction::Confirm) => Buy(i),
        (Choosing(_), MenuAction::ToggleMenu) | (Insufficient, MenuAction::Confirm) => Leave,
        _ => visit,
    }
}
