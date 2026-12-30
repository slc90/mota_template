use bevy::{prelude::*, text::FontSize};
use mota_dialogue::DialogueQueue;
use player_window::{GameCanvas, SIDEBAR_WIDTH};

#[derive(Component)]
pub(super) struct DialogueBox;

// 只在队列变化时替换地图上的对话框。文字和确认提示共用同一个面板。
pub(super) fn sync(
    screen: Res<player_lifecycle::Screen>,
    queue: Res<DialogueQueue>,
    canvas: Res<GameCanvas>,
    panels: Query<Entity, With<DialogueBox>>,
    mut commands: Commands,
) {
    if !queue.is_changed() {
        return;
    }
    for panel in &panels {
        commands.entity(panel).despawn();
    }
    let Some(line) = queue.0.front() else {
        return;
    };
    let gold = Color::srgb_u8(255, 214, 129);
    let panel = commands
        .spawn((
            DialogueBox,
            Name::new("Dialogue"),
            ChildOf(canvas.root),
            ZIndex(1),
            Pickable::IGNORE,
            Node {
                position_type: PositionType::Absolute,
                left: px(SIDEBAR_WIDTH + 24.),
                right: px(24.),
                bottom: px(24.),
                flex_direction: FlexDirection::Column,
                padding: UiRect::axes(px(28.), px(20.)),
                row_gap: px(14.),
                border: UiRect::all(px(2.)),
                ..default()
            },
            BackgroundColor(Color::srgba_u8(15, 20, 36, 248)),
            BorderColor::all(gold.with_alpha(0.75)),
        ))
        .id();
    commands.spawn((
        ChildOf(panel),
        Pickable::IGNORE,
        Text::new(line.clone()),
        TextFont {
            font_size: FontSize::Px(28.),
            ..default()
        },
        TextColor(Color::srgb_u8(247, 247, 255)),
    ));
    commands.spawn((
        ChildOf(panel),
        Pickable::IGNORE,
        Node {
            align_self: AlignSelf::End,
            ..default()
        },
        Text::new(if *screen == player_lifecycle::Screen::Replay {
            "自动继续"
        } else {
            "Enter  继续"
        }),
        TextFont {
            font_size: FontSize::Px(18.),
            ..default()
        },
        TextColor(gold),
    ));
}
