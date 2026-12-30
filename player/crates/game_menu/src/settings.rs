use crate::view::RightPanel;
use bevy::{prelude::*, text::FontSize};
use bevy_widgetry::theme::WidgetryTheme;
use player_config::PlayerConfig;
use player_lifecycle::{GameMenuChoice, Screen};
use player_settings::SettingsStyle;

pub(super) fn show(
    mut commands: Commands,
    screen: Res<Screen>,
    config: Res<PlayerConfig>,
    theme: Res<WidgetryTheme>,
    panel: Query<Entity, With<RightPanel>>,
) -> Result {
    let selected = match *screen {
        Screen::GameMenu(Some(GameMenuChoice::Settings)) => None,
        Screen::GameSettings(item) => Some(item),
        _ => return Ok(()),
    };
    if !screen.is_changed() && !config.is_changed() && !theme.is_changed() {
        return Ok(());
    }
    let root = panel.single()?;
    commands.entity(root).despawn_children();
    let body = commands
        .spawn((
            ChildOf(root),
            Pickable::IGNORE,
            Node {
                flex_direction: FlexDirection::Column,
                padding: UiRect::all(px(36)),
                row_gap: px(12),
                ..default()
            },
        ))
        .id();
    let colors = &theme.list_view;
    let text = colors.container.normal.foreground;
    player_settings::draw(
        &mut commands,
        body,
        &config,
        selected,
        SettingsStyle {
            text,
            accent: text,
            highlight: colors.item.selected.background,
            selected_text: colors.item.selected.foreground,
        },
    );
    let hint = if selected.is_some() {
        "↑ ↓ 选择    ← → 调整    Esc / X 返回左栏"
    } else {
        "Enter 调整设置"
    };
    commands.spawn((
        ChildOf(body),
        Pickable::IGNORE,
        Node {
            margin: UiRect::all(px(18)),
            ..default()
        },
        Text::new(hint),
        TextFont {
            font_size: FontSize::Px(18.),
            ..default()
        },
        TextColor(text),
    ));
    Ok(())
}
