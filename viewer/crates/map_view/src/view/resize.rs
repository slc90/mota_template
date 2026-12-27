use crate::display::Canvas;
use bevy::{
    picking::cursor::EntityCursor,
    prelude::*,
    window::{PrimaryWindow, SystemCursorIcon},
};

pub(super) const MIN_WIDTH: f32 = 320.;

#[derive(Component, Default)]
struct Grip {
    initial_width: f32,
    available_width: f32,
}

pub(super) fn handle() -> impl Scene {
    bsn! {
        Name("DetailsResize")
        template(|_| Ok(Grip::default()))
        template(|_| Ok(EntityCursor::System(SystemCursorIcon::EwResize)))
        Node {width: px(8), flex_shrink: 0., justify_content: JustifyContent::Center}
        Children [
            Node {width: px(2)} BackgroundColor(Color::srgb_u8(62, 72, 92)) Pickable::IGNORE
        ]
        on(start) on(drag)
    }
}

fn start(
    event: On<PointerDragStart>,
    mut grip: Single<(&ChildOf, &mut Grip)>,
    nodes: Query<&ComputedNode>,
    canvas: Single<&ComputedNode, With<Canvas>>,
) -> Result {
    if event.button == PointerButton::Primary {
        let panel = nodes.get(grip.0.parent())?;
        grip.1.initial_width = panel.size().x * panel.inverse_scale_factor();
        grip.1.available_width =
            grip.1.initial_width + canvas.size().x * canvas.inverse_scale_factor();
    }
    Ok(())
}

fn drag(
    event: On<PointerDrag>,
    grip: Single<(&ChildOf, &Grip)>,
    mut panels: Query<(&ComputedNode, &mut Node)>,
    window: Single<&Window, With<PrimaryWindow>>,
) -> Result {
    if event.button == PointerButton::Primary {
        let (panel, mut node) = panels.get_mut(grip.0.parent())?;
        let dx = event.distance.x * window.scale_factor() * panel.inverse_scale_factor();
        // 只在画布和详情栏之间分配宽度，避免拖到地图树上时把右栏挤出窗口。
        node.width = px((grip.1.initial_width - dx)
            .min(grip.1.available_width)
            .max(MIN_WIDTH));
    }
    Ok(())
}
