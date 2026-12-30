use bevy::prelude::*;
/// 装配状态栏。
pub struct StatusBarPlugin;
impl Plugin for StatusBarPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            PostUpdate,
            (
                crate::status::spawn
                    .run_if(resource_exists::<mota_map_index::CurrentMap>)
                    .run_if(not(any_with_component::<crate::status::FloorName>)),
                (
                    crate::status::sync,
                    crate::status::sync_attributes,
                    crate::status::sync_ailments,
                )
                    .run_if(resource_exists::<mota_map_index::CurrentMap>),
            )
                .chain()
                .before(bevy::ui::UiSystems::Prepare),
        );
    }
}
