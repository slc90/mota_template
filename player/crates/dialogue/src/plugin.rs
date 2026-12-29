use bevy::prelude::*;
/// 装配对话。
pub struct DialoguePlugin;
impl Plugin for DialoguePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            PostUpdate,
            crate::dialogue::sync
                .run_if(resource_exists::<mota_map_index::CurrentMap>)
                .before(bevy::ui::UiSystems::Prepare),
        );
    }
}
