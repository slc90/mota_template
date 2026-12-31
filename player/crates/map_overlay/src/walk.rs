use bevy::{
    image::ImageSampler,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
    text::FontSize,
};
use mota_attributes::{Attack, Defense, Health};
use mota_battle::{HeroStats, Loss, walking_damage};
use mota_characters::Hero;
use mota_grid::GridPosition;
use mota_map_index::{CurrentMap, InstanceHandle};
use mota_map_render::CellSize;
use player_config::PlayerConfig;
use player_lifecycle::Screen;

// 共用一张透明角标图，每个危险格只需一个精灵。相邻两格各自向内留边。
#[derive(Resource, Clone)]
pub(super) struct Corners(Handle<Image>);

impl FromWorld for Corners {
    fn from_world(world: &mut World) -> Self {
        const SIDE: u32 = 64;
        let mut pixels = Vec::with_capacity((SIDE * SIDE * 4) as usize);
        for y in 0..SIDE {
            for x in 0..SIDE {
                let dx = x.min(SIDE - 1 - x);
                let dy = y.min(SIDE - 1 - y);
                pixels.extend(match (dx.min(dy), dx.max(dy)) {
                    (2..=4, 2..=13) => [245, 245, 245, 160],
                    (1..=5, 1..=14) => [16, 16, 20, 115],
                    _ => [0; 4],
                });
            }
        }
        let mut image = Image::new(
            Extent3d {
                width: SIDE,
                height: SIDE,
                ..default()
            },
            TextureDimension::D2,
            pixels,
            TextureFormat::Rgba8UnormSrgb,
            default(),
        );
        image.sampler = ImageSampler::nearest();
        Self(world.resource_mut::<Assets<Image>>().add(image))
    }
}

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
    draw(
        &mut commands,
        world.resource::<Corners>(),
        world,
        root,
        *hero,
        layer,
        world.resource::<CellSize>(),
    );
}

/// 用存档中的勇士和地图状态绘制危险格，沿用当前的预览设置。
pub fn show_walk_preview(
    world: &mut World,
    source: &World,
    map: Entity,
    hero: EntityRef,
    parent: Entity,
    cell: &CellSize,
) {
    if world.resource::<PlayerConfig>().show_walk_damage {
        let corners = world.resource::<Corners>().clone();
        draw(
            &mut world.commands(),
            &corners,
            source,
            map,
            hero,
            parent,
            cell,
        );
    }
}

fn draw(
    commands: &mut Commands,
    corners: &Corners,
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
        let origin = cell.bottom_center(&pos, &default()) + Vec2::Y * (cell.0 * 0.5);
        commands.spawn((
            ChildOf(parent),
            Sprite {
                image: corners.0.clone(),
                custom_size: Some(Vec2::splat(cell.0)),
                ..default()
            },
            Transform::from_translation(origin.extend(1.)),
        ));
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
                Transform::from_translation((origin + Vec2::new(x, y)).extend(if outline {
                    1.
                } else {
                    2.
                })),
            ));
        }
    }
}
