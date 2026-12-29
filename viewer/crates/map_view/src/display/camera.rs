use super::Canvas;
use crate::state::OpenMap;
use bevy::{
    camera::RenderTarget,
    input::mouse::MouseScrollPixelsPerLine,
    prelude::*,
    render::render_resource::{Extent3d, TextureFormat},
    window::PrimaryWindow,
};
use mota_grid::MapSize;
use mota_map_render::CellSize;

#[derive(Component)]
pub(super) struct MapCamera;

#[derive(Resource)]
pub(super) struct View {
    map_center: Vec2,
    center: Vec2,
    pub zoom: f32,
}

impl Default for View {
    fn default() -> Self {
        Self {
            map_center: Vec2::ZERO,
            center: Vec2::ZERO,
            zoom: 1.,
        }
    }
}

impl View {
    pub fn world_at(&self, offset: Vec2) -> Vec2 {
        self.center + offset / self.zoom
    }

    pub fn offset_of(&self, world: Vec2) -> Vec2 {
        (world - self.center) * self.zoom
    }

    pub fn reset(&mut self) {
        self.center = self.map_center;
        self.zoom = 1.;
    }

    pub fn zoom_by(&mut self, steps: f32, offset: Vec2) {
        // 每四档翻倍。保持缩放前后锚点的世界坐标不变。
        let zoom = (self.zoom * (steps / 4.).exp2()).clamp(0.125, 8.);
        self.center += offset * (self.zoom.recip() - zoom.recip());
        self.zoom = zoom;
    }
}

pub(super) fn open(
    map: Res<OpenMap>,
    sizes: Query<&MapSize>,
    side: Res<CellSize>,
    mut view: ResMut<View>,
) -> Result {
    let size = sizes.get(map.root)?;
    view.map_center = Vec2::new(size.width as f32, size.height as f32) * side.0 * 0.5;
    view.reset();
    Ok(())
}

pub(super) fn focus(
    selected: Res<crate::state::SelectedCell>,
    side: Res<CellSize>,
    mut view: ResMut<View>,
) {
    if let (Some(cell), Some(_)) = (&selected.position, selected.focus) {
        view.center = (Vec2::new(cell.x as f32, cell.y as f32) + Vec2::splat(0.5)) * side.0;
    }
}

pub(crate) fn spawn(world: &mut World) -> Handle<Image> {
    // 图像完全由地图相机写入，调整大小时无需保留上一帧的像素。
    let mut image = Image::new_target_texture(1, 1, TextureFormat::Bgra8UnormSrgb, None);
    image.data = None;
    image.copy_on_resize = false;
    let handle = world.resource_mut::<Assets<Image>>().add(image);
    world.spawn((
        Name::new("MapCamera"),
        Camera2d,
        MapCamera,
        RenderTarget::Image(handle.clone().into()),
        Camera {
            is_active: false,
            order: -1,
            clear_color: ClearColorConfig::Custom(Color::srgb_u8(19, 23, 32)),
            ..default()
        },
    ));
    handle
}

pub(super) fn pan(
    event: On<PointerDrag>,
    window: Single<&Window, With<PrimaryWindow>>,
    mut view: ResMut<View>,
) {
    if event.original_event_target() != event.entity || event.button != PointerButton::Middle {
        return;
    }
    let delta = event.delta * Vec2::new(1., -1.) * window.scale_factor() / view.zoom;
    view.center -= delta;
}

pub(super) fn zoom(
    event: On<PointerScroll>,
    window: Single<&Window, With<PrimaryWindow>>,
    canvas: Single<&UiGlobalTransform, With<Canvas>>,
    ratio: Res<MouseScrollPixelsPerLine>,
    mut view: ResMut<View>,
) {
    if event.original_event_target() != event.entity {
        return;
    }
    let offset = pointer_offset(event.pointer.position, &window, &canvas);
    view.zoom_by(event.to_lines(&ratio).y, offset);
}

pub(super) fn pointer_offset(position: Vec2, window: &Window, canvas: &UiGlobalTransform) -> Vec2 {
    (position * window.scale_factor() - canvas.translation) * Vec2::new(1., -1.)
}

pub(super) fn sync(
    canvas: Single<&ComputedNode, With<Canvas>>,
    camera: Single<(&RenderTarget, &mut Camera, &mut Transform, &mut Projection), With<MapCamera>>,
    mut images: ResMut<Assets<Image>>,
    view: Res<View>,
) -> Result {
    let (target, mut camera, mut transform, mut projection) = camera.into_inner();
    let size = canvas.size().round().as_uvec2();
    let active = size.min_element() > 0;
    if camera.is_active != active {
        camera.is_active = active;
    }
    if !active {
        return Ok(());
    }
    let handle = target.as_image().ok_or("地图相机缺少画布纹理")?;
    if images.get(handle).is_none_or(|image| image.size() != size) {
        images
            .get_mut(handle)
            .ok_or("地图画布纹理已失效")?
            .resize(Extent3d {
                width: size.x,
                height: size.y,
                ..default()
            });
        projection.set_changed();
    }
    if transform.translation.truncate() != view.center {
        transform.translation = view.center.extend(transform.translation.z);
    }
    // 纹理尺寸已经是物理像素，原比例下每个世界单位对应一个纹素。
    let scale = view.zoom.recip();
    if let Projection::Orthographic(ortho) = projection.bypass_change_detection()
        && ortho.scale != scale
    {
        ortho.scale = scale;
        projection.set_changed();
    }
    Ok(())
}
