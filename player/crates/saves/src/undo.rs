use bevy::prelude::*;
use mota_dialogue::DialogueQueue;
use mota_travel::PendingTravel;
use player_keyboard::KeyChange;
use player_lifecycle::Screen;

pub(super) fn requested(
    key: Res<KeyChange>,
    dialogue: Option<Res<DialogueQueue>>,
    travel: Option<Res<PendingTravel>>,
) -> bool {
    if !key.pressed || key.key != KeyCode::Backspace {
        return false;
    }
    match key.screen {
        Screen::GameOver => true,
        Screen::Playing => matches!(
            (key.control, dialogue, travel),
            (Some(control), Some(dialogue), Some(travel))
                if mota_movement::can_act(control, &dialogue, &travel)
        ),
        _ => false,
    }
}

/// 恢复最近一次交互前的进度和地图画面，供退格键和战败自动撤回共用。
pub fn undo(world: &mut World) {
    match restore(world) {
        Ok(true) => world.insert_resource(Screen::Playing),
        Ok(false) => {}
        Err(error) => {
            tracing::error!(%error, "撤回失败，退出 Player");
            world.insert_resource(Screen::Exiting);
        }
    }
}

fn restore(world: &mut World) -> Result<bool> {
    let previous = world.resource::<mota_map_index::CurrentMap>().0;
    if !mota_game_world::undo(world)? {
        return Ok(false);
    }
    if !world.contains_resource::<player_lifecycle::Headless>()
        && previous != world.resource::<mota_map_index::CurrentMap>().0
    {
        mota_map_render::hide_map(world, previous);
    }
    crate::input::show_current_map(world)?;
    Ok(true)
}
