use bevy::prelude::*;
use mota_ailments::Poison;
use mota_ailments::Weakness;
use mota_characters::Hero;

#[derive(Component)]
pub(crate) enum AilmentRow {
    Poison,
    Weakness,
}

pub(super) fn spawn(commands: &mut Commands, bar: Entity) {
    let bottom = commands
        .spawn((
            ChildOf(bar),
            Pickable::IGNORE,
            Node {
                flex_direction: FlexDirection::Column,
                margin: UiRect {
                    top: Val::Auto,
                    bottom: px(24),
                    left: px(24),
                    right: px(24),
                },
                row_gap: px(12),
                ..default()
            },
        ))
        .id();
    for (row, color) in [
        (AilmentRow::Poison, Color::srgb_u8(156, 226, 131)),
        (AilmentRow::Weakness, Color::srgb_u8(255, 154, 126)),
    ] {
        commands.spawn((
            ChildOf(bottom),
            row,
            super::label("", color),
            Node {
                display: Display::None,
                ..default()
            },
        ));
    }
}

pub(crate) fn sync(
    hero: Single<(Option<Ref<Poison>>, Option<Ref<Weakness>>), With<Hero>>,
    mut rows: Query<(&AilmentRow, &mut Node, &mut Text)>,
) {
    let (poison, weakness) = hero.into_inner();
    for (row, mut node, mut text) in &mut rows {
        let effect = match row {
            AilmentRow::Poison => poison.as_ref().map(|p| ("中毒", p.0, p.is_changed())),
            AilmentRow::Weakness => weakness.as_ref().map(|w| ("衰弱", w.0, w.is_changed())),
        };
        if let Some((name, stacks, changed)) = effect {
            if changed || node.display == Display::None {
                text.set_if_neq(Text::new(format!("{name}  {stacks} 层")));
                node.display = Display::Flex;
            }
        } else if node.display != Display::None {
            node.display = Display::None;
        }
    }
}
