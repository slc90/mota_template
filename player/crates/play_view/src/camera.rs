use bevy::prelude::*;
use mota_map::{GridPosition, MapSize};
use mota_map_index::CurrentMap;
use mota_map_render::CellSize;
use mota_project::Hero;
use player_window::GameCanvas;

const CELLS: f32 = 15.;

#[derive(Component)]
pub(super) struct MapCamera;

pub(super) fn spawn(mut commands: Commands, canvas: Res<GameCanvas>, cell: Res<CellSize>) {
    commands.spawn((
        MapCamera,
        Name::new("MapCamera"),
        canvas.map_camera(CELLS * cell.0, Color::srgb_u8(15, 20, 36)),
    ));
}

// 按轴计算视野中心，半格留白只体现在相机上。
fn center(length: u32, hero: u32) -> f32 {
    let length = length as f32;
    if length <= CELLS {
        length * 0.5
    } else {
        (hero as f32 + 0.5).clamp(CELLS * 0.5, length - CELLS * 0.5)
    }
}

pub(super) fn position(
    current: Res<CurrentMap>,
    maps: Query<Ref<MapSize>>,
    hero: Single<Ref<GridPosition>, With<Hero>>,
    cell: Res<CellSize>,
    mut camera: Single<&mut Transform, With<MapCamera>>,
) {
    let Ok(map) = maps.get(current.0) else { return };
    if current.is_changed() || map.is_changed() || hero.is_changed() || camera.is_added() {
        camera.translation =
            (Vec2::new(center(map.width, hero.x), center(map.height, hero.y)) * cell.0).extend(0.);
    }
}
