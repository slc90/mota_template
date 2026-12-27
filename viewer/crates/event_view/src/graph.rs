mod layout;
mod paint;

use crate::{browser::Selection, ui};
use bevy::{input::mouse::MouseScrollPixelsPerLine, prelude::*, window::PrimaryWindow};
use bevy_widgetry::text::WidgetryText;
use layout::Layout;
use mota_map_index::MapIndex;
use viewer_event_catalog::{EventCatalog, ShowEvent};

#[derive(Component)]
struct Canvas;
#[derive(Component)]
pub(super) struct Stage;
#[derive(Component)]
struct Zoom;
#[derive(Component)]
pub(super) struct Heading;

#[derive(Resource)]
pub(super) struct View {
    layout: Option<Layout>,
    offset: Vec2,
    scale: f32,
    pub(super) focus: Option<usize>,
}
impl Default for View {
    fn default() -> Self {
        Self {
            layout: None,
            offset: Vec2::ZERO,
            scale: 1.,
            focus: Some(0),
        }
    }
}
pub(super) fn install(app: &mut App) {
    app.init_resource::<View>()
        .add_systems(PostUpdate, position.before(bevy::ui::UiSystems::Layout));
}

pub(super) fn canvas() -> impl Scene {
    bsn! {
        Name("EventWorkspace")
        Node {flex_direction:FlexDirection::Column,flex_grow:1.,flex_basis:px(0),min_width:px(0),overflow:Overflow::clip()}
        Children[
            Node{height:px(51),flex_shrink:0.,align_items:AlignItems::Center,justify_content:JustifyContent::SpaceBetween,
                padding:UiRect::horizontal(px(18)),column_gap:px(10)}
            BackgroundColor(Color::srgb_u8(25,30,41))
            Children[
                Text("事件流程") WidgetryText template(|_|Ok(Heading))
                TextFont{font_size:bevy::text::FontSize::Px(17.)}
                --
                Node{align_items:AlignItems::Center,column_gap:px(14),flex_shrink:0.}
                Children[
                    Text("100%") WidgetryText template(|_|Ok(Zoom)) TextFont{font_size:bevy::text::FontSize::Px(14.)}
                    --
                    @bevy_widgetry::button::WidgetryButton {
                        @children:{Some(Box::new(bsn_list!{
                            Text("适应画布") WidgetryText Pickable::IGNORE TextFont{font_size:bevy::text::FontSize::Px(14.)}
                        }) as Box<dyn SceneList>)}
                    }
                    Name("FitFlow") Node{height:px(32)} on(fit)
                ]
            ]
            --
            Name("FlowCanvas") template(|_|Ok(Canvas))
            Node {flex_grow:1.,min_height:px(0),overflow:Overflow::clip()}
            BackgroundColor(Color::srgb_u8(19,23,32))
            on(pan) on(zoom)
            Children[
                Name("FlowStage") template(|_|Ok(Stage)) Pickable::IGNORE
                Node{position_type:PositionType::Absolute,left:percent(50),top:percent(50),width:px(0),height:px(0)}
            ]
        ]
    }
}

pub(super) fn refresh(
    selection: Res<Selection>,
    catalog: Res<EventCatalog>,
    maps: Res<MapIndex>,
    stage: Single<Entity, With<Stage>>,
    mut title: Single<&mut Text, With<Heading>>,
    mut c: Commands,
    mut view: ResMut<View>,
) {
    c.entity(*stage).despawn_children();
    let Some(s) = selection.0 else {
        ui::text(&mut c, *stage, "暂无可见事件", 16., ui::MUTED);
        return;
    };
    let Some(entry) = catalog.get(s.event) else {
        return;
    };
    title.0 = entry.title.into();
    let layout = Layout::build(entry);
    paint::draw(&mut c, *stage, entry, s, &maps, &layout, &catalog);
    view.layout = Some(layout);
}

fn fit(_: On<bevy::ui_widgets::Activate>, mut view: ResMut<View>) {
    view.focus = Some(0);
}

fn position(
    mut view: ResMut<View>,
    canvas: Single<&ComputedNode, With<Canvas>>,
    mut stage: Single<&mut UiTransform, With<Stage>>,
    mut label: Single<&mut Text, With<Zoom>>,
) {
    let size = canvas.size() * canvas.inverse_scale_factor();
    if size.min_element() <= 0. || (!view.is_changed() && view.focus.is_none()) {
        return;
    }
    if let Some(focus) = view.focus.take()
        && let Some(layout) = view.layout.as_ref()
    {
        let scale = ((size - Vec2::splat(24.)) / layout.extent)
            .min_element()
            .clamp(0.35, 1.);
        let center = if focus == 0 {
            Vec2::new(0., layout.end.y * 0.5 - 12.)
        } else {
            layout.points[focus]
        };
        view.scale = if focus == 0 { scale } else { 1. };
        view.offset = -center * view.scale;
    }
    stage.translation = Val2::new(px(view.offset.x), px(view.offset.y));
    stage.scale = Vec2::splat(view.scale);
    label.0 = format!("{:.0}%", view.scale * 100.);
}

fn pan(
    e: On<PointerDrag>,
    mut view: ResMut<View>,
    canvas: Single<&ComputedNode, With<Canvas>>,
    window: Single<&Window, With<PrimaryWindow>>,
) {
    if e.button == PointerButton::Middle || e.button == PointerButton::Primary {
        view.offset += e.delta * window.scale_factor() * canvas.inverse_scale_factor();
    }
}
fn zoom(
    e: On<PointerScroll>,
    mut view: ResMut<View>,
    canvas: Single<(&ComputedNode, &UiGlobalTransform), With<Canvas>>,
    window: Single<&Window, With<PrimaryWindow>>,
    ratio: Res<MouseScrollPixelsPerLine>,
) {
    let pointer = (e.pointer.position * window.scale_factor() - canvas.1.translation)
        * canvas.0.inverse_scale_factor();
    let scale = (view.scale * (e.to_lines(&ratio).y / 5.).exp2()).clamp(0.2, 3.);
    view.offset = pointer - (pointer - view.offset) * (scale / view.scale);
    view.scale = scale;
}

fn select(
    e: On<PointerClick>,
    items: Query<&ShowEvent>,
    mut selection: ResMut<Selection>,
    mut view: ResMut<View>,
) -> Result {
    if e.button == PointerButton::Primary {
        let next = *items.get(e.entity)?;
        if selection.0 != Some(next) {
            selection.0 = Some(next);
            view.focus = None;
        }
    }
    Ok(())
}
