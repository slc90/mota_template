use crate::{display, walk};
use bevy::prelude::*;
use mota_project::Facing;
use player_keyboard::{HandleInput, KeyChange};

/// 按当前画面分派完成后处理地图操作。
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct HandleMovement;

/// 玩家发起的地图操作。
#[derive(Message)]
pub enum MoveInput {
    /// 原地顺时针转向。
    Turn,
    /// 按下方向键，起步或指定下一步。
    Start(Facing),
    /// 松开指定的方向键。
    Release(Facing),
}

/// 返回按键是否由移动处理。
pub fn route(change: KeyChange, writer: &mut MessageWriter<MoveInput>) -> bool {
    let direction = match change.key {
        KeyCode::ArrowUp => Facing::Up,
        KeyCode::ArrowDown => Facing::Down,
        KeyCode::ArrowLeft => Facing::Left,
        KeyCode::ArrowRight => Facing::Right,
        KeyCode::KeyZ => {
            if change.pressed {
                writer.write(MoveInput::Turn);
            }
            return true;
        }
        _ => return false,
    };
    writer.write(if change.pressed {
        MoveInput::Start(direction)
    } else {
        MoveInput::Release(direction)
    });
    true
}

/// 本帧事件和场景切换结束后再决定能否继续走。
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct FinishMovement;

/// 安装地图操作和勇士外观更新。
pub struct MovementPlugin;
impl Plugin for MovementPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<MoveInput>()
            .add_observer(walk::on_placement)
            .add_systems(HandleInput, walk::handle.in_set(HandleMovement))
            .add_systems(
                Update,
                (walk::release_focus, walk::advance)
                    .chain()
                    .before(mota_event::ReceiveEvents)
                    .in_set(player_lifecycle::MapActivity),
            )
            .add_systems(
                Update,
                walk::finish
                    .after(mota_event::AdvanceEvents)
                    .in_set(FinishMovement)
                    .in_set(player_lifecycle::MapActivity),
            )
            .add_systems(
                PostUpdate,
                display::sync.in_set(mota_map_render::UpdateOffsets),
            );
    }
}
