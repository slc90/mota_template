use super::{categories, entries};
use crate::view::FOCUS_COLOR;
use bevy::{prelude::*, text::FontSize};
use bevy_widgetry::theme::WidgetryTheme;
use mota_characters::Hero;
use mota_image::items::DETECTOR;
use mota_image::items::HOLY_CROSS;
use mota_image::items::TELEPORTER;
use mota_image::items::YELLOW_KEY;
use mota_image::{ImageInfo, LoadedImages};
use mota_inventory::Inventory;
use mota_inventory::Possession;
use player_lifecycle::{ItemFocus, ItemSelection, Screen};

struct Item {
    name: &'static str,
    image: Option<ImageInfo>,
    count: u32,
    description: &'static str,
    usage: &'static str,
}

impl Item {
    fn new(item: Possession, hero: EntityRef) -> Self {
        match item {
            Possession::Gear(item, count) => Self {
                name: item.image().name,
                image: Some(item.image()),
                count,
                description: item.slot().name(),
                usage: "在「装备」菜单中穿戴",
            },
            Possession::Remedy(kind, count) => Self {
                name: kind.image().name,
                image: Some(kind.image()),
                count,
                description: kind.description(),
                usage: if mota_inventory::Treatment::prepare(hero, kind).is_some() {
                    "使用时消耗一份"
                } else {
                    "当前没有对应的异常状态"
                },
            },
            Possession::Teleporter => Self {
                name: TELEPORTER.name,
                image: Some(TELEPORTER),
                count: 1,
                description: "在本局去过的楼层之间传送。",
                usage: "使用时选择楼层",
            },
            Possession::Detector => Self {
                name: DETECTOR.name,
                image: Some(DETECTOR),
                count: 1,
                description: "探测附近潜伏的怪物。",
                usage: "持有时生效",
            },
            Possession::HolyCross => Self {
                name: HOLY_CROSS.name,
                image: Some(HOLY_CROSS),
                count: 1,
                description: "解除怪物的无敌属性。",
                usage: "持有时生效",
            },
            Possession::YellowKeys(count) => Self {
                name: YELLOW_KEY.name,
                image: Some(YELLOW_KEY),
                count,
                description: "每打开一扇黄门，消耗一把黄钥匙。",
                usage: "开门时自动使用",
            },
            Possession::Sword => Self {
                name: "宝剑",
                image: None,
                count: 1,
                description: "带着宝剑击败红龙，可以解除封印。",
                usage: "剧情物品",
            },
        }
    }
}

pub(crate) fn show(
    mut commands: Commands,
    screen: Res<Screen>,
    theme: Res<WidgetryTheme>,
    panel: Query<Entity, With<crate::view::RightPanel>>,
    hero: Query<EntityRef, With<Hero>>,
    images: Res<LoadedImages>,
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
    let middle = column(&mut commands, body, 394., "物品", &theme);
    let right = column(&mut commands, body, 0., "物品详情", &theme);
    for (i, entry) in entries(&bag, group).enumerate() {
        let item = Item::new(entry, hero);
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
            let handle = images.image(info).ok_or("物品图片未加载")?;
            icon.insert(ImageNode::new(handle.clone()));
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
            detail(&mut commands, right, &item, normal.foreground);
        }
    }
    Ok(())
}

fn column(
    commands: &mut Commands,
    parent: Entity,
    width: f32,
    title: &str,
    theme: &WidgetryTheme,
) -> Entity {
    let style = theme.list_view.container.normal;
    let column = commands
        .spawn((
            ChildOf(parent),
            Node {
                width: px(width),
                flex_grow: if width == 0. { 1. } else { 0. },
                height: percent(100),
                flex_direction: FlexDirection::Column,
                border: if width == 0. {
                    UiRect::default()
                } else {
                    UiRect::right(px(2))
                },
                ..default()
            },
            BorderColor::all(style.border),
        ))
        .id();
    let header = commands
        .spawn((
            ChildOf(column),
            Node {
                height: px(80),
                padding: UiRect::horizontal(px(24)),
                align_items: AlignItems::Center,
                border: UiRect::bottom(px(2)),
                ..default()
            },
            BorderColor::all(style.border),
        ))
        .id();
    commands.spawn((ChildOf(header), label(title, 24., style.foreground)));
    column
}

fn row(commands: &mut Commands, parent: Entity, background: Color) -> Entity {
    commands
        .spawn((
            ChildOf(parent),
            Node {
                height: px(76),
                border: UiRect::left(px(4)),
                padding: UiRect::horizontal(px(24)),
                column_gap: px(16),
                align_items: AlignItems::Center,
                ..default()
            },
            BorderColor::all(Color::NONE),
            BackgroundColor(background),
        ))
        .id()
}

fn detail(commands: &mut Commands, parent: Entity, item: &Item, color: Color) {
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
    commands.spawn((ChildOf(body), label(item.usage, 22., color)));
}

fn label(value: impl Into<String>, size: f32, color: Color) -> impl Bundle {
    (
        Text::new(value.into()),
        TextFont {
            font_size: FontSize::Px(size),
            ..default()
        },
        TextColor(color),
        Pickable::IGNORE,
    )
}
