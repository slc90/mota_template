use bevy::prelude::*;
use mota_project::{
    Facing, Hero,
    game::{DialogueQueue, HeroControl, PendingTravel},
};
use player_keyboard::{HandleInput, KeyChange};

/// 按当前画面分派完成后处理地图操作。
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct HandleMovement;

/// 玩家发起的地图操作。
#[derive(Message)]
pub enum MoveInput {
    /// 原地顺时针转向。
    Turn,
}

/// 返回按键是否由移动处理。
pub fn route(change: KeyChange, writer: &mut MessageWriter<MoveInput>) -> bool {
    if change.key != KeyCode::KeyZ {
        return false;
    }
    if change.pressed {
        writer.write(MoveInput::Turn);
    }
    true
}

/// 安装地图操作和勇士外观更新。
pub struct MovementPlugin;
impl Plugin for MovementPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<MoveInput>()
            .add_systems(HandleInput, handle.in_set(HandleMovement))
            .add_systems(PostUpdate, display);
    }
}

fn handle(
    mut inputs: MessageReader<MoveInput>,
    mut hero: Query<(&mut Facing, &HeroControl), With<Hero>>,
    dialogue: Option<Res<DialogueQueue>>,
    travel: Option<Res<PendingTravel>>,
) {
    for input in inputs.read() {
        let (Ok((mut facing, control)), Some(dialogue), Some(travel)) =
            (hero.single_mut(), dialogue.as_deref(), travel.as_deref())
        else {
            continue;
        };
        if !control.can_act(dialogue, travel) {
            continue;
        }
        match input {
            MoveInput::Turn => *facing = facing.clockwise(),
        }
    }
}

fn display(
    hero: Query<(&Facing, &Children), With<Hero>>,
    mut sprites: Query<&mut Sprite, With<mota_map_render::MapSprite>>,
) {
    let Ok((facing, children)) = hero.single() else {
        return;
    };
    for child in children.iter() {
        if let Ok(mut sprite) = sprites.get_mut(child)
            && sprite
                .texture_atlas
                .as_ref()
                .is_some_and(|atlas| atlas.index != Hero::standing(*facing))
            && let Some(atlas) = &mut sprite.texture_atlas
        {
            atlas.index = Hero::standing(*facing);
        }
    }
}
