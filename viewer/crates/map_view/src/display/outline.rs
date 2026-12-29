use super::{Canvas, camera::View};
use crate::state::SelectedCell;
use bevy::prelude::*;
use mota_grid::GridPosition;
use mota_grid::GridSize;
use mota_map_render::CellSize;

#[derive(Component)]
pub(super) struct Markers;

#[derive(Component)]
pub(super) enum Outline {
    Selection,
    Event(GridPosition, GridSize),
}

pub(super) fn overlay() -> impl Scene {
    bsn! {
        Name("MapOutlines") Pickable::IGNORE
        Node {position_type: PositionType::Absolute, width: percent(100), height: percent(100)}
        Children [
            Name("EventMarkers") template(|_| Ok(Markers)) Pickable::IGNORE
            Node {position_type: PositionType::Absolute, width: percent(100), height: percent(100)}
            --
            Name("CellOutline") template(|_| Ok(Outline::Selection)) Pickable::IGNORE
            Node {position_type: PositionType::Absolute, display: Display::None}
            template(|_| Ok(BorderColor::all(Color::WHITE)))
        ]
    }
}

pub(super) fn mark(commands: &mut Commands, parent: Entity, cell: &GridPosition, size: GridSize) {
    commands.spawn((
        ChildOf(parent),
        Outline::Event(cell.clone(), size),
        Pickable::IGNORE,
        Node {
            position_type: PositionType::Absolute,
            ..default()
        },
        bevy::ui::Outline::new(px(1), px(0), Color::srgb_u8(48, 30, 12)),
        BorderColor::all(Color::srgb_u8(255, 186, 58)),
        BackgroundColor(Color::srgba_u8(255, 186, 58, 12)),
    ));
}

pub(super) fn sync(
    selected: Res<SelectedCell>,
    view: Res<View>,
    side: Res<CellSize>,
    canvas: Single<Ref<ComputedNode>, With<Canvas>>,
    mut outlines: Query<(Ref<Outline>, &mut Node)>,
) {
    let moved = view.is_changed() || side.is_changed() || canvas.is_changed();
    let scale = canvas.inverse_scale_factor();
    let width = side.0 * view.zoom * scale;
    for (kind, mut node) in &mut outlines {
        if !moved
            && !kind.is_added()
            && !(selected.is_changed() && matches!(*kind, Outline::Selection))
        {
            continue;
        }
        let (cell, size, inset, stroke) = match &*kind {
            Outline::Selection => {
                let Some(cell) = &selected.position else {
                    node.display = Display::None;
                    continue;
                };
                (cell, GridSize::default(), 0., 4_f32.min(width * 0.2))
            }
            // 多格对象共用一个框。内缩给选框留出空间，缩小时保留透明中心。
            Outline::Event(cell, size) => (
                cell,
                *size,
                6_f32.min(width * 0.25),
                2_f32.min(width * 0.15),
            ),
        };
        let corner = Vec2::new(cell.x as f32, cell.y as f32 + size.height as f32) * side.0;
        let offset = view.offset_of(corner) * Vec2::new(1., -1.);
        let origin = (canvas.size() * 0.5 + offset) * scale;
        node.display = Display::Flex;
        node.left = px(origin.x + inset);
        node.top = px(origin.y + inset);
        node.width = px(width * size.width as f32 - 2. * inset);
        node.height = px(width * size.height as f32 - 2. * inset);
        node.border = UiRect::all(px(stroke));
    }
}
