use bevy::prelude::*;
use mota_cutscene::{Clip, Stage};
use mota_grid::GridPosition;
use mota_map_index::CurrentMap;
use mota_map_render::{CellSize, MapAnimation, hide_map, show_map};

#[derive(Default)]
pub(super) struct View {
    away: Option<(Entity, Entity)>,
    clip: Option<&'static Clip>,
    effect: Option<Entity>,
}

/// 保留勇士所在楼层的精灵，只在取景期间显示目标楼层。
pub(super) fn display(world: &mut World, mut view: Local<View>) -> Result {
    let stage = world.resource::<Stage>();
    let focus = stage.focus.filter(|_| !stage.skipping);
    let clip = stage.clip();
    let current = world.get_resource::<CurrentMap>().map(|c| c.0);
    let next = current.zip(focus.map(|f| f.map)).filter(|(a, b)| a != b);
    if next != view.away {
        if let Some((original, shown)) = view.away.take() {
            if Some(shown) != current && world.entities().contains(shown) {
                hide_map(world, shown);
            }
            if current == Some(original) {
                world.entity_mut(original).insert(Visibility::Inherited);
            }
        }
        if let Some((original, shown)) = next {
            show_map(world, shown)?;
            world.entity_mut(original).insert(Visibility::Hidden);
            view.away = next;
        }
    }
    if clip.map(std::ptr::from_ref) != view.clip.map(std::ptr::from_ref) || focus.is_none() {
        if let Some(id) = view.effect.take() {
            world.despawn(id);
        }
        view.clip = clip;
        if let Some(animation) = focus.and_then(|f| f.effect) {
            let animation = MapAnimation::new(animation, world)?;
            view.effect = Some(
                world
                    .spawn((
                        ShotEffect(animation.centered()),
                        Sprite::default(),
                        bevy::sprite::Anchor::CENTER,
                    ))
                    .id(),
            );
        }
    }
    Ok(())
}

#[derive(Component)]
pub(super) struct ShotEffect(MapAnimation);

pub(super) fn subject(stage: &Stage, positions: &Query<&GridPosition>) -> Option<Vec2> {
    let id = stage.focus?.actor?;
    let pos = positions.get(id).ok()?;
    let delta = stage
        .stride(id)
        .map_or(Vec2::ZERO, |(d, p)| d.offset().as_vec2() * p);
    Some(Vec2::new(pos.x as f32, pos.y as f32) + delta)
}

pub(super) fn animate(
    stage: Res<Stage>,
    time: Res<Time>,
    cell: Res<CellSize>,
    positions: Query<&GridPosition>,
    mut effects: Query<(
        Entity,
        &mut ShotEffect,
        &mut Sprite,
        &mut Transform,
        &mut Visibility,
    )>,
    mut commands: Commands,
) {
    let Some(focus) = stage.focus else { return };
    let pos = subject(&stage, &positions).unwrap_or(focus.cell);
    for (id, mut effect, mut sprite, mut transform, mut visibility) in &mut effects {
        transform.translation = ((pos + Vec2::splat(0.5)) * cell.0).extend(2.);
        let delta = (!effect.is_added()).then_some(time.delta());
        if !effect.0.tick(id, &mut sprite, &mut commands, delta) {
            *visibility = Visibility::Hidden;
        }
    }
}
