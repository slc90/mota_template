use bevy::prelude::*;
/// 装配状态栏。
pub struct StatusBarPlugin;
impl Plugin for StatusBarPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            PostUpdate,
            (crate::status::sync, crate::characters::show).before(bevy::ui::UiSystems::Prepare),
        );
    }
}
