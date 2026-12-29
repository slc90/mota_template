use bevy::{prelude::*, text::FontSize};
use bevy_widgetry::theme::WidgetryTheme;
use mota_project::{
    Hero, TELEPORTER, YELLOW_KEY,
    game::{Inventory, Possession},
};
use player_lifecycle::{GameMenuChoice, Screen};

pub(super) fn show(
    mut commands: Commands,
    screen: Res<Screen>,
    theme: Res<WidgetryTheme>,
    panel: Query<Entity, With<crate::view::RightPanel>>,
    bag: Query<Ref<Inventory>, With<Hero>>,
    images: Res<mota_image::LoadedImages>,
) -> Result {
    let selected = match *screen {
        Screen::GameMenu(Some(GameMenuChoice::Items)) => None,
        Screen::Items(index) => Some(index),
        _ => return Ok(()),
    };
    let bag = bag.single()?;
    if !screen.is_changed() && !theme.is_changed() && !bag.is_changed() {
        return Ok(());
    }
    let root = panel.single()?;
    commands.entity(root).despawn_children();
    let list = &theme.list_view;
    let body = commands
        .spawn((
            ChildOf(root),
            Node {
                flex_direction: FlexDirection::Column,
                padding: UiRect::all(px(24)),
                row_gap: px(6),
                ..default()
            },
        ))
        .id();
    if bag.items().next().is_none() {
        commands.spawn((
            ChildOf(body),
            label("暂无物品", 26., list.container.normal.foreground),
        ));
    }
    for (index, item) in bag.items().enumerate() {
        let (image, title, usage) = match item {
            Possession::Teleporter => (
                Some(TELEPORTER),
                TELEPORTER.name.to_owned(),
                "在去过的楼层之间传送　快捷键 G",
            ),
            Possession::YellowKeys(n) => (
                Some(YELLOW_KEY),
                format!("{} × {n}", YELLOW_KEY.name),
                "开黄门时自动使用",
            ),
            Possession::Sword => (None, "宝剑".to_owned(), "解除红龙封印的信物"),
        };
        let style = if selected == Some(index) {
            list.item.selected
        } else {
            list.item.normal
        };
        let row = commands
            .spawn((
                ChildOf(body),
                Node {
                    height: px(84),
                    padding: UiRect::horizontal(px(18)),
                    column_gap: px(18),
                    align_items: AlignItems::Center,
                    ..default()
                },
                BackgroundColor(style.background),
            ))
            .id();
        let icon = commands
            .spawn((
                ChildOf(row),
                Node {
                    width: px(48),
                    height: px(48),
                    ..default()
                },
            ))
            .id();
        if let Some(info) = image {
            commands.entity(icon).insert(ImageNode::new(
                images.image(info).ok_or("物品图片未加载")?.clone(),
            ));
        }
        commands.spawn((
            ChildOf(row),
            Node {
                flex_grow: 1.,
                ..default()
            },
            label(title, 26., style.foreground),
        ));
        commands.spawn((ChildOf(row), label(usage, 21., style.foreground)));
    }
    Ok(())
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
