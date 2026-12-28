use bevy::{prelude::*, text::FontSize};
use player_lifecycle::Screen;
use player_window::{GameCanvas, SIDEBAR_WIDTH};

pub(super) fn show(screen: Res<Screen>, canvas: Res<GameCanvas>, mut commands: Commands) {
    if *screen != Screen::GameOver {
        return;
    }
    commands.spawn((
        Name::new("GameOver"),
        ChildOf(canvas.root),
        ZIndex(2),
        Pickable::IGNORE,
        Node {
            position_type: PositionType::Absolute,
            left: px(SIDEBAR_WIDTH),
            right: px(0.),
            top: px(0.),
            bottom: px(0.),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            row_gap: px(24.),
            ..default()
        },
        BackgroundColor(Color::srgba_u8(10, 13, 26, 195)),
        children![
            (
                Text::new("Game Over"),
                TextFont {
                    font_size: FontSize::Px(80.),
                    ..default()
                },
                TextColor(Color::srgb_u8(255, 214, 129)),
                Pickable::IGNORE,
            ),
            (
                Text::new("Enter  退出游戏"),
                TextFont {
                    font_size: FontSize::Px(24.),
                    ..default()
                },
                TextColor(Color::srgb_u8(247, 247, 255)),
                Pickable::IGNORE,
            )
        ],
    ));
}
