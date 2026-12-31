use bevy::{prelude::*, sprite::Anchor, text::FontSize};
use mota_attributes::{Attack, Defense, Health};
use mota_battle::{HeroStats, Loss, walking_damage};
use mota_characters::Hero;
use mota_grid::GridPosition;
use mota_map_index::{CurrentMap, InstanceHandle};
use mota_map_render::CellSize;
use player_config::PlayerConfig;
use player_lifecycle::Screen;

#[derive(Default)]
pub(super) struct Display {
    layer: Option<Entity>,
    view: Option<(Entity, Entity, HeroStats, bool)>,
}

// 只在位置、通行、伤害来源或勇士能力变化时重算。图层挂在楼层下，随整张地图隐藏。
pub(super) fn sync(
    world: &World,
    mut commands: Commands,
    hero: Single<EntityRef, With<Hero>>,
    current: Res<CurrentMap>,
    screen: Res<Screen>,
    config: Res<PlayerConfig>,
    changed: Query<
        (),
        (
            With<InstanceHandle>,
            Or<(
                Changed<GridPosition>,
                Changed<mota_object::Passage>,
                Changed<mota_terrains::Active>,
                Changed<mota_inventory::Inventory>,
                Changed<Health>,
                Changed<Attack>,
                Changed<Defense>,
                Changed<mota_monsters::MonsterInfo>,
                Changed<mota_characters::Joined>,
            )>,
        ),
    >,
    floors: Query<Ref<Children>>,
    mut previous: Local<Display>,
) {
    let root = screen.displayed_map(current.0);
    let view = (
        root,
        hero.id(),
        HeroStats::read(*hero),
        config.show_walk_damage,
    );
    if previous.view == Some(view)
        && changed.is_empty()
        && !floors.get(root).is_ok_and(|children| children.is_changed())
    {
        return;
    }
    previous.view = Some(view);
    if !config.show_walk_damage {
        if let Some(id) = previous.layer.take() {
            commands.entity(id).try_despawn();
        }
        return;
    }
    let layer = match previous.layer {
        Some(id) if world.get::<ChildOf>(id).is_some_and(|p| p.parent() == root) => {
            commands.entity(id).despawn_children();
            id
        }
        old => {
            if let Some(id) = old {
                commands.entity(id).try_despawn();
            }
            commands
                .spawn((ChildOf(root), Transform::IDENTITY, Visibility::Inherited))
                .id()
        }
    };
    previous.layer = Some(layer);
    show_walk_preview(
        &mut commands,
        world,
        root,
        *hero,
        layer,
        world.resource::<CellSize>(),
    );
}

/// 游玩、楼层预览与存档预览共用一格底部的伤害标注。
pub fn show_walk_preview(
    commands: &mut Commands,
    source: &World,
    map: Entity,
    hero: EntityRef,
    parent: Entity,
    cell: &CellSize,
) {
    let health = *hero.components::<&Health>();
    for (pos, damage) in walking_damage(source, hero, map) {
        let (value, color, size) = crate::damage::label(Loss::Finite(damage), health);
        let size = size.min((cell.0 - 6.) / (value.chars().count() as f32 * 0.62));
        let origin = cell.bottom_center(&pos, &default()) + Vec2::Y * 2.;
        for (x, y) in [(-1., -1.), (-1., 1.), (1., -1.), (1., 1.), (0., 0.)] {
            let outline = x != 0.;
            commands.spawn((
                ChildOf(parent),
                Text2d::new(&value),
                TextFont {
                    font_size: FontSize::Px(size),
                    ..TextFont::from_font_weight(FontWeight::BOLD)
                },
                TextColor(if outline { Color::BLACK } else { color }),
                Anchor::BOTTOM_CENTER,
                Transform::from_translation((origin + Vec2::new(x, y)).extend(if outline {
                    1.
                } else {
                    2.
                })),
            ));
        }
    }
}
