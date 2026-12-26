use crate::camera;
use bevy::prelude::*;
use mota_map::MapSize;
use mota_map_render::{CellSize, MapRenderPlugin};

/// 在窗口内容区显示一楼。
pub struct MapViewPlugin;

impl Plugin for MapViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(MapRenderPlugin).add_systems(
            PostUpdate,
            camera::sync.before(bevy::camera::CameraUpdateSystems),
        );
    }
}

/// 将一楼的地图画面挂到标题栏下方的内容容器。
pub fn mount(world: &mut World, parent: Entity) -> Result {
    let cell = world.resource::<CellSize>().0;
    let map = world.spawn_scene(mota_project::first_floor())?;
    let size = map.get::<MapSize>().ok_or("一楼缺少地图尺寸")?;
    let map_size = Vec2::new(size.width as f32, size.height as f32) * cell;
    let image = camera::spawn(world, map_size * 0.5);
    world.spawn((
        Name::new("MapCanvas"),
        ChildOf(parent),
        camera::Canvas,
        ImageNode::new(image),
        Node {
            width: percent(100),
            height: percent(100),
            ..default()
        },
    ));
    Ok(())
}
