use crate::handbook::{Entry, Handbook};
use bevy::{prelude::*, text::FontSize};
use bevy_widgetry::theme::WidgetryTheme;
use mota_map_render::MapSprite;
use mota_project::{
    Hero,
    attributes::{Attack, Defense, Health, Shield},
    battle::{Combatant, Loss, estimate_loss},
};
use player_lifecycle::{GameMenuChoice, Screen};

const PAGE_SIZE: usize = 5;

/// 游戏内菜单为手册预留的右栏。
#[derive(Component)]
pub struct HandbookPanel;

/// 菜单暂停地图活动，打开菜单和切换条目时从实体重新读取当前数据。
pub fn show(
    mut commands: Commands,
    screen: Res<Screen>,
    theme: Res<WidgetryTheme>,
    panel: Query<Entity, With<HandbookPanel>>,
    handbook: Handbook,
    hero: Query<(&Health, &Attack, &Defense, &Shield), With<Hero>>,
    children: Query<&Children>,
    sprites: Query<&Sprite, With<MapSprite>>,
) -> Result {
    if !screen.is_changed() && !theme.is_changed() {
        return Ok(());
    }
    let Ok(panel) = panel.single() else {
        return Ok(());
    };
    let selected = match *screen {
        Screen::GameMenu(Some(GameMenuChoice::MonsterHandbook)) => None,
        Screen::MonsterHandbook(index) => Some(index),
        _ => return Ok(()),
    };
    commands.entity(panel).despawn_children();
    let (&health, &attack, &defense, &shield) = hero.single()?;
    let hero = Combatant {
        health,
        attack,
        defense,
    };
    let (floor, entries) = handbook.entries();
    let total: usize = entries.iter().map(|entry| entry.count).sum();
    let page = selected.unwrap_or_default() / PAGE_SIZE;
    let pages = entries.len().div_ceil(PAGE_SIZE);
    let colors = &theme.list_view;
    let ink = colors.container.normal.foreground;
    let muted = ink.with_alpha(0.75);
    let line = ink.with_alpha(0.18);
    let body = commands
        .spawn((
            ChildOf(panel),
            Pickable::IGNORE,
            Node {
                flex_direction: FlexDirection::Column,
                padding: UiRect::axes(px(28), px(18)),
                height: percent(100),
                ..default()
            },
        ))
        .id();

    let header = band(&mut commands, body, 76., line);
    label(&mut commands, header, floor, 30., ink);
    let count = if pages > 1 {
        format!("共 {total} 只      第 {} / {pages} 页", page + 1)
    } else {
        format!("共 {total} 只")
    };
    label(&mut commands, header, &count, 21., muted);

    if entries.is_empty() {
        let empty = band(&mut commands, body, 100., Color::NONE);
        label(&mut commands, empty, "本层没有怪物", 24., ink);
    } else {
        let heading = band(&mut commands, body, 60., line);
        columns(
            &mut commands,
            heading,
            ["怪物", "数量", "生命", "攻击", "防御", "预计损失"],
            19.,
            muted,
        );
    }

    let start = page * PAGE_SIZE;
    for (i, entry) in entries.iter().enumerate().skip(start).take(PAGE_SIZE) {
        let row = band(&mut commands, body, 92., line);
        let color = if Some(i) == selected {
            commands
                .entity(row)
                .insert(BackgroundColor(colors.item.selected.background));
            colors.item.selected.foreground
        } else {
            ink
        };
        // 只借用本层精灵的纹理和图集帧，手册不推进动画。
        let icon = children
            .get(entry.entity)
            .ok()
            .and_then(|list| sprites.iter_many(list.iter()).flatten().next());
        let loss = estimate_loss(&hero, &entry.stats, shield);
        monster_row(&mut commands, row, entry, icon, loss, color);
    }
    if let Some(index) = selected
        && let Some(entry) = entries.get(index)
    {
        details(&mut commands, body, entry, ink);
    }

    let hint = match selected {
        _ if entries.is_empty() => "Esc / X 返回游戏",
        None => "Enter 查看详情        Esc / X 返回游戏",
        Some(_) => "↑ ↓ 切换怪物        Enter 返回左栏        Esc / X 返回游戏",
    };
    commands.spawn((
        ChildOf(body),
        Pickable::IGNORE,
        Node {
            margin: UiRect::top(Val::Auto),
            padding: UiRect::top(px(18)),
            border: UiRect::top(px(1)),
            ..default()
        },
        BorderColor::all(line),
        text(hint, 19., muted),
    ));
    Ok(())
}

fn band(commands: &mut Commands, parent: Entity, height: f32, line: Color) -> Entity {
    commands
        .spawn((
            ChildOf(parent),
            Pickable::IGNORE,
            Node {
                height: px(height),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::SpaceBetween,
                border: UiRect::bottom(px(1)),
                ..default()
            },
            BorderColor::all(line),
        ))
        .id()
}

fn monster_row(
    commands: &mut Commands,
    row: Entity,
    entry: &Entry,
    icon: Option<&Sprite>,
    loss: Loss,
    color: Color,
) {
    if let Some(sprite) = icon {
        commands.spawn((
            ChildOf(row),
            Pickable::IGNORE,
            Node {
                position_type: PositionType::Absolute,
                left: px(12),
                width: px(64),
                height: px(64),
                ..default()
            },
            ImageNode {
                image: sprite.image.clone(),
                texture_atlas: sprite.texture_atlas.clone(),
                ..default()
            },
        ));
    }
    let stats = &entry.stats;
    let loss = match loss {
        Loss::Finite(value) => value.to_string(),
        Loss::Infinite => "∞".to_owned(),
    };
    columns(
        commands,
        row,
        [
            entry.name,
            &entry.count.to_string(),
            &stats.health.0.to_string(),
            &stats.attack.0.to_string(),
            &stats.defense.0.to_string(),
            &loss,
        ],
        23.,
        color,
    );
}

fn columns(commands: &mut Commands, row: Entity, values: [&str; 6], size: f32, color: Color) {
    for (i, (value, width)) in values
        .into_iter()
        .zip([240., 76., 126., 126., 126., 190.])
        .enumerate()
    {
        let name = i == 0;
        // 为较大的属性和超过勇士生命的损失预留完整的数字宽度。
        let size = if name || !value.is_ascii() {
            size
        } else {
            size.min((width - 12.) / (value.len() as f32 * 0.65))
        };
        commands.spawn((
            ChildOf(row),
            Pickable::IGNORE,
            Node {
                width: px(width),
                padding: if name {
                    UiRect::left(px(88))
                } else {
                    UiRect::right(px(10))
                },
                ..default()
            },
            text(value, size, color),
            TextLayout::justify(if name { Justify::Left } else { Justify::Right }),
        ));
    }
}

fn details(commands: &mut Commands, body: Entity, entry: &Entry, ink: Color) {
    let header = band(commands, body, 86., Color::NONE);
    label(commands, header, entry.name, 26., ink);
    let reward = entry.reward;
    label(
        commands,
        header,
        &format!(
            "击败奖励    金币 {}    经验 {}",
            reward.gold, reward.experience
        ),
        21.,
        ink,
    );
    if let Some(info) = entry.info {
        let notes = commands
            .spawn((
                ChildOf(body),
                Pickable::IGNORE,
                Node {
                    flex_direction: FlexDirection::Column,
                    row_gap: px(12),
                    ..default()
                },
            ))
            .id();
        for special in info.specials {
            label(
                commands,
                notes,
                &format!("{}    {}", special.name, special.effect),
                21.,
                ink,
            );
        }
        if let Some(description) = info.description {
            label(commands, notes, description, 21., ink);
        }
    }
}

fn label(commands: &mut Commands, parent: Entity, value: &str, size: f32, color: Color) {
    commands.spawn((ChildOf(parent), Pickable::IGNORE, text(value, size, color)));
}

fn text(value: &str, size: f32, color: Color) -> impl Bundle {
    (
        Text::new(value),
        TextFont {
            font_size: FontSize::Px(size),
            ..default()
        },
        TextColor(color),
    )
}
