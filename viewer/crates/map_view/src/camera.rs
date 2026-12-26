use bevy::{
    camera::RenderTarget,
    prelude::*,
    render::render_resource::{Extent3d, TextureFormat},
    window::PrimaryWindow,
};

#[derive(Component)]
pub(super) struct Canvas;

#[derive(Component)]
pub(super) struct MapCamera;

#[derive(Resource, Default)]
pub(super) struct View {
    center: Vec2,
}

impl View {
    pub fn open(&mut self, center: Vec2) {
        self.center = center;
    }
}

pub(super) fn spawn(world: &mut World) -> Handle<Image> {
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
    let delta = event.delta * Vec2::new(1., -1.) * window.scale_factor();
    view.center -= delta;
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
    Ok(())
}
