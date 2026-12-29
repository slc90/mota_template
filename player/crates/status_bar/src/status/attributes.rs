use bevy::prelude::*;
use mota_ailments::Weakness;
use mota_attributes::*;
use mota_characters::Hero;

const VALUE: Color = Color::srgb_u8(255, 247, 221);
const WEAKENED: Color = Color::srgb_u8(255, 91, 91);

#[derive(Component, Clone, Copy)]
pub(crate) enum StatKind {
    Level,
    Health,
    Attack,
    Defense,
    Shield,
    Experience,
    Gold,
}

pub(super) fn spawn(commands: &mut Commands, bar: Entity) {
    for (kind, name) in [
        (StatKind::Level, "等级"),
        (StatKind::Health, "生命"),
        (StatKind::Attack, "攻击"),
        (StatKind::Defense, "防御"),
        (StatKind::Shield, "护盾"),
        (StatKind::Experience, "经验"),
        (StatKind::Gold, "金币"),
    ] {
        commands.spawn((
            ChildOf(bar),
            Pickable::IGNORE,
            Node {
                height: px(60),
                margin: UiRect::horizontal(px(24)),
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                ..default()
            },
            children![
                super::label(name, Color::srgb_u8(188, 207, 239)),
                (kind, super::label("", VALUE)),
            ],
        ));
    }
}

pub(crate) fn sync(
    hero: Single<
        (
            Ref<Level>,
            Ref<Health>,
            Ref<Attack>,
            Ref<Defense>,
            Ref<Shield>,
            Ref<Experience>,
            Ref<Gold>,
            Has<Weakness>,
        ),
        With<Hero>,
    >,
    mut rows: Query<(Ref<StatKind>, &mut Text, &mut TextColor)>,
) {
    let (level, health, attack, defense, shield, experience, gold, weakened) = hero.into_inner();
    for (kind, mut text, mut color) in &mut rows {
        let (value, changed) = match *kind {
            StatKind::Level => (level.0, level.is_changed()),
            StatKind::Health => (health.0, health.is_changed()),
            StatKind::Attack => (attack.0, attack.is_changed()),
            StatKind::Defense => (defense.0, defense.is_changed()),
            StatKind::Shield => (shield.0, shield.is_changed()),
            StatKind::Experience => (experience.0, experience.is_changed()),
            StatKind::Gold => (gold.0, gold.is_changed()),
        };
        if changed || kind.is_added() {
            text.set_if_neq(Text::new(value.to_string()));
        }
        // 解除衰弱也要恢复颜色，即使本帧没有属性变化。
        if matches!(*kind, StatKind::Attack | StatKind::Defense) {
            color.set_if_neq(TextColor(if weakened { WEAKENED } else { VALUE }));
        }
    }
}
