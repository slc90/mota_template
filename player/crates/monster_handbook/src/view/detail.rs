use super::{CYAN, GOLD, GREEN, container, stat, text};
use crate::handbook::Entry;
use bevy::prelude::*;
use mota_project::battle::Forecast;

pub(super) fn draw(
    commands: &mut Commands,
    root: Entity,
    entry: &Entry,
    portrait: Option<ImageNode>,
    prediction: Forecast,
) {
    let page = container(
        commands,
        root,
        Node {
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            padding: UiRect::axes(px(80), px(48)),
            row_gap: px(22),
            ..default()
        },
    );
    commands.spawn((ChildOf(page), text(entry.name, 46., GOLD)));
    if let Some(image) = portrait {
        commands.spawn((
            ChildOf(page),
            Pickable::IGNORE,
            Node {
                width: px(128),
                height: px(128),
                ..default()
            },
            image,
        ));
    }

    let stats = &entry.stats;
    for (left, value, right, amount, color) in [
        (
            "生命",
            stats.health.0,
            "攻击",
            stats.attack.0.to_string(),
            Color::WHITE,
        ),
        (
            "防御",
            stats.defense.0,
            "经验",
            entry.reward.experience.to_string(),
            Color::WHITE,
        ),
        (
            "金币",
            entry.reward.gold,
            "损失",
            prediction.loss.to_string(),
            GOLD,
        ),
    ] {
        let row = container(
            commands,
            page,
            Node {
                column_gap: px(92),
                ..default()
            },
        );
        stat(
            commands,
            row,
            left,
            value.to_string(),
            Color::WHITE,
            Color::WHITE,
            258.,
        );
        stat(commands, row, right, amount, color, color, 258.);
    }

    let gains = container(
        commands,
        page,
        Node {
            align_items: AlignItems::Center,
            column_gap: px(20),
            ..default()
        },
    );
    let gain = |commands: &mut Commands, label, value: Option<u64>, color| {
        stat(
            commands,
            gains,
            label,
            value.map_or_else(|| "—".into(), |n| n.to_string()),
            color,
            color,
            182.,
        );
    };
    gain(commands, "临界", prediction.critical, CYAN);
    gain(commands, "减伤", prediction.attack_saving, CYAN);
    commands.spawn((ChildOf(gains), text("防御 +1 →", 26., GREEN)));
    gain(commands, "减伤", prediction.defense_saving, GREEN);

    let notes = container(
        commands,
        page,
        Node {
            flex_direction: FlexDirection::Column,
            margin: UiRect::top(px(20)),
            width: percent(100),
            row_gap: px(22),
            ..default()
        },
    );
    commands.spawn((ChildOf(notes), text("属性", 30., GREEN)));
    let specials = entry.info.map_or(&[][..], |info| info.specials);
    if specials.is_empty() {
        commands.spawn((ChildOf(notes), text("普通", 26., Color::WHITE)));
    }
    for special in specials {
        let row = container(
            commands,
            notes,
            Node {
                column_gap: px(36),
                ..default()
            },
        );
        commands.spawn((
            ChildOf(row),
            Node {
                flex_shrink: 0.,
                ..default()
            },
            text(special.name, 26., GOLD),
        ));
        commands.spawn((ChildOf(row), text(special.effect, 26., Color::WHITE)));
    }
    if let Some(description) = entry.info.and_then(|info| info.description) {
        commands.spawn((ChildOf(notes), text(description, 26., Color::WHITE)));
    }
}
