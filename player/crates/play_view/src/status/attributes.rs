use bevy::prelude::*;
use mota_project::{Hero, HeroAttributes, game::Weakness};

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

impl StatKind {
    fn value(self, hero: &HeroAttributes) -> u32 {
        match self {
            Self::Level => hero.level,
            Self::Health => hero.health,
            Self::Attack => hero.attack,
            Self::Defense => hero.defense,
            Self::Shield => hero.shield,
            Self::Experience => hero.experience,
            Self::Gold => hero.gold,
        }
    }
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
    hero: Single<(Ref<HeroAttributes>, Has<Weakness>), With<Hero>>,
    mut rows: Query<(Ref<StatKind>, &mut Text, &mut TextColor)>,
) {
    let (attributes, weakened) = hero.into_inner();
    for (kind, mut text, mut color) in &mut rows {
        if attributes.is_changed() || kind.is_added() {
            text.set_if_neq(Text::new(kind.value(&attributes).to_string()));
        }
        // 解除衰弱也要恢复颜色，即使本帧没有属性变化。
        if matches!(*kind, StatKind::Attack | StatKind::Defense) {
            color.set_if_neq(TextColor(if weakened { WEAKENED } else { VALUE }));
        }
    }
}
