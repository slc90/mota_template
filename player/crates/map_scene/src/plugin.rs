use bevy::{prelude::*, transform::TransformSystems};
use mota_map_index::{CurrentMap, InstanceHandle};

/// 装配地图画面与相机。
pub struct MapScenePlugin;
impl Plugin for MapScenePlugin {
    fn build(&self, app: &mut App) {
        app.add_observer(prepare)
            .add_systems(Startup, crate::camera::spawn)
            .add_systems(
                Update,
                show_drops
                    .after(player_lifecycle::MapActivity)
                    .run_if(resource_exists::<CurrentMap>),
            )
            .add_systems(
                PostUpdate,
                crate::camera::position
                    .after(mota_map_render::UpdateOffsets)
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

// 楼层切换和进度恢复会自行准备画面。这里只补上当前层刚掉落、还没有画面的道具。
fn show_drops(
    mut commands: Commands,
    current: Res<CurrentMap>,
    added: Query<(&InstanceHandle, &ChildOf), (Added<InstanceHandle>, Without<Transform>)>,
) {
    let root = current.0;
    if added
        .iter()
        .any(|(id, parent)| id.is_drop && parent.parent() == root)
    {
        commands.queue(move |world: &mut World| mota_map_render::show_map(world, root));
    }
}
