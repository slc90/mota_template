use crate::input::Selection;
use bevy::{prelude::*, text::FontSize};
use bevy_widgetry::theme::WidgetryTheme;
use player_lifecycle::{Prompt, RecordMode, Screen, SlotState};
use player_window::{GameCanvas, PromptButtons, show_prompt};
use time::{OffsetDateTime, UtcOffset};

const INK: Color = Color::srgb_u8(17, 24, 48);
const GOLD: Color = Color::srgb_u8(255, 214, 129);

#[derive(Component)]
pub(super) struct RecordPanel;

pub(super) fn show(
    mut commands: Commands,
    screen: Res<Screen>,
    canvas: Res<GameCanvas>,
    selection: Res<Selection>,
    theme: Res<WidgetryTheme>,
    panels: Query<Entity, With<RecordPanel>>,
) {
    for panel in &panels {
        commands.entity(panel).despawn();
    }
    let Screen::Records(page) = *screen else {
        return;
    };
    let save = page.mode == RecordMode::Save;
    let mode = if save { "存档" } else { "读档" };
    let root = commands
        .spawn((
            Name::new("SaveRecords"),
            RecordPanel,
            ChildOf(canvas.root),
            Pickable::IGNORE,
            ZIndex(4),
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
        ))
        .id();
    let mut suffix = "";
    if let Some(record) = &selection.saved {
        let utc = OffsetDateTime::from(record.saved_at);
        let date = utc.to_offset(UtcOffset::local_offset_at(utc).unwrap_or(UtcOffset::UTC));
        let time = format!(
            "{:04}/{:02}/{:02}  {:02}:{:02}",
            date.year(),
            date.month() as u8,
            date.day(),
            date.hour(),
            date.minute()
        );
        badge(&mut commands, root, time, true);
    } else {
        commands.entity(root).insert(BackgroundColor(INK));
        suffix = if page.state == SlotState::Unreadable {
            "  无法读取"
        } else {
            "  空"
        };
        if !save && page.state == SlotState::NoSaves {
            commands.spawn((ChildOf(root), label("暂无存档", 32., GOLD)));
        }
    }
    badge(
        &mut commands,
        root,
        format!("{mode}　游戏记录 {}{suffix}", page.slot),
        false,
    );
    match page.prompt {
        Prompt::None => {}
        Prompt::Confirm { accept } => {
            let (title, question) = if save {
                ("覆盖存档", format!("要覆盖游戏记录 {} 吗？", page.slot))
            } else {
                (
                    "读取存档",
                    format!(
                        "读取游戏记录 {} 会放弃当前未保存的进度。是否继续？",
                        page.slot
                    ),
                )
            };
            show_prompt(
                &mut commands,
                root,
                &theme,
                title,
                &question,
                PromptButtons::ConfirmCancel { accept },
            );
        }
        Prompt::Failure => {
            show_prompt(
                &mut commands,
                root,
                &theme,
                if save { "存档失败" } else { "读档失败" },
                &selection.error,
                PromptButtons::Ok,
            );
        }
    }
}

fn badge(commands: &mut Commands, root: Entity, value: String, top: bool) {
    commands.spawn((
        ChildOf(root),
        Pickable::IGNORE,
        Node {
            position_type: PositionType::Absolute,
            right: px(14),
            top: if top { px(14) } else { Val::Auto },
            bottom: if top { Val::Auto } else { px(14) },
            padding: UiRect::axes(px(18), px(10)),
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(5)),
            ..default()
        },
        BorderColor::all(GOLD.with_alpha(0.75)),
        BackgroundColor(INK.with_alpha(0.96)),
        children![label(&value, 24., if top { Color::WHITE } else { GOLD })],
    ));
}

fn label(value: &str, size: f32, color: Color) -> impl Bundle {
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
