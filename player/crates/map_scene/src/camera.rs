use bevy::prelude::*;
use mota_characters::Hero;
use mota_grid::GridPosition;
use mota_grid::MapSize;
use mota_map_index::CurrentMap;
use mota_map_render::CellSize;
use player_window::GameCanvas;

const CELLS: f32 = 15.;

/// 地图相机完成定位，叠加特效可以换算画面位置。
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PositionCamera;

/// 显示地图的相机。
#[derive(Component)]
pub struct MapCamera;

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

/// 预览时使用的楼层尺寸和勇士位置，不改变当前楼层。
#[derive(Resource)]
pub struct PreviewFocus(pub MapSize, pub GridPosition);

pub(super) fn position(
    stage: Res<mota_cutscene::Stage>,
    positions: Query<&GridPosition>,
    preview: Option<Res<PreviewFocus>>,
    current: Option<Res<CurrentMap>>,
    maps: Query<(&MapSize, Option<&mota_maps::Destination>)>,
    screen: Res<player_lifecycle::Screen>,
    hero: Query<(&GridPosition, &Children), With<Hero>>,
    offsets: Query<&mota_map_render::SpriteOffset>,
    cell: Res<CellSize>,
    camera: Single<(&mut Camera, &mut Transform), With<MapCamera>>,
) {
    let (mut camera, mut transform) = camera.into_inner();
    let active = preview.is_some() || current.is_some();
    if active != camera.is_active {
        camera.is_active = active;
    }
    if let Some(focus) = stage.focus.filter(|_| !stage.skipping)
        && let Ok((map, _)) = maps.get(focus.map)
    {
        let pos = focus.center(stage.elapsed, crate::shot::subject(&stage, &positions));
        let center = Vec2::new(center(map.width, pos.x), center(map.height, pos.y));
        transform.translation = (center * cell.0).extend(0.);
        return;
    }
    let (map, position, offset) = if let Some(preview) = preview.as_deref() {
        (&preview.0, &preview.1, Vec2::ZERO)
    } else if let Some(current) = current {
        let displayed = screen.displayed_map(current.0);
        let Ok((map, destination)) = maps.get(displayed) else {
            return;
        };
        // 只有预览其他楼层时才需要传送落点，普通地图仍然跟随勇士。
        let (position, offset) = if displayed != current.0
            && let Some(destination) = destination
        {
            (&destination.landing, Vec2::ZERO)
        } else {
            let Ok((position, children)) = hero.single() else {
                return;
            };
            let offset = offsets
                .iter_many(children.iter())
                .flatten()
                .next()
                .map_or(Vec2::ZERO, |v| v.0);
            (position, offset)
        };
        (map, position, offset)
    } else {
        return;
    };
    let xy = Vec2::new(
        center(map.width, position.x as f32 + offset.x),
        center(map.height, position.y as f32 + offset.y),
    );
    let translation = (xy * cell.0).extend(0.);
    if transform.translation != translation {
        transform.translation = translation;
    }
}
