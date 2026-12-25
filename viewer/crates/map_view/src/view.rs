use bevy::{prelude::*, window::PrimaryWindow};
use mota_map::MapSize;
use mota_map_render::{CellSize, MapRenderPlugin};

/// 加载一楼并在主窗口居中显示整张地图。
pub struct MapViewPlugin;

impl Plugin for MapViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(MapRenderPlugin)
            .insert_resource(ClearColor(Color::srgb_u8(19, 23, 32)))
            .add_systems(PostStartup, open_first_floor)
            .add_systems(Update, sync_camera_dpi);
    }
}

#[derive(Component)]
struct MapCamera;

fn open_first_floor(world: &mut World) -> Result {
    // PostStartup 时图片树已加载，场景可以直接获取图片和图集句柄。
    let cell = world.resource::<CellSize>().0;
    let map = world.spawn_scene(mota_project::first_floor())?;
    let size = map.get::<MapSize>().ok_or("一楼缺少地图尺寸")?;
    let map_size = Vec2::new(size.width as f32, size.height as f32) * cell;
    world.spawn((
        Camera2d,
        MapCamera,
        Transform::from_translation((map_size * 0.5).extend(0.0)),
    ));
    Ok(())
}

// 抵消系统 DPI，使一个世界单位对应一个屏幕像素。
fn sync_camera_dpi(
    window: Single<&Window, With<PrimaryWindow>>,
    camera: Single<&mut Projection, With<MapCamera>>,
) {
    let mut projection = camera.into_inner();
    if let Projection::Orthographic(ortho) = projection.bypass_change_detection()
        && ortho.scale != window.scale_factor()
    {
        ortho.scale = window.scale_factor();
        projection.set_changed();
    }
}
