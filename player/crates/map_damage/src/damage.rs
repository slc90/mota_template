use bevy::{prelude::*, sprite::Anchor, text::FontSize};
use mota_map::GridSize;
use mota_map_index::CurrentMap;
use mota_map_render::{CellSize, MapSprite};
use mota_project::{
    Hero, Monster,
    attributes::{Attack, Defense, Health, Shield},
    battle::{Combatant, Loss, estimate_loss},
};

const FONT_SIZE: f32 = 18.;
const MIN_FONT_SIZE: f32 = 12.;
const INSET: f32 = 3.;

#[derive(Component)]
pub(super) enum DamageLayer {
    Number,
    Outline,
}

// 文字跟随精灵一起显示和移除。四个方向的黑字叠在彩色数字下方形成描边。
pub(super) fn spawn(
    mut commands: Commands,
    current: Res<CurrentMap>,
    sprites: Query<(Entity, &ChildOf), Added<MapSprite>>,
    monsters: Query<(&ChildOf, &Monster, &GridSize)>,
    cell: Res<CellSize>,
) {
    for (entity, parent) in &sprites {
        let Ok((floor, monster, size)) = monsters.get(parent.parent()) else {
            continue;
        };
        if floor.parent() != current.0 {
            continue;
        }
        // 精灵原点位于占用区域底边中点，战斗格从左下角算起。
        let offset = monster.battle_cell.as_vec2() - Vec2::X * (size.width as f32 * 0.5);
        let origin = offset * cell.0 + Vec2::new(INSET, -INSET);
        commands.entity(entity).with_children(|parent| {
            // 地图精灵的深度在 [0, 1) 内，描边和彩字依次叠在上方。
            for (layer, x, y, z) in [
                (DamageLayer::Outline, -1., -1., 1.),
                (DamageLayer::Outline, -1., 1., 1.),
                (DamageLayer::Outline, 1., -1., 1.),
                (DamageLayer::Outline, 1., 1., 1.),
                (DamageLayer::Number, 0., 0., 2.),
            ] {
                parent.spawn((
                    layer,
                    Text2d::default(),
                    TextFont::from_font_weight(FontWeight::BOLD),
                    TextColor(Color::BLACK),
                    Anchor::BOTTOM_LEFT,
                    Transform::from_translation((origin + Vec2::new(x, y)).extend(z)),
                ));
            }
        });
    }
}

pub(super) fn sync(
    current: Res<CurrentMap>,
    floors: Query<&Children>,
    cell: Res<CellSize>,
    hero: Single<(Ref<Health>, Ref<Attack>, Ref<Defense>, Ref<Shield>), With<Hero>>,
    monsters: Query<(&Children, Ref<Health>, Ref<Attack>, Ref<Defense>), With<Monster>>,
    sprites: Query<(Ref<MapSprite>, &Children)>,
    mut labels: Query<(
        &DamageLayer,
        &mut Text2d,
        &mut TextFont,
        &mut TextColor,
        &mut Transform,
    )>,
) {
    let Ok(objects) = floors.get(current.0) else {
        return;
    };
    let (hp, atk, def, shield) = hero.into_inner();
    let changed = hp.is_changed() || atk.is_changed() || def.is_changed() || shield.is_changed();
    let hero = Combatant {
        health: *hp,
        attack: *atk,
        defense: *def,
    };
    for (children, health, attack, defense) in monsters.iter_many(objects.iter()).flatten() {
        for (sprite, parts) in sprites.iter_many(children.iter()).flatten() {
            if !changed
                && !sprite.is_added()
                && !health.is_changed()
                && !attack.is_changed()
                && !defense.is_changed()
            {
                continue;
            }
            let monster = Combatant {
                health: *health,
                attack: *attack,
                defense: *defense,
            };
            let loss = estimate_loss(&hero, &monster, *shield);
            let color = damage_color(&loss, *hp);
            let value = loss.to_string();
            // 长数字先缩小字号，达到下限后只压缩宽度，保留笔画高度。
            let width = cell.0 - 2. * INSET;
            let size = FONT_SIZE.min(width / (value.chars().count() as f32 * 0.62));
            for part in parts.iter() {
                let Ok((layer, mut text, mut font, mut tint, mut transform)) = labels.get_mut(part)
                else {
                    continue;
                };
                if text.0 != value {
                    text.0.clone_from(&value);
                    font.font_size = FontSize::Px(size.max(MIN_FONT_SIZE));
                    transform.scale.x = (size / MIN_FONT_SIZE).min(1.);
                }
                if matches!(layer, DamageLayer::Number) {
                    tint.set_if_neq(TextColor(color));
                }
            }
        }
    }
}

fn damage_color(loss: &Loss, health: Health) -> Color {
    const RED: Color = Color::srgb_u8(255, 0, 0);
    let Loss::Finite(value) = *loss else {
        return RED;
    };
    let hp = u64::from(health.0);
    // 先排除致命伤害，再用整数比较三等分的边界，避免大额损失乘三溢出。
    if value == 0 {
        Color::srgb_u8(0, 255, 0)
    } else if value >= hp {
        RED
    } else if value * 3 < hp {
        Color::WHITE
    } else if value * 3 < hp * 2 {
        Color::srgb_u8(255, 255, 0)
    } else {
        Color::srgb_u8(255, 127, 0)
    }
}
