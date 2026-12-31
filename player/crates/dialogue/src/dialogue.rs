use crate::input::Reading;
use bevy::{prelude::*, text::FontSize};
use mota_dialogue::{DialogueQueue, Journal, Side};
use player_lifecycle::Screen;
use player_window::{GameCanvas, SIDEBAR_WIDTH};
use std::collections::HashMap;

#[derive(Component)]
pub(super) struct DialogueBox;

fn label(value: impl Into<String>, size: f32, color: Color) -> impl Bundle {
    (
        Pickable::IGNORE,
        Text::new(value),
        TextFont {
            font_size: FontSize::Px(size),
            ..default()
        },
        TextColor(color),
    )
}

pub(super) fn sync(
    queue: Res<DialogueQueue>,
    book: Res<Journal>,
    reading: Res<Reading>,
    screen: Res<Screen>,
    images: Res<AssetServer>,
    canvas: Res<GameCanvas>,
    panels: Query<Entity, With<DialogueBox>>,
    mut commands: Commands,
    mut previous: Local<bool>,
    mut portraits: Local<HashMap<&'static str, Handle<Image>>>,
) {
    if !queue.is_changed() && *previous == reading.automatic {
        return;
    }
    *previous = reading.automatic;
    for panel in &panels {
        commands.entity(panel).despawn();
    }
    let Some(prompt) = queue.pending.front() else {
        portraits.clear();
        return;
    };
    // 显示当前台词时预取下一句的立绘。对话结束后一起释放。
    if let Some(next) = queue.pending.get(1)
        && let Some(speaker) = next.line(&book).speaker
        && let Some((info, _)) = speaker.profile().portrait
    {
        portraits
            .entry(info.path)
            .or_insert_with(|| info.load(&images));
    }
    let line = prompt.line(&book);
    let gold = Color::srgb_u8(255, 214, 129);
    let ink = Color::srgb_u8(245, 246, 255);
    let panel = commands
        .spawn((
            DialogueBox,
            Name::new("Dialogue"),
            ChildOf(canvas.root),
            ZIndex(3),
            Pickable::IGNORE,
            Node {
                position_type: PositionType::Absolute,
                left: px(SIDEBAR_WIDTH + 24.),
                right: px(SIDEBAR_WIDTH + 24.),
                bottom: px(if *screen == Screen::Replay { 110. } else { 24. }),
                flex_direction: FlexDirection::Column,
                padding: UiRect::axes(px(30), px(20)),
                row_gap: px(12),
                border: UiRect::all(px(2)),
                ..default()
            },
            BackgroundColor(Color::srgba_u8(13, 19, 35, 249)),
            BorderColor::all(gold.with_alpha(0.86)),
        ))
        .id();
    if let Some(speaker) = line.speaker {
        let profile = speaker.profile();
        let [r, g, b] = profile.ink;
        commands.spawn((
            ChildOf(panel),
            label(profile.name, 26., Color::srgb_u8(r, g, b)),
        ));
        if let Some((portrait, side)) = profile.portrait {
            let mut node = Node {
                position_type: PositionType::Absolute,
                width: px(304),
                height: px(456),
                bottom: percent(100.),
                ..default()
            };
            match side {
                Side::Left => node.left = px(0),
                Side::Right => node.right = px(0),
            }
            commands.spawn((
                ChildOf(panel),
                Name::new(portrait.name),
                Pickable::IGNORE,
                node,
                ImageNode::new(
                    portraits
                        .entry(portrait.path)
                        .or_insert_with(|| portrait.load(&images))
                        .clone(),
                ),
            ));
        }
    }
    commands.spawn((ChildOf(panel), label(line.text.as_str(), 28., ink)));
    for (i, answer) in prompt.answers.iter().enumerate() {
        let active = i == prompt.selected;
        commands.spawn((
            ChildOf(panel),
            Pickable::IGNORE,
            Node {
                padding: UiRect::axes(px(16), px(7)),
                ..default()
            },
            BackgroundColor(if active {
                gold
            } else {
                Color::srgb_u8(33, 42, 65)
            }),
            children![label(
                answer.text(),
                24.,
                if active {
                    Color::srgb_u8(16, 22, 36)
                } else {
                    ink
                }
            )],
        ));
    }
    if *screen != Screen::Replay {
        let hint = if !prompt.answers.is_empty() {
            "↑ ↓ 选择    Enter 确认"
        } else if reading.automatic {
            "A 关闭自动播放    Ctrl 跳过    Enter 继续"
        } else {
            "A 自动播放    Ctrl 跳过    Enter 继续"
        };
        commands.spawn((
            ChildOf(panel),
            label(
                hint,
                18.,
                if reading.automatic {
                    gold
                } else {
                    Color::srgb_u8(171, 185, 212)
                },
            ),
            TextLayout::justify(Justify::Right),
        ));
    }
}
