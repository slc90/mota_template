mod detail;
mod list;

use crate::handbook::Handbook;
use bevy::{prelude::*, text::FontSize};
use bevy_widgetry::theme::WidgetryTheme;
use mota_attributes::Health;
use mota_battle::{Battle, HeroStats};
use mota_characters::Hero;
use mota_map_render::MapSprite;
use mota_monsters::special::Stat;
use player_lifecycle::{GameMenuChoice, Screen};

const GOLD: Color = Color::srgb_u8(255, 239, 136);
const GREEN: Color = Color::srgb_u8(128, 255, 128);
const CYAN: Color = Color::srgb_u8(128, 255, 255);

/// 菜单右栏只记录首个可见条目，进入详情时保留滚动位置。
#[derive(Component, Default)]
pub struct HandbookPanel {
    first: usize,
}

/// 菜单暂停地图活动，打开菜单和切换条目时从实体重新读取当前数据。
pub fn show(
    mut commands: Commands,
    screen: Res<Screen>,
    theme: Res<WidgetryTheme>,
    mut panel: Query<(Entity, &mut HandbookPanel), Without<Hero>>,
    handbook: Handbook,
    hero: Query<EntityRef, With<Hero>>,
    children: Query<&Children>,
    sprites: Query<&Sprite, With<MapSprite>>,
) -> Result {
    if !screen.is_changed() && !theme.is_changed() {
        return Ok(());
    }
    let Ok((root, mut panel)) = panel.single_mut() else {
        return Ok(());
    };
    let selected = match *screen {
        Screen::GameMenu(Some(GameMenuChoice::MonsterHandbook)) => None,
        Screen::MonsterHandbook(index) | Screen::MonsterDetail(index) => Some(index),
        _ => return Ok(()),
    };
    commands.entity(root).despawn_children();
    let mut entries = handbook.entries();
    let hero = HeroStats::read(hero.single()?);
    for entry in &mut entries {
        entry.reward = hero.reward(&entry.reward);
    }
    // 只借用本层精灵的纹理和图集帧，手册不推进动画。
    let portrait = |entity| {
        let list = children.get(entity).ok()?;
        let sprite = sprites.iter_many(list.iter()).flatten().next()?;
        Some(ImageNode {
            image: sprite.image.clone(),
            texture_atlas: sprite.texture_atlas.clone(),
            ..default()
        })
    };
    if let Screen::MonsterDetail(index) = *screen {
        if let Some(entry) = entries.get(index) {
            let battle = Battle::new(hero, entry.stats, entry.info);
            let prediction = battle.forecast();
            detail::draw(
                &mut commands,
                root,
                entry,
                portrait(entry.entity),
                prediction,
                battle.stats_now(),
            );
        }
        return Ok(());
    }
    let body = container(
        &mut commands,
        root,
        Node {
            flex_direction: FlexDirection::Column,
            padding: UiRect::axes(px(24), px(30)),
            ..default()
        },
    );
    if entries.is_empty() {
        commands.spawn((
            ChildOf(body),
            text(
                "本层没有怪物",
                26.,
                theme.list_view.container.normal.foreground,
            ),
        ));
        return Ok(());
    }

    // 选中项越过窗口边缘时，只滚动到刚好能看见它的位置。
    let index = selected.unwrap_or_default();
    panel.first = panel
        .first
        .clamp(index.saturating_sub(list::ROWS - 1), index);
    for (i, entry) in entries
        .iter()
        .enumerate()
        .skip(panel.first)
        .take(list::ROWS)
    {
        let battle = Battle::new(hero, entry.stats, entry.info);
        let background = if selected == Some(i) {
            theme.list_view.item.selected.background
        } else {
            Color::NONE
        };
        list::row(
            &mut commands,
            body,
            entry,
            portrait(entry.entity),
            battle.loss(),
            Health(hero.health),
            battle.stats_now(),
            i,
            background,
        );
    }
    Ok(())
}

fn container(commands: &mut Commands, parent: Entity, node: Node) -> Entity {
    commands
        .spawn((ChildOf(parent), Pickable::IGNORE, node))
        .id()
}

fn text(value: impl Into<String>, size: f32, color: Color) -> impl Bundle {
    (
        Pickable::IGNORE,
        Text::new(value.into()),
        TextFont {
            font_size: FontSize::Px(size),
            ..default()
        },
        TextColor(color),
    )
}

// 单次战斗的预计损失可能有二十位，数字较长时在原栏内缩小显示。
fn stat(
    commands: &mut Commands,
    parent: Entity,
    label: &str,
    value: String,
    tint: Color,
    color: Color,
    width: f32,
) {
    let row = container(
        commands,
        parent,
        Node {
            width: px(width),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::SpaceBetween,
            ..default()
        },
    );
    let size = 28_f32.min((width - 66.) / (value.chars().count() as f32 * 0.62));
    commands.spawn((ChildOf(row), text(label, 26., tint)));
    commands.spawn((
        ChildOf(row),
        Node {
            width: px(width - 66.),
            ..default()
        },
        TextLayout::justify(Justify::Center),
        text(value, size, color),
    ));
}

impl crate::handbook::Entry<'_> {
    fn value(&self, stat: Stat, value: impl ToString) -> String {
        if self.info.is_some_and(|i| i.masks(stat)) {
            "???".into()
        } else {
            value.to_string()
        }
    }
}
