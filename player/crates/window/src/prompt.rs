use bevy::{prelude::*, text::FontSize};
use bevy_widgetry::theme::WidgetryTheme;

/// 游戏内提示框的选项，由当前界面处理按键。
pub enum PromptButtons {
    /// 单个确定按钮。
    Ok,
    /// 左侧确认、右侧取消。
    ConfirmCancel {
        /// 是否选中确认。
        accept: bool,
    },
}

/// 在父画面上叠加居中提示框，沿用主题配色，按钮不接收鼠标。
pub fn show_prompt(
    commands: &mut Commands,
    parent: Entity,
    theme: &WidgetryTheme,
    title: &str,
    body: &str,
    buttons: PromptButtons,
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
    let row = commands
        .spawn((
            ChildOf(panel),
            Pickable::IGNORE,
            Node {
                column_gap: px(24),
                margin: UiRect::top(px(10)),
                ..default()
            },
        ))
        .id();
    let mut button = |label: &str, selected: bool| {
        let style = if selected {
            colors.action_button.hovered
        } else {
            colors.action_button.normal
        };
        commands.spawn((
            ChildOf(row),
            Pickable::IGNORE,
            Node {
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
            children![text(label, 24., style.foreground)],
        ));
    };
    match buttons {
        PromptButtons::Ok => button("确定", true),
        PromptButtons::ConfirmCancel { accept } => {
            button("确认", accept);
            button("取消", !accept);
        }
    }
}
