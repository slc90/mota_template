use super::{CYAN, GOLD, GREEN, container, stat, text};
use crate::handbook::Entry;
use bevy::prelude::*;
use mota_attributes::Health;
use mota_battle::Loss;
use mota_monsters::special::Stat;

pub(super) const ROWS: usize = 7;
const DANGER: Color = Color::srgb_u8(255, 128, 128);
const LETHAL: Color = Color::srgb_u8(192, 192, 192);

pub(super) fn row(
    commands: &mut Commands,
    body: Entity,
    entry: &Entry,
    icon: Option<ImageNode>,
    loss: Loss,
    health: Health,
    stats: mota_battle::Combatant,
    index: usize,
    background: Color,
) {
    let row = container(
        commands,
        body,
        Node {
            height: px(128),
            flex_shrink: 0.,
            padding: UiRect::horizontal(px(10)),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::SpaceBetween,
            ..default()
        },
    );
    commands.entity(row).insert(BackgroundColor(background));
    let portrait = container(
        commands,
        row,
        Node {
            width: px(64),
            height: px(64),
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
            width: px(182),
            align_items: AlignItems::Center,
            flex_direction: FlexDirection::Column,
            row_gap: px(10),
            ..default()
        },
    );
    let size = 26_f32.min(182. / entry.name.chars().count() as f32);
    commands.spawn((ChildOf(identity), text(entry.name, size, Color::WHITE)));
    let specials = entry.info.map_or(&[][..], |info| info.specials);
    let (summary, color) = match specials {
        [] => ("普通".to_owned(), Color::WHITE),
        [one] => (one.name().to_owned(), GOLD),
        [one, two] => (format!("{}  {}", one.name(), two.name()), GOLD),
        [_, _, _] | [_, _, _, _] => (
            specials
                .iter()
                .map(|s| s.name())
                .collect::<Vec<_>>()
                .join(" "),
            GOLD,
        ),
        _ => ("详细…".to_owned(), GOLD),
    };
    let size = 23_f32.min(182. / summary.chars().count() as f32);
    commands.spawn((ChildOf(identity), text(summary, size, color)));

    let tint = if index.is_multiple_of(2) { GREEN } else { CYAN };
    let damage = if entry.info.is_some_and(|i| i.masks(Stat::Loss)) {
        tint
    } else {
        match loss {
            Loss::Finite(0) => Color::WHITE,
            Loss::Finite(value) if value < u64::from(health.0) => DANGER,
            _ => LETHAL,
        }
    };

    for (top, value, bottom, amount, color) in [
        (
            "生命",
            entry.value(Stat::Health, stats.health.0),
            "金币",
            entry.value(Stat::Gold, entry.reward.gold),
            tint,
        ),
        (
            "攻击",
            entry.value(Stat::Attack, stats.attack.0),
            "经验",
            entry.value(Stat::Experience, entry.reward.experience),
            tint,
        ),
        (
            "防御",
            entry.value(Stat::Defense, stats.defense.0),
            "伤害",
            entry.value(Stat::Loss, loss),
            damage,
        ),
    ] {
        let pair = container(
            commands,
            row,
            Node {
                flex_direction: FlexDirection::Column,
                row_gap: px(18),
                ..default()
            },
        );
        stat(commands, pair, top, value, tint, tint, 188.);
        stat(commands, pair, bottom, amount, tint, color, 188.);
    }
}
