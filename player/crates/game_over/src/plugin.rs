use bevy::prelude::*;
/// 装配游戏结束。
pub struct GameOverPlugin;
impl Plugin for GameOverPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            PostUpdate,
            crate::game_over::show
                .run_if(resource_changed::<player_lifecycle::Screen>)
                .before(bevy::ui::UiSystems::Prepare),
        );
    }
}
