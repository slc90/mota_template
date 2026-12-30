use bevy::{prelude::*, sprite::Anchor, text::FontSize};
use mota_attributes::{Attack, Defense, Health};
use mota_battle::{Battle, HeroStats, visible};
use mota_characters::Hero;
use mota_grid::GridSize;
use mota_map_index::CurrentMap;
use mota_map_render::{CellSize, MapSprite};
use mota_monsters::Monster;
use player_config::PlayerConfig;

pub(super) const FONT_SIZE: f32 = 18.;

const ROW_SPACING: f32 = 22.;
const INSET: f32 = 3.;

#[derive(Clone, Copy)]
enum Label {
    Damage,
    Critical,
}

#[derive(Component)]
pub(super) struct OverlayLayer {
    label: Label,
    outline: bool,
}

// 游玩和存档预览共用标注。开启时仍跟随地图精灵的可见性。
pub(super) fn sync_visibility(
    config: Res<PlayerConfig>,
    mut layers: Query<(Ref<OverlayLayer>, &mut Visibility)>,
) {
    for (layer, mut visibility) in &mut layers {
        if !config.is_changed() && !layer.is_added() {
            continue;
        }
        let enabled = match layer.label {
            Label::Damage => config.show_map_damage,
            Label::Critical => config.show_attack_critical,
        };
        visibility.set_if_neq(if enabled {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
}

// 文字跟随精灵一起显示和移除。四个方向的黑字叠在彩色数字下方形成描边。
pub(super) fn spawn(
    mut commands: Commands,
    screen: Res<player_lifecycle::Screen>,
    current: Res<CurrentMap>,
    sprites: Query<(Entity, &ChildOf), Added<MapSprite>>,
    monsters: Query<(EntityRef, &ChildOf, &Monster, &GridSize)>,
    cell: Res<CellSize>,
) {
    for (entity, parent) in &sprites {
        let Ok((object, floor, monster, size)) = monsters.get(parent.parent()) else {
            continue;
        };
        if floor.parent() != screen.displayed_map(current.0) {
            continue;
        }
        crate::phase_bar::spawn(&mut commands, entity, object, &cell);
        spawn_layers(&mut commands, entity, monster, size, &cell, None);
    }
}

// 标注的文本、颜色和字宽在正常游玩和静态预览中按同一规则计算。
struct Labels {
    damage: (String, Color, f32),
    critical: (String, Color, f32),
}

impl Labels {
    fn new(hero: HeroStats, monster: EntityRef) -> Self {
        let prediction = Battle::from_entity(hero, monster).forecast();
        Self {
            damage: crate::damage::label(prediction.loss, Health(hero.health)),
            critical: crate::critical::label(prediction.critical),
        }
    }

    fn write(
        &self,
        layer: &OverlayLayer,
        width: f32,
        text: &mut Text2d,
        font: &mut TextFont,
        tint: &mut TextColor,
    ) {
        let (value, color, size) = match layer.label {
            Label::Damage => &self.damage,
            Label::Critical => &self.critical,
        };
        if text.0 != *value {
            text.0.clone_from(value);
            let digits = value.chars().count().max(1) as f32;
            font.font_size = FontSize::Px(size.min(width / (digits * 0.62)));
        }
        if !layer.outline {
            tint.0 = *color;
        }
    }
}

/// 以独立世界中的勇士与怪物属性，在静态地图上绘制战斗预估。
pub fn show_preview(
    commands: &mut Commands,
    cell: &CellSize,
    hero: EntityRef,
    object: EntityRef,
    sprite: Entity,
) {
    let (Some(monster), Some(size)) = (object.get::<Monster>(), object.get::<GridSize>()) else {
        return;
    };
    if !visible(hero, object) {
        commands.entity(sprite).insert(Visibility::Hidden);
        return;
    }
    crate::phase_bar::spawn(commands, sprite, object, cell);
    let labels = Labels::new(HeroStats::read(hero), object);
    spawn_layers(commands, sprite, monster, size, cell, Some(&labels));
}

fn spawn_layers(
    commands: &mut Commands,
    entity: Entity,
    monster: &Monster,
    size: &GridSize,
    cell: &CellSize,
    labels: Option<&Labels>,
) {
    // 精灵原点位于占用区域底边中点，战斗格从左下角算起。
    let offset = monster.battle_cell.as_vec2() - Vec2::X * (size.width as f32 * 0.5);
    let left = offset * cell.0 + Vec2::new(INSET, cell.0 * 0.5);
    commands.entity(entity).with_children(|parent| {
        // 两行围绕战斗格中线排列，放大无穷符号时保持行中心不变。
        for (label, y) in [
            (Label::Damage, -ROW_SPACING * 0.5),
            (Label::Critical, ROW_SPACING * 0.5),
        ] {
            let origin = left + Vec2::Y * y;
            // 地图精灵的深度在 [0, 1) 内，描边和彩字依次叠在上方。
            for (x, dy) in [(-1., -1.), (-1., 1.), (1., -1.), (1., 1.), (0., 0.)] {
                let outline = x != 0.;
                let z = if outline { 1. } else { 2. };
                let layer = OverlayLayer { label, outline };
                let mut text = Text2d::default();
                let mut font = TextFont::from_font_weight(FontWeight::BOLD);
                let mut color = TextColor(Color::BLACK);
                if let Some(labels) = labels {
                    labels.write(
                        &layer,
                        cell.0 - 2. * INSET,
                        &mut text,
                        &mut font,
                        &mut color,
                    );
                }
                parent.spawn((
                    layer,
                    text,
                    font,
                    color,
                    Anchor::CENTER_LEFT,
                    Transform::from_translation((origin + Vec2::new(x, dy)).extend(z)),
                ));
            }
        }
    });
}

// 阶段切换和变身只替换该对象的精灵和标注，其他动画不重新开始。
pub(super) fn refresh_forms(
    mut commands: Commands,
    monsters: Query<
        (Ref<Monster>, &Children, &ChildOf),
        Or<(Changed<Monster>, Changed<mota_battle::MonsterProgress>)>,
    >,
    sprites: Query<(), With<MapSprite>>,
) {
    for (monster, children, parent) in &monsters {
        if monster.is_added() {
            continue;
        }
        let root = parent.parent();
        for id in children.iter().filter(|id| sprites.contains(*id)) {
            commands.entity(id).despawn();
            commands.queue(move |world: &mut World| mota_map_render::show_map(world, root));
        }
    }
}

pub(super) fn sync(
    screen: Res<player_lifecycle::Screen>,
    current: Res<CurrentMap>,
    floors: Query<&Children>,
    cell: Res<CellSize>,
    hero: Single<EntityRef, With<Hero>>,
    monsters: Query<(EntityRef, &Children, Ref<Health>, Ref<Attack>, Ref<Defense>), With<Monster>>,
    mut sprites: Query<
        (Ref<MapSprite>, &Children, &mut Visibility),
        (Without<Monster>, Without<Hero>),
    >,
    mut labels: Query<
        (&OverlayLayer, &mut Text2d, &mut TextFont, &mut TextColor),
        (Without<Monster>, Without<Hero>),
    >,
    mut previous: Local<Option<HeroStats>>,
) {
    let Ok(objects) = floors.get(screen.displayed_map(current.0)) else {
        return;
    };
    let stats = HeroStats::read(*hero);
    let changed = previous.replace(stats) != Some(stats);
    for (enemy, children, health, attack, defense) in monsters.iter_many(objects.iter()).flatten() {
        for id in children.iter() {
            let Ok((sprite, parts, mut visibility)) = sprites.get_mut(id) else {
                continue;
            };
            let shown = visible(*hero, enemy);
            visibility.set_if_neq(if shown {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            });
            if health.0 == 0
                || (!changed
                    && !sprite.is_added()
                    && !health.is_changed()
                    && !attack.is_changed()
                    && !defense.is_changed())
            {
                continue;
            }
            let values = Labels::new(stats, enemy);
            let width = cell.0 - 2. * INSET;
            for part in parts.iter() {
                let Ok((layer, mut text, mut font, mut tint)) = labels.get_mut(part) else {
                    continue;
                };
                values.write(layer, width, &mut text, &mut font, &mut tint);
            }
        }
    }
}
