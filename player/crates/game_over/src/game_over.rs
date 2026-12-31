use bevy::{prelude::*, text::FontSize};
use player_lifecycle::Screen;
use player_window::{GameCanvas, SIDEBAR_WIDTH};

#[derive(Component)]
pub(super) struct GameOverPanel;

pub(super) fn show(
    screen: Res<Screen>,
    book: Option<Res<mota_dialogue::Journal>>,
    canvas: Res<GameCanvas>,
    mut commands: Commands,
    panels: Query<Entity, With<GameOverPanel>>,
) {
    for panel in &panels {
        commands.entity(panel).despawn();
    }
    let ending = book.as_ref().and_then(|b| b.ending.as_deref());
    if *screen != Screen::GameOver && !(*screen == Screen::Replay && ending.is_some()) {
        return;
    }
    let margin = if ending.is_some() { 0. } else { SIDEBAR_WIDTH };
    let backdrop = if ending.is_some() {
        Color::srgb_u8(10, 15, 35)
    } else {
        Color::srgba_u8(10, 13, 26, 195)
    };
    commands.spawn((
        GameOverPanel,
        Name::new("GameOver"),
        ChildOf(canvas.root),
        ZIndex(2),
        Pickable::IGNORE,
        Node {
            position_type: PositionType::Absolute,
            left: px(margin),
            right: px(margin),
            top: px(0.),
            bottom: px(0.),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        },
        BackgroundColor(backdrop),
        children![(
            Text::new(ending.map_or_else(|| "Game Over".into(), |title| format!("结局 · {title}"))),
            TextFont {
                font_size: FontSize::Px(if ending.is_some() { 56. } else { 80. }),
                ..default()
            },
            TextColor(Color::srgb_u8(255, 214, 129)),
            Pickable::IGNORE,
        ),],
    ));
}
