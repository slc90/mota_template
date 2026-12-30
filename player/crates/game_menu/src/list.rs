use bevy::{prelude::*, text::FontSize};
use bevy_widgetry::theme::WidgetryTheme;

pub(super) fn column(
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

pub(super) fn row(commands: &mut Commands, parent: Entity, background: Color) -> Entity {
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

pub(super) fn label(value: impl Into<String>, size: f32, color: Color) -> impl Bundle {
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
