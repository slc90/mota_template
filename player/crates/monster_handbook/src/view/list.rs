use super::{GOLD, container, text};
use crate::handbook::Entry;
use bevy::prelude::*;

pub(super) const ROWS: usize = 9;

pub(super) fn row(
    commands: &mut Commands,
    body: Entity,
    entry: &Entry,
    icon: Option<ImageNode>,
    focused: bool,
    background: Color,
) {
    let row = container(
        commands,
        body,
        Node {
            height: px(104),
            border: UiRect::left(px(4)),
            flex_shrink: 0.,
            padding: UiRect::horizontal(px(14)),
            align_items: AlignItems::Center,
            ..default()
        },
    );
    commands.entity(row).insert((
        BackgroundColor(background),
        BorderColor::all(if focused { GOLD } else { Color::NONE }),
    ));
    let portrait = container(
        commands,
        row,
        Node {
            width: px(56),
            height: px(56),
            ..default()
        },
    );
    if let Some(image) = icon {
        commands.entity(portrait).insert(image);
    }

    let identity = container(
        commands,
        row,
        Node {
            flex_grow: 1.,
            align_items: AlignItems::Center,
            flex_direction: FlexDirection::Column,
            row_gap: px(10),
            ..default()
        },
    );
    let size = 26_f32.min(280. / entry.name.chars().count() as f32);
    commands.spawn((ChildOf(identity), text(entry.name, size, Color::WHITE)));
    let specials = entry.info.map_or(&[][..], |info| info.specials);
    if specials.is_empty() {
        return;
    }
    let summary = specials
        .iter()
        .map(|s| s.name())
        .collect::<Vec<_>>()
        .join("  ");
    let size = 23_f32.min(280. / summary.chars().count() as f32);
    commands.spawn((ChildOf(identity), text(summary, size, GOLD)));
}
