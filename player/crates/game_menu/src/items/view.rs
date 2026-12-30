use super::{categories, entries};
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
use player_lifecycle::{GameMenuChoice, Screen};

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
            Possession::Remedy(kind, count) => Self {
                name: kind.image().name,
                image: Some(kind.image()),
                count,
                description: kind.description(),
                usage: if mota_inventory::Treatment::prepare(hero, kind).is_some() {
                    "Enter　使用一份"
                } else {
                    "当前没有对应的异常状态"
                },
            },
            Possession::Teleporter => Self {
                name: TELEPORTER.name,
                image: Some(TELEPORTER),
                count: 1,
                description: "在本局去过的楼层之间传送。",
                usage: "Enter　选择楼层",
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
    let (active, category, index) = match *screen {
        Screen::GameMenu(Some(GameMenuChoice::Items)) => (false, 0, 0),
        Screen::Items { category, index } => (true, category, index),
        _ => return Ok(()),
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
    let body = commands
        .spawn((
            ChildOf(root),
            Node {
                width: percent(100),
                height: percent(100),
                ..default()
            },
        ))
        .id();
    let Some(group) = categories(&bag).nth(category) else {
        commands.spawn((
            ChildOf(body),
            Node {
                margin: UiRect::all(px(24)),
                ..default()
            },
            label("暂无物品", 26., normal.foreground),
        ));
        return Ok(());
    };
    if active {
        let left = column(&mut commands, body, 260., "分类", "← / →", &theme);
        for kind in categories(&bag) {
            let style = if kind == group {
                list.item.selected
            } else {
                list.item.normal
            };
            let row = row(&mut commands, left, style.background);
            commands.spawn((ChildOf(row), label(kind.title(), 25., style.foreground)));
        }
    }
    let middle = column(
        &mut commands,
        body,
        428.,
        "物品",
        if active {
            "↑ / ↓"
        } else {
            "Enter　浏览"
        },
        &theme,
    );
    let right = column(&mut commands, body, 0., "物品详情", "", &theme);
    for (i, entry) in entries(&bag, group).enumerate() {
        let item = Item::new(entry, hero);
        let style = if i == index && active {
            list.item.selected
        } else {
            list.item.normal
        };
        let line = row(&mut commands, middle, style.background);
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
            detail(
                &mut commands,
                right,
                &item,
                entry,
                active,
                normal.foreground,
            );
        }
    }
    Ok(())
}

fn column(
    commands: &mut Commands,
    parent: Entity,
    width: f32,
    title: &str,
    hint: &str,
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
                justify_content: JustifyContent::SpaceBetween,
                border: UiRect::bottom(px(2)),
                ..default()
            },
            BorderColor::all(style.border),
        ))
        .id();
    commands.spawn((ChildOf(header), label(title, 24., style.foreground)));
    if !hint.is_empty() {
        commands.spawn((
            ChildOf(header),
            label(hint, 19., style.foreground.with_alpha(0.75)),
        ));
    }
    column
}

fn row(commands: &mut Commands, parent: Entity, background: Color) -> Entity {
    commands
        .spawn((
            ChildOf(parent),
            Node {
                height: px(76),
                padding: UiRect::horizontal(px(24)),
                column_gap: px(16),
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(background),
        ))
        .id()
}

fn detail(
    commands: &mut Commands,
    parent: Entity,
    item: &Item,
    entry: Possession,
    active: bool,
    color: Color,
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
    commands.spawn((
        ChildOf(body),
        label(item.name, 32., Color::srgb_u8(255, 214, 129)),
    ));
    commands.spawn((ChildOf(body), label(item.description, 23., color)));
    if active || !matches!(entry, Possession::Teleporter | Possession::Remedy(..)) {
        commands.spawn((ChildOf(body), label(item.usage, 22., color)));
    }
    if entry == Possession::Teleporter {
        commands.spawn((ChildOf(body), label("地图快捷键　G", 22., color)));
    }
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
