use bevy::prelude::*;
use mota_animation::{FIELD_HIT, SPIKE_HIT};
use mota_battle::HazardHit;
use mota_game_audio::PlaySound;
use mota_map_render::{MapAnimation, MapSprite};

#[derive(Component)]
pub(super) struct Impact(MapAnimation);

// 漩涡跟随勇士，突刺跟随地形。换层或机关改变外观时，特效随主精灵一起销毁。
pub(super) fn on_hit(hit: On<HazardHit>, world: &World, mut commands: Commands) -> Result {
    let (object, clip) = match *hit {
        HazardHit::Monster(hero) => {
            commands.trigger(PlaySound(mota_sounds::ACTION));
            (hero, FIELD_HIT)
        }
        HazardHit::Spikes(trap) => (trap, SPIKE_HIT),
    };
    let children = |id| {
        world
            .get::<Children>(id)
            .into_iter()
            .flat_map(Children::iter)
    };
    let Some(parent) = children(object).find(|&id| world.get::<MapSprite>(id).is_some()) else {
        return Ok(());
    };
    // 连走时同一对象每次从头播放，避免在一个勇士身上叠出多团漩涡。
    for old in children(parent).filter(|&id| world.get::<Impact>(id).is_some()) {
        commands.entity(old).despawn();
    }
    commands.spawn((
        Name::new(clip.name),
        ChildOf(parent),
        Impact(MapAnimation::new(clip, world)?),
        Sprite::default(),
        Transform::from_xyz(0., 0., 1.),
    ));
    Ok(())
}

pub(super) fn animate(
    mut commands: Commands,
    time: Res<Time>,
    real: Res<Time<Real>>,
    mut effects: Query<(Entity, &mut Impact, &mut Sprite)>,
) {
    // 录像停在最后一步时，已触发的短特效仍能播完。
    let elapsed = if time.delta().is_zero() {
        real.delta()
    } else {
        time.delta()
    };
    for (entity, mut hit, mut sprite) in &mut effects {
        let delta = (!hit.is_added()).then_some(elapsed);
        if !hit.0.tick(entity, &mut sprite, &mut commands, delta) {
            commands.entity(entity).despawn();
        }
    }
}

/// 撤回、读档或录像跳转后，清除旧进度与补算期间的命中特效。
pub fn clear_impacts(world: &mut World) {
    let effects: Vec<_> = world
        .query_filtered::<Entity, With<Impact>>()
        .iter(world)
        .collect();
    for entity in effects {
        world.despawn(entity);
    }
}
