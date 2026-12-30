use bevy::{prelude::*, text::FontSize};
use player_lifecycle::Screen;
use player_window::{GameCanvas, SIDEBAR_WIDTH};

#[derive(Component)]
pub(super) struct GameOverPanel;

pub(super) fn show(
    screen: Res<Screen>,
    canvas: Res<GameCanvas>,
    mut commands: Commands,
    panels: Query<Entity, With<GameOverPanel>>,
    history: Option<Res<mota_game_world::UndoHistory>>,
) {
    for panel in &panels {
        commands.entity(panel).despawn();
    }
    if *screen != Screen::GameOver {
        return;
    }
    let actions = if history.is_some_and(|h| h.can_undo()) {
        "Backspace  撤回      Enter  退出游戏"
    } else {
        "Enter  退出游戏"
    };
    commands.spawn((
        GameOverPanel,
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
                Text::new(actions),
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
