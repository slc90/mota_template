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
fn center(length: u32, hero: f32) -> f32 {
    let length = length as f32;
    if length <= CELLS {
        length * 0.5
    } else {
        (hero + 0.5).clamp(CELLS * 0.5, length - CELLS * 0.5)
    }
}

pub(super) fn position(
    current: Res<CurrentMap>,
    maps: Query<&MapSize>,
    hero: Single<(&GridPosition, &Children), With<Hero>>,
    offsets: Query<&mota_map_render::SpriteOffset>,
    cell: Res<CellSize>,
    mut camera: Single<&mut Transform, With<MapCamera>>,
) {
    let Ok(map) = maps.get(current.0) else { return };
    let (position, children) = *hero;
    let offset = offsets
        .iter_many(children.iter())
        .flatten()
        .next()
        .map_or(Vec2::ZERO, |v| v.0);
    let xy = Vec2::new(
        center(map.width, position.x as f32 + offset.x),
        center(map.height, position.y as f32 + offset.y),
    );
    let translation = (xy * cell.0).extend(0.);
    if camera.translation != translation {
        camera.translation = translation;
    }
}
