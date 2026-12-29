use crate::{camera, status};
use bevy::{prelude::*, transform::TransformSystems, ui::UiSystems};
use mota_map_index::CurrentMap;

/// 为本局创建一次地图相机和状态栏，切换楼层时复用。
pub struct PlayViewPlugin;

impl Plugin for PlayViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            PostUpdate,
            (
                (camera::spawn, status::spawn).run_if(resource_added::<CurrentMap>),
                crate::game_over::show.run_if(resource_changed::<player_lifecycle::Screen>),
                (
                    camera::position.after(mota_map_render::UpdateOffsets),
                    crate::dialogue::sync,
                    crate::shop::sync,
                    status::sync,
                    status::sync_attributes,
                    status::sync_ailments,
                )
                    .run_if(resource_exists::<CurrentMap>),
            )
                .chain()
                .before(TransformSystems::Propagate)
                .before(bevy::camera::CameraUpdateSystems)
                .before(UiSystems::Prepare),
        );
    }
}
