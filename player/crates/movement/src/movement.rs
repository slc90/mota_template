use crate::display;
use bevy::input::keyboard::KeyboardFocusLost;
use bevy::prelude::*;
use mota_characters::{Facing, Hero};
use mota_movement::{self as walk, DirectionKeys, MoveInput};
use player_keyboard::{HandleInput, KeyChange};

fn input(change: Res<KeyChange>, mut writer: MessageWriter<MoveInput>) {
    if change.screen != player_lifecycle::Screen::Playing
        || matches!(change.control, Some(mota_control::HeroControl::Shopping))
    {
        return;
    }
    let direction = match change.key {
        KeyCode::ArrowUp => Facing::Up,
        KeyCode::ArrowDown => Facing::Down,
        KeyCode::ArrowLeft => Facing::Left,
        KeyCode::ArrowRight => Facing::Right,
        KeyCode::KeyZ => {
            if change.pressed {
                writer.write(MoveInput::Turn);
            }
            return;
        }
        _ => return,
    };
    writer.write(if change.pressed {
        MoveInput::Start(direction)
    } else {
        MoveInput::Release(direction)
    });
}

/// 将本次输入交给移动规则。键盘和回放共用同一个消息游标。
pub fn apply_movement(world: &mut World) -> Result {
    world.run_system_cached(walk::handle)?;
    Ok(())
}

/// 本帧事件和场景切换结束后再决定能否继续走。
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct FinishMovement;

pub(super) fn release_focus(
    mut lost: MessageReader<KeyboardFocusLost>,
    held: Query<Entity, (With<Hero>, With<DirectionKeys>)>,
    mut commands: Commands,
) {
    if lost.read().next().is_some()
        && let Ok(id) = held.single()
    {
        commands.entity(id).remove::<DirectionKeys>();
    }
}

/// 安装地图操作和勇士外观更新。
pub struct MovementPlugin;
impl Plugin for MovementPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<MoveInput>()
            .add_observer(walk::on_placement)
            .add_systems(HandleInput, (input, apply_movement).chain())
            .add_systems(
                mota_event::GameTick,
                (release_focus, walk::advance, walk::begin_interaction)
                    .chain()
                    .before(mota_event::ReceiveEvents)
                    .in_set(player_lifecycle::MapActivity),
            )
            .add_systems(
                mota_event::GameTick,
                walk::finish
                    .after(mota_event::AdvanceEvents)
                    .in_set(FinishMovement)
                    .in_set(player_lifecycle::MapActivity),
            );
        if !app
            .world()
            .contains_resource::<player_lifecycle::Headless>()
        {
            app.add_systems(
                PostUpdate,
                display::sync.in_set(mota_map_render::UpdateOffsets),
            );
        }
    }
}
