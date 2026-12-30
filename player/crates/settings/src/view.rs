use crate::input::ITEMS;
use bevy::{prelude::*, text::FontSize};
use player_config::{PlayerConfig, SCALE_FACTORS, VOLUME_STEP};
use player_lifecycle::Setting;

/// 由所在菜单提供配色，设置项使用父节点的可用宽度。
pub struct SettingsStyle {
    /// 普通行的文字颜色。
    pub text: Color,
    /// 当前音量和缩放档位的颜色。
    pub accent: Color,
    /// 选中行的底色。
    pub highlight: Color,
    /// 选中行的文字颜色。
    pub selected_text: Color,
}

/// 绘制三项设置。只预览当前值时不选中任何一行。
pub fn draw(
    commands: &mut Commands,
    parent: Entity,
    config: &PlayerConfig,
    selected: Option<Setting>,
    style: SettingsStyle,
) {
    for item in ITEMS {
        let active = selected == Some(item);
        let (text, accent, background) = if active {
            (style.selected_text, style.selected_text, style.highlight)
        } else {
            (style.text, style.accent, Color::NONE)
        };
        let row = commands
            .spawn((
                ChildOf(parent),
                Pickable::IGNORE,
                Node {
                    width: percent(100),
                    height: px(68),
                    padding: UiRect::horizontal(px(18)),
                    align_items: AlignItems::Center,
                    ..default()
                },
                BackgroundColor(background),
            ))
            .id();
        let name = match item {
            Setting::Music => "音乐音量",
            Setting::Sound => "音效音量",
            Setting::Scale => "画面缩放",
        };
        commands.spawn((
            ChildOf(row),
            Node {
                width: px(122),
                ..default()
            },
            label(name, 23., text),
        ));
        match item {
            Setting::Music => volume(commands, row, config.music_volume, accent),
            Setting::Sound => volume(commands, row, config.sound_volume, accent),
            Setting::Scale => scale(commands, row, config.scale_factor, accent),
        }
    }
}

fn label(value: impl Into<String>, size: f32, color: Color) -> impl Bundle {
    (
        Text::new(value),
        TextFont {
            font_size: FontSize::Px(size),
            ..default()
        },
        TextColor(color),
        Pickable::IGNORE,
    )
}

fn volume(commands: &mut Commands, row: Entity, value: u8, color: Color) {
    for segment in 1..=100 / VOLUME_STEP {
        let filled = segment * VOLUME_STEP <= value;
        commands.spawn((
            ChildOf(row),
            Pickable::IGNORE,
            Node {
                flex_grow: 1.,
                height: px(16),
                margin: UiRect::right(px(4)),
                ..default()
            },
            BackgroundColor(if filled { color } else { color.with_alpha(0.2) }),
        ));
    }
    commands.spawn((
        ChildOf(row),
        Node {
            width: px(72),
            ..default()
        },
        label(format!("{value}%"), 22., color),
        TextLayout::justify(Justify::Right),
    ));
}

fn scale(commands: &mut Commands, row: Entity, current: f32, color: Color) {
    for factor in SCALE_FACTORS {
        let selected = factor == current;
        commands.spawn((
            ChildOf(row),
            Node {
                flex_basis: px(0),
                flex_grow: 1.,
                padding: UiRect::vertical(px(5)),
                border: UiRect::bottom(px(2)),
                ..default()
            },
            BorderColor::all(if selected { color } else { Color::NONE }),
            label(
                format!("{}%", factor * 100.),
                20.,
                if selected {
                    color
                } else {
                    color.with_alpha(0.68)
                },
            ),
            TextLayout::justify(Justify::Center),
        ));
    }
}
