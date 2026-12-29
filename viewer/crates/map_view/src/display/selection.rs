use super::{
    Canvas,
    camera::{View, pointer_offset},
};
use crate::state::{OpenMap, SelectedCell};
use bevy::{prelude::*, window::PrimaryWindow};
use mota_grid::GridPosition;
use mota_grid::MapSize;
use mota_map_render::CellSize;

pub(super) fn click(
    event: On<PointerClick>,
    window: Single<&Window, With<PrimaryWindow>>,
    canvas: Single<&UiGlobalTransform, With<Canvas>>,
    view: Res<View>,
    side: Res<CellSize>,
    map: Option<Res<OpenMap>>,
    sizes: Query<&MapSize>,
    mut selected: ResMut<SelectedCell>,
) {
    if event.button != PointerButton::Primary || event.original_event_target() != event.entity {
        return;
    }
    let Some(size) = map.and_then(|map| sizes.get(map.root).ok()) else {
        return;
    };
    let offset = pointer_offset(event.pointer.position, &window, &canvas);
    let point = view.world_at(offset) / side.0;
    if point.min_element() < 0. || point.x >= size.width as f32 || point.y >= size.height as f32 {
        return;
    }
    let cell = GridPosition {
        x: point.x as u32,
        y: point.y as u32,
    };
    let same = selected
        .position
        .as_ref()
        .is_some_and(|old| old.x == cell.x && old.y == cell.y);
    selected.position = (!same).then_some(cell);
    selected.focus = None;
}
