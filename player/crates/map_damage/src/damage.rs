use bevy::{prelude::*, sprite::Anchor, text::FontSize};
use mota_map::GridSize;
use mota_map_index::CurrentMap;
use mota_map_render::{CellSize, MapSprite};
use mota_project::{
    Hero, Monster,
    attributes::{Attack, Defense, Health, Shield},
    battle::{Combatant, Loss, forecast},
};

const FONT_SIZE: f32 = 18.;
const INFINITY_SIZE: f32 = 34.;
const ROW_SPACING: f32 = 22.;
const INSET: f32 = 3.;

#[derive(Clone, Copy)]
enum Label {
    Damage,
    Critical,
}

#[derive(Component)]
pub(super) struct DamageLayer {
    label: Label,
    outline: bool,
}

// 文字跟随精灵一起显示和移除。四个方向的黑字叠在彩色数字下方形成描边。
pub(super) fn spawn(
    mut commands: Commands,
    screen: Res<player_lifecycle::Screen>,
    current: Res<CurrentMap>,
    sprites: Query<(Entity, &ChildOf), Added<MapSprite>>,
    monsters: Query<(&ChildOf, &Monster, &GridSize)>,
    cell: Res<CellSize>,
) {
    for (entity, parent) in &sprites {
        let Ok((floor, monster, size)) = monsters.get(parent.parent()) else {
            continue;
        };
        if floor.parent() != screen.displayed_map(current.0) {
            continue;
        }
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
                    parent.spawn((
                        DamageLayer { label, outline },
                        Text2d::default(),
                        TextFont::from_font_weight(FontWeight::BOLD),
                        TextColor(Color::BLACK),
                        Anchor::CENTER_LEFT,
                        Transform::from_translation((origin + Vec2::new(x, dy)).extend(z)),
                    ));
                }
            }
        });
    }
}

pub(super) fn sync(
    screen: Res<player_lifecycle::Screen>,
    current: Res<CurrentMap>,
    floors: Query<&Children>,
    cell: Res<CellSize>,
    hero: Single<(Ref<Health>, Ref<Attack>, Ref<Defense>, Ref<Shield>), With<Hero>>,
    monsters: Query<(&Children, Ref<Health>, Ref<Attack>, Ref<Defense>), With<Monster>>,
    sprites: Query<(Ref<MapSprite>, &Children)>,
    mut labels: Query<(&DamageLayer, &mut Text2d, &mut TextFont, &mut TextColor)>,
) {
    let Ok(objects) = floors.get(screen.displayed_map(current.0)) else {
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
            let prediction = forecast(&hero, &monster, *shield);
            let damage_color = damage_color(&prediction.loss, *hp);
            // 六位数的限制只影响地图文字，配色仍按实际损失计算。
            let (damage, damage_size) = match prediction.loss {
                Loss::Infinite | Loss::Finite(1_000_000..) => {
                    (Loss::Infinite.to_string(), INFINITY_SIZE)
                }
                loss => (loss.to_string(), FONT_SIZE),
            };
            let critical = prediction
                .critical
                .map(|n| n.to_string())
                .unwrap_or_default();
            let width = cell.0 - 2. * INSET;
            for part in parts.iter() {
                let Ok((layer, mut text, mut font, mut tint)) = labels.get_mut(part) else {
                    continue;
                };
                let (value, color, size) = match layer.label {
                    Label::Damage => (&damage, damage_color, damage_size),
                    Label::Critical => (&critical, Color::srgb_u8(0, 255, 255), FONT_SIZE),
                };
                if text.0 != *value {
                    text.0.clone_from(value);
                    let digits = value.chars().count().max(1) as f32;
                    font.font_size = FontSize::Px(size.min(width / (digits * 0.62)));
                }
                if !layer.outline {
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
