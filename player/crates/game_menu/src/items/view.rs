use super::{categories, entries};
use crate::list::{column, label, row};
use crate::view::FOCUS_COLOR;
use bevy::prelude::*;
use bevy_widgetry::theme::WidgetryTheme;
use mota_characters::Hero;
use mota_image::ImageInfo;
use mota_image::items::TELEPORTER;
use mota_image::items::YELLOW_KEY;
use mota_inventory::Inventory;
use mota_inventory::Possession;
use player_lifecycle::{ItemFocus, ItemSelection, Screen};

struct Item {
    name: &'static str,
    image: Option<ImageInfo>,
    count: u32,
    description: &'static str,
}

impl Item {
    fn new(item: Possession) -> Self {
        match item {
            Possession::Tool(kind, count) => Self {
                name: kind.image().name,
                image: Some(kind.image()),
                count,
                description: kind.description(),
            },
            Possession::Gear(item, count) => Self {
                name: item.image().name,
                image: Some(item.image()),
                count,
                description: item.slot().name(),
            },
            Possession::Remedy(kind, count) => Self {
                name: kind.image().name,
                image: Some(kind.image()),
                count,
                description: kind.description(),
            },
            Possession::Teleporter(count) => Self {
                name: TELEPORTER.name,
                image: Some(TELEPORTER),
                count,
                description: "在本局去过的楼层之间传送。",
            },
            Possession::Treasure(kind, count) => Self {
                name: kind.image().name,
                image: Some(kind.image()),
                count,
                description: kind.description(),
            },
            Possession::YellowKeys(count) => Self {
                name: YELLOW_KEY.name,
                image: Some(YELLOW_KEY),
                count,
                description: "每打开一扇黄门，消耗一把黄钥匙。",
            },
            Possession::Story(item) => {
                let info = item.info();
                Self {
                    name: info.name,
                    image: info.image,
                    count: 1,
                    description: info.description,
                }
            }
        }
    }
}

pub(crate) fn show(
    mut commands: Commands,
    screen: Res<Screen>,
    theme: Res<WidgetryTheme>,
    panel: Query<Entity, With<crate::view::RightPanel>>,
    hero: Query<EntityRef, With<Hero>>,
    images: Res<AssetServer>,
    preview: Option<Res<super::Preview>>,
) -> Result {
    let Screen::Items(ItemSelection {
        focus,
        category,
        index,
    }) = *screen
    else {
        return Ok(());
    };
    let hero = hero.single()?;
    let bag = hero.components::<Ref<Inventory>>();
    if !screen.is_changed() && !theme.is_changed() && !bag.is_changed() {
        return Ok(());
    }
    let root = panel.single()?;
    commands.entity(root).despawn_children();
    let list = &theme.list_view;
    let normal = list.container.normal;

    let Some(group) = categories(&bag).nth(category) else {
        commands.spawn((
            ChildOf(root),
            Node {
                margin: UiRect::all(px(24)),
                ..default()
            },
            label("暂无物品", 26., normal.foreground),
        ));
        return Ok(());
    };
    let tabs = commands
        .spawn((
            ChildOf(root),
            Node {
                height: px(72),
                align_items: AlignItems::Center,
                border: UiRect::bottom(px(2)),
                ..default()
            },
            BorderColor::all(normal.border),
        ))
        .id();
    for kind in categories(&bag) {
        let selected = kind == group;
        let style = if selected {
            list.item.selected
        } else {
            list.item.normal
        };
        let focused = selected && focus == ItemFocus::List;
        let tab = commands
            .spawn((
                ChildOf(tabs),
                Node {
                    height: percent(100),
                    padding: UiRect::horizontal(px(24)),
                    align_items: AlignItems::Center,
                    border: UiRect::bottom(px(3)),
                    ..default()
                },
                BackgroundColor(style.background),
                BorderColor::all(if focused {
                    FOCUS_COLOR
                } else if selected {
                    style.foreground
                } else {
                    Color::NONE
                }),
            ))
            .id();
        commands.spawn((
            ChildOf(tab),
            label(
                kind.title(),
                23.,
                if focused {
                    FOCUS_COLOR
                } else {
                    style.foreground
                },
            ),
        ));
    }
    let body = commands
        .spawn((
            ChildOf(root),
            Node {
                flex_grow: 1.,
                flex_basis: px(0),
                ..default()
            },
        ))
        .id();
    let active = focus == ItemFocus::List;
    const PAGE: usize = 9;
    let count = entries(&bag, group).count();
    let title = if count > PAGE {
        format!("物品  {}/{}", index / PAGE + 1, count.div_ceil(PAGE))
    } else {
        "物品".to_owned()
    };
    let middle = column(&mut commands, body, 394., &title, &theme);
    let right = column(&mut commands, body, 0., "物品详情", &theme);

    let first = index / PAGE * PAGE;
    for (i, entry) in entries(&bag, group).enumerate().skip(first).take(PAGE) {
        let item = Item::new(entry);
        let style = if i == index {
            list.item.selected
        } else {
            list.item.normal
        };
        let line = row(&mut commands, middle, style.background);
        if i == index && active {
            commands.entity(line).insert(BorderColor::all(FOCUS_COLOR));
        }
        // 没有独立图标的剧情物品也保留图标列，让名称对齐。
        let mut icon = commands.spawn((
            ChildOf(line),
            Node {
                width: px(44),
                height: px(44),
                ..default()
            },
        ));
        if let Some(info) = item.image {
            let handle = info.load(&images);
            icon.insert(ImageNode::new(handle));
        }
        commands.spawn((
            ChildOf(line),
            Node {
                flex_grow: 1.,
                ..default()
            },
            label(item.name, 25., style.foreground),
        ));
        if item.count > 1 {
            commands.spawn((
                ChildOf(line),
                label(format!("× {}", item.count), 23., style.foreground),
            ));
        }
        if i == index {
            let reason = match entry {
                Possession::Remedy(kind, _)
                    if mota_inventory::Treatment::prepare(hero, kind).is_none() =>
                {
                    Some("当前没有对应的异常状态")
                }
                _ => preview
                    .as_ref()
                    .and_then(|p| p.action.as_ref().err().copied()),
            };
            detail(&mut commands, right, &item, normal.foreground, reason);
        }
    }
    Ok(())
}

fn detail(
    commands: &mut Commands,
    parent: Entity,
    item: &Item,
    color: Color,
    reason: Option<&str>,
) {
    let body = commands
        .spawn((
            ChildOf(parent),
            Node {
                flex_direction: FlexDirection::Column,
                padding: UiRect::all(px(32)),
                row_gap: px(22),
                ..default()
            },
        ))
        .id();
    commands.spawn((ChildOf(body), label(item.name, 32., FOCUS_COLOR)));
    commands.spawn((ChildOf(body), label(item.description, 23., color)));
    if let Some(reason) = reason {
        commands.spawn((
            ChildOf(body),
            label(reason, 22., Color::srgb_u8(255, 102, 102)),
        ));
    }
}
