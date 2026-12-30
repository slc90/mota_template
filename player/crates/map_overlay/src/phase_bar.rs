use bevy::prelude::*;
use mota_battle::MonsterProgress;
use mota_grid::{GridPosition, GridSize};
use mota_map_render::CellSize;
use mota_monsters::{FollowingPhases, PhaseBar};

/// 血条随怪物精灵显隐，中心对齐制作者指定的地图格。
pub(super) fn spawn(commands: &mut Commands, sprite: Entity, object: EntityRef, cell: &CellSize) {
    let (Some(phases), Some(bar)) = (object.get::<FollowingPhases>(), object.get::<PhaseBar>())
    else {
        return;
    };
    let (position, size) = object.components::<(&GridPosition, &GridSize)>();
    let center = (Vec2::new(bar.0 as f32, bar.1 as f32) + Vec2::splat(0.5)) * cell.0
        - cell.bottom_center(position, size);
    let cleared = object
        .get::<MonsterProgress>()
        .copied()
        .unwrap_or_default()
        .cleared();
    let count = phases.0.len() + 1;
    let width = cell.0 * 4.;
    let height = cell.0 * 0.25;
    let segment = width / count as f32;
    let gap = 2_f32.min(segment * 0.2);
    commands.entity(sprite).with_children(|parent| {
        parent.spawn((
            Sprite::from_color(
                Color::srgb_u8(26, 21, 27),
                Vec2::new(width + 6., height + 6.),
            ),
            Transform::from_translation(center.extend(3.)),
        ));
        parent.spawn((
            Sprite::from_color(
                Color::srgb_u8(222, 210, 190),
                Vec2::new(width + gap, height + 2.),
            ),
            Transform::from_translation(center.extend(3.1)),
        ));
        for i in 0..count {
            let tint = if i < cleared {
                Color::srgb_u8(105, 104, 109)
            } else {
                Color::srgb_u8(228, 45, 44)
            };
            let x = (i as f32 + 0.5) * segment - width * 0.5;
            parent.spawn((
                Sprite::from_color(tint, Vec2::new(segment - gap, height - 2.)),
                Transform::from_translation((center + Vec2::X * x).extend(3.2)),
            ));
        }
    });
}
