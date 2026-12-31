use crate::input::ITEMS;
use bevy::{prelude::*, text::FontSize};
use player_config::{PlayerConfig, SCALE_FACTORS, VOLUME_STEP};
use player_lifecycle::Setting;

/// 由所在菜单提供配色，设置项使用父节点的可用宽度。
pub struct SettingsStyle {
    /// 普通行的文字颜色。
    pub text: Color,
    /// 当前设置值的颜色。
    pub accent: Color,
    /// 选中行的底色。
    pub highlight: Color,
    /// 选中行的文字颜色。
    pub selected_text: Color,
}

/// 绘制设置项。只预览当前值时不选中任何一行。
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
                    height: px(58),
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
            Setting::Voice => "语音音量",
            Setting::Scale => "画面缩放",
            Setting::MapDamage => "显示地图伤害",
            Setting::AttackCritical => "显示攻击临界",
            Setting::WalkDamage => "显示行走伤害",
        };
        commands.spawn((
            ChildOf(row),
            Node {
                width: px(156),
                ..default()
            },
            label(name, 23., text),
        ));
        match item {
            Setting::Music => volume(commands, row, config.music_volume, accent),
            Setting::Sound => volume(commands, row, config.sound_volume, accent),
            Setting::Voice => volume(commands, row, config.voice_volume, accent),
            Setting::Scale => {
                for factor in SCALE_FACTORS {
                    choice(
                        commands,
                        row,
                        format!("{}%", factor * 100.),
                        factor == config.scale_factor,
                        accent,
                    );
                }
            }
            Setting::MapDamage => switch(commands, row, config.show_map_damage, accent),
            Setting::AttackCritical => switch(commands, row, config.show_attack_critical, accent),
            Setting::WalkDamage => switch(commands, row, config.show_walk_damage, accent),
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

fn switch(commands: &mut Commands, row: Entity, enabled: bool, color: Color) {
    choice(commands, row, "关", !enabled, color);
    choice(commands, row, "开", enabled, color);
}

fn choice(
    commands: &mut Commands,
    row: Entity,
    value: impl Into<String>,
    selected: bool,
    color: Color,
) {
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
            value,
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
