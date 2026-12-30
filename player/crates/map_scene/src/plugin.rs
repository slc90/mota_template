use bevy::{prelude::*, transform::TransformSystems};

/// 装配地图画面与相机。
pub struct MapScenePlugin;
impl Plugin for MapScenePlugin {
    fn build(&self, app: &mut App) {
        app.add_observer(prepare).add_systems(
            PostUpdate,
            (
                crate::camera::spawn
                    .run_if(resource_exists::<mota_map_index::CurrentMap>)
                    .run_if(not(any_with_component::<crate::camera::MapCamera>)),
                crate::camera::position
                    .run_if(resource_exists::<mota_map_index::CurrentMap>)
                    .after(mota_map_render::UpdateOffsets),
            )
                .chain()
                .before(TransformSystems::Propagate)
                .before(bevy::camera::CameraUpdateSystems),
        );
    }
}

fn prepare(mut event: On<mota_travel::PrepareTravel>, world: &World, mut commands: Commands) {
    let old = event.from;
    match mota_map_render::prepare_map(world, event.to, Some(event.hero)) {
        Ok(next) => commands.queue(move |world: &mut World| {
            mota_map_render::hide_map(world, old);
            next.show(world);
        }),
        Err(error) => event.result = Err(error),
    }
}
