mod view;

use bevy::prelude::*;
use mota_inventory::{Equipped, Inventory, Slot};
use player_lifecycle::{EquipmentSelection, GameMenuChoice, Screen};
pub(super) use view::show;

pub(super) fn browse(
    mut selection: EquipmentSelection,
    key: KeyCode,
    hero: Entity,
    bag: &Inventory,
    equipped: &Equipped,
    commands: &mut Commands,
) -> Screen {
    let mut choices = equipped.choices(bag, Slot::ALL[selection.slot]);
    match (selection.choice, key) {
        (None, KeyCode::Escape | KeyCode::KeyX) => {
            return Screen::GameMenu(Some(GameMenuChoice::Equipment));
        }
        (Some(_), KeyCode::Escape | KeyCode::KeyX) => selection.choice = None,
        (None, KeyCode::Enter) => selection.choice = choices.next().map(|_| 0),
        (Some(index), KeyCode::Enter) => {
            if let Some(change) = choices.nth(index) {
                commands.queue(move |world: &mut World| {
                    mota_game_world::change_gear(world, hero, change)
                });
            }
            selection.choice = None;
        }
        (_, KeyCode::ArrowUp | KeyCode::ArrowDown) => {
            let (index, count) = if let Some(index) = &mut selection.choice {
                (index, choices.count())
            } else {
                (&mut selection.slot, Slot::ALL.len())
            };
            *index = if key == KeyCode::ArrowUp {
                (*index + count - 1) % count
            } else {
                (*index + 1) % count
            };
        }
        _ => {}
    }
    Screen::Equipment(selection)
}
