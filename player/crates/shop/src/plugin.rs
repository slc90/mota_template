use bevy::prelude::*;
/// 装配金币商店和物品商店。
pub struct ShopPlugin;
impl Plugin for ShopPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            PostUpdate,
            (|mut commands: Commands, panels: Query<Entity, With<crate::shop::ShopPanel>>| {
                for panel in &panels {
                    commands.entity(panel).despawn();
                }
            })
            .run_if(resource_removed::<mota_map_index::CurrentMap>),
        );
        app.add_systems(
            PostUpdate,
            crate::merchant::sync.before(bevy::ui::UiSystems::Prepare),
        );
        app.add_systems(
            PostUpdate,
            crate::shop::sync
                .run_if(resource_exists::<mota_map_index::CurrentMap>)
                .before(bevy::ui::UiSystems::Prepare),
        );
    }
}
