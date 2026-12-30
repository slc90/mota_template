use super::{CYAN, GOLD, GREEN, container, stat, text};
use crate::handbook::Entry;
use bevy::prelude::*;
use mota_battle::Forecast;
use mota_monsters::special::Stat;

pub(super) fn draw(
    commands: &mut Commands,
    root: Entity,
    entry: &Entry,
    portrait: Option<ImageNode>,
    prediction: Forecast,
    stats: mota_battle::Combatant,
) {
    let page = container(
        commands,
        root,
        Node {
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            width: px(0),
            flex_grow: 1.,
            padding: UiRect::axes(px(30), px(28)),
            row_gap: px(16),
            ..default()
        },
    );
    commands.spawn((ChildOf(page), text(entry.name, 36., GOLD)));
    if let Some(image) = portrait {
        commands.spawn((
            ChildOf(page),
            Pickable::IGNORE,
            Node {
                width: px(100),
                height: px(100),
                ..default()
            },
            image,
        ));
    }

    let gain = |field, value: Option<i128>| {
        entry.value(field, value.map_or_else(|| "—".into(), |n| n.to_string()))
    };
    for (left, value, left_color, right, amount, right_color) in [
        (
            "生命",
            entry.value(Stat::Health, stats.health.0),
            Color::WHITE,
            "攻击",
            entry.value(Stat::Attack, stats.attack.0),
            Color::WHITE,
        ),
        (
            "防御",
            entry.value(Stat::Defense, stats.defense.0),
            Color::WHITE,
            "经验",
            entry.value(Stat::Experience, entry.reward.experience),
            Color::WHITE,
        ),
        (
            "金币",
            entry.value(Stat::Gold, entry.reward.gold),
            Color::WHITE,
            "损失",
            entry.value(Stat::Loss, prediction.loss),
            GOLD,
        ),
        (
            "临界",
            gain(Stat::Critical, prediction.critical.map(i128::from)),
            CYAN,
            "减伤",
            gain(Stat::AttackSaving, prediction.attack_saving),
            CYAN,
        ),
        (
            "+1防",
            String::new(),
            GREEN,
            "减伤",
            gain(Stat::DefenseSaving, prediction.defense_saving),
            GREEN,
        ),
    ] {
        let row = container(
            commands,
            page,
            Node {
                column_gap: px(40),
                ..default()
            },
        );
        stat(commands, row, left, value, left_color);
        stat(commands, row, right, amount, right_color);
    }

    let info = entry.info.copied().unwrap_or_default();
    let specials = info.specials;
    // 属性多时分栏，避免说明超出详情区。
    let columns = if specials.len() > 8 { 2 } else { 1 };
    let rows = specials.len().div_ceil(columns);
    let gap = if rows > 5 { 4. } else { 22. };
    let notes = container(
        commands,
        page,
        Node {
            flex_direction: FlexDirection::Column,
            margin: UiRect::top(px(10)),
            width: percent(100),
            row_gap: px(gap),
            ..default()
        },
    );
    commands.spawn((ChildOf(notes), text("属性", 30., GREEN)));
    if specials.is_empty() {
        commands.spawn((ChildOf(notes), text("普通", 26., Color::WHITE)));
    }
    for group in specials.chunks(columns) {
        let line = container(
            commands,
            notes,
            Node {
                width: percent(100),
                ..default()
            },
        );
        for special in group {
            let effect = special.effect(&info);
            let size = if columns == 1 {
                23.
            } else {
                20_f32.min(230. / effect.chars().count() as f32)
            };
            let row = container(
                commands,
                line,
                Node {
                    width: percent(100. / columns as f32),
                    align_items: AlignItems::Center,
                    column_gap: px(if columns == 1 { 18. } else { 10. }),
                    ..default()
                },
            );
            commands.spawn((
                ChildOf(row),
                Node {
                    flex_shrink: 0.,
                    ..default()
                },
                text(special.name(), size, GOLD),
            ));
            commands.spawn((ChildOf(row), text(effect, size, Color::WHITE)));
        }
    }
    if let Some(description) = info.description {
        commands.spawn((ChildOf(notes), text(description, 26., Color::WHITE)));
    }
}
