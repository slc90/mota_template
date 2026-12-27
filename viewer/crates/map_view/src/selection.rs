use crate::{
    camera::{Canvas, View, pointer_offset},
    scene::OpenMap,
};
use bevy::{prelude::*, window::PrimaryWindow};
use mota_map::{GridPosition, MapSize};
use mota_map_render::CellSize;

#[derive(Resource, Default)]
pub(super) struct SelectedCell(pub Option<GridPosition>);

pub(super) fn clear(mut selected: ResMut<SelectedCell>) {
    selected.0 = None;
}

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
        .0
        .as_ref()
        .is_some_and(|old| old.x == cell.x && old.y == cell.y);
    selected.0 = (!same).then_some(cell);
}

#[derive(Component)]
pub(super) struct Outline;

pub(super) fn outline() -> impl Scene {
    bsn! {
        Name("CellOutline") template(|_| Ok(Outline)) Pickable::IGNORE
        Node {position_type: PositionType::Absolute, display: Display::None}
        template(|_| Ok(BorderColor::all(Color::WHITE)))
    }
}

pub(super) fn sync_outline(
    selected: Res<SelectedCell>,
    view: Res<View>,
    side: Res<CellSize>,
    canvas: Single<Ref<ComputedNode>, With<Canvas>>,
    mut outline: Single<&mut Node, With<Outline>>,
) {
    if !(selected.is_changed() || view.is_changed() || side.is_changed() || canvas.is_changed()) {
        return;
    }
    let Some(cell) = &selected.0 else {
        outline.display = Display::None;
        return;
    };
    let corner = Vec2::new(cell.x as f32, cell.y as f32 + 1.) * side.0;
    let offset = view.offset_of(corner) * Vec2::new(1., -1.);
    let origin = (canvas.size() * 0.5 + offset) * canvas.inverse_scale_factor();
    let width = side.0 * view.zoom * canvas.inverse_scale_factor();
    outline.display = Display::Flex;
    outline.left = px(origin.x);
    outline.top = px(origin.y);
    outline.width = px(width);
    outline.height = px(width);
    // 缩到最小时仍留出透明的中心。
    outline.border = UiRect::all(px(4_f32.min(width * 0.2)));
}
