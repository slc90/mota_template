use bevy::prelude::*;
/// 装配游戏结束。
pub struct GameOverPlugin;
impl Plugin for GameOverPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            PostUpdate,
            crate::game_over::show
                .run_if(
                    |screen: Res<player_lifecycle::Screen>,
                     book: Option<Res<mota_dialogue::Journal>>| {
                        screen.is_changed()
                            || (*screen == player_lifecycle::Screen::Replay
                                && book.is_some_and(|b| b.is_changed()))
                    },
                )
                .before(bevy::ui::UiSystems::Prepare),
        );
    }
}
