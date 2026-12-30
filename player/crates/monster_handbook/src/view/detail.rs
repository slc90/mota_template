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

    for (left, value, right, amount, color) in [
        (
            "生命",
            entry.value(Stat::Health, stats.health.0),
            "攻击",
            entry.value(Stat::Attack, stats.attack.0),
            Color::WHITE,
        ),
        (
            "防御",
            entry.value(Stat::Defense, stats.defense.0),
            "经验",
            entry.value(Stat::Experience, entry.reward.experience),
            Color::WHITE,
        ),
        (
            "金币",
            entry.value(Stat::Gold, entry.reward.gold),
            "损失",
            entry.value(Stat::Loss, prediction.loss),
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
        stat(commands, row, left, value, Color::WHITE, Color::WHITE, 258.);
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
    let gain = |commands: &mut Commands, label, field, value: Option<u64>, color| {
        stat(
            commands,
            gains,
            label,
            entry.value(field, value.map_or_else(|| "—".into(), |n| n.to_string())),
            color,
            color,
            182.,
        );
    };
    gain(commands, "临界", Stat::Critical, prediction.critical, CYAN);
    gain(
        commands,
        "减伤",
        Stat::AttackSaving,
        prediction.attack_saving,
        CYAN,
    );
    commands.spawn((ChildOf(gains), text("防御 +1 →", 26., GREEN)));
    gain(
        commands,
        "减伤",
        Stat::DefenseSaving,
        prediction.defense_saving,
        GREEN,
    );

    let info = entry.info.copied().unwrap_or_default();
    let specials = info.specials;
    // 属性多时分栏，避免说明超出详情页。
    let columns = if specials.len() > 8 { 2 } else { 1 };
    let rows = specials.len().div_ceil(columns);
    let gap = if rows > 5 { 4. } else { 22. };
    let notes = container(
        commands,
        page,
        Node {
            flex_direction: FlexDirection::Column,
            margin: UiRect::top(px(20)),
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
                26.
            } else {
                20_f32.min(490. / effect.chars().count() as f32)
            };
            let row = container(
                commands,
                line,
                Node {
                    width: percent(100. / columns as f32),
                    align_items: AlignItems::Center,
                    column_gap: px(if columns == 1 { 36. } else { 10. }),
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
