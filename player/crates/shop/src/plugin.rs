use bevy::prelude::*;
/// 装配金币商店。
pub struct ShopPlugin;
impl Plugin for ShopPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            PostUpdate,
            crate::shop::sync
                .run_if(resource_exists::<mota_map_index::CurrentMap>)
                .before(bevy::ui::UiSystems::Prepare),
        );
    }
}
