use bevy::{prelude::*, text::FontSize};
use bevy_widgetry::theme::WidgetryTheme;

/// 在父画面上叠加居中提示框，沿用主题配色，按钮不接收鼠标。
pub fn show_prompt(
    commands: &mut Commands,
    parent: Entity,
    theme: &WidgetryTheme,
    title: &str,
    body: &str,
) {
    let colors = &theme.message_box;
    let text = |value: &str, size: f32, color: Color| {
        (
            Text::new(value),
            TextFont {
                font_size: FontSize::Px(size),
                ..default()
            },
            TextColor(color),
            Pickable::IGNORE,
        )
    };
    let shade = commands
        .spawn((
            ChildOf(parent),
            Name::new("Prompt"),
            Pickable::IGNORE,
            ZIndex(2),
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            BackgroundColor(Color::srgba_u8(5, 8, 15, 146)),
        ))
        .id();
    let panel = commands
        .spawn((
            ChildOf(shade),
            Pickable::IGNORE,
            Node {
                width: px(540),
                padding: UiRect::all(px(36)),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: px(26),
                border: UiRect::all(px(2)),
                border_radius: BorderRadius::all(px(10)),
                ..default()
            },
            BorderColor::all(colors.action_button.hovered.border),
            BackgroundColor(colors.body.normal.background),
        ))
        .id();
    commands.spawn((
        ChildOf(panel),
        text(title, 32., colors.body.normal.foreground),
    ));
    commands.spawn((
        ChildOf(panel),
        text(body, 24., colors.body.normal.foreground),
        TextLayout::justify(Justify::Center),
        Node {
            max_width: percent(100),
            ..default()
        },
    ));
    let style = colors.action_button.hovered;
    commands.spawn((
        ChildOf(panel),
        Pickable::IGNORE,
        Node {
            margin: UiRect::top(px(10)),
            width: px(155),
            height: px(52),
            border: UiRect::all(px(2)),
            border_radius: BorderRadius::all(px(5)),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        },
        BorderColor::all(style.border),
        BackgroundColor(style.background),
        children![text("确定", 24., style.foreground)],
    ));
}
