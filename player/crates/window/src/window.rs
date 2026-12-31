use crate::title_bar;
use bevy::{
    camera::{RenderTarget, ScalingMode, Viewport},
    prelude::*,
    render::render_resource::{Extent3d, TextureFormat},
    window::{
        EnabledButtons, ExitCondition, MonitorSelection, PrimaryWindow, WindowPosition,
        WindowResolution,
    },
};
use bevy_widgetry::window::{
    WidgetryWindowControlsConfig, WidgetryWindowPlugin, prepare_native_window,
};
use player_config::PlayerConfig;

/// 游玩画面的状态栏宽度（逻辑像素）。
pub const SIDEBAR_WIDTH: f32 = 320.;
/// 中间地图区域为正方形，边长与游戏画布高度相等（逻辑像素）。
pub const MAP_SIDE: f32 = 960.;
const WIDTH: f32 = 2. * SIDEBAR_WIDTH + MAP_SIDE;
// Widgetry 的标题栏和单侧边框占用的逻辑像素。
const TITLE_BAR: f32 = 36.;
const BORDER: f32 = 1.;

#[derive(Component)]
struct MapViewport;

/// 将标题画面或当前楼层绘制到标题栏下方，菜单挂在同一内容区。
#[derive(Resource)]
pub struct GameCanvas {
    /// 承载游戏画面及其叠加内容的节点。
    pub root: Entity,
    image: Handle<Image>,
    map_viewport: Viewport,
}

impl GameCanvas {
    /// 标题背景铺满画布。
    pub fn background_camera(&self, color: Color) -> impl Bundle + use<> {
        self.camera(Vec2::new(WIDTH, MAP_SIDE), None, color)
    }

    /// 地图只绘制在中间区域，视野边长以世界单位指定。
    pub fn map_camera(&self, extent: f32, color: Color) -> impl Bundle + use<> {
        (
            MapViewport,
            self.camera(Vec2::splat(extent), Some(self.map_viewport.clone()), color),
        )
    }

    fn camera(
        &self,
        extent: Vec2,
        viewport: Option<Viewport>,
        color: Color,
    ) -> impl Bundle + use<> {
        (
            Camera2d,
            Camera {
                order: -1,
                viewport,
                clear_color: ClearColorConfig::Custom(color),
                ..default()
            },
            RenderTarget::Image(self.image.clone().into()),
            Projection::Orthographic(OrthographicProjection {
                scaling_mode: ScalingMode::Fixed {
                    width: extent.x,
                    height: extent.y,
                },
                ..OrthographicProjection::default_2d()
            }),
        )
    }
}

fn resolution(scale_factor: f32) -> WindowResolution {
    let mut resolution = WindowResolution::default().with_scale_factor_override(scale_factor);
    resolution.set(WIDTH + 2. * BORDER, MAP_SIDE + TITLE_BAR + 2. * BORDER);
    resolution
}

fn canvas_layout(scale: f32) -> (UVec2, Viewport) {
    let size = (Vec2::new(WIDTH, MAP_SIDE) * scale).round().as_uvec2();
    let left = (SIDEBAR_WIDTH * scale).round() as u32;
    let viewport = Viewport {
        physical_position: UVec2::new(left, 0),
        physical_size: UVec2::splat(size.y),
        ..default()
    };
    (size, viewport)
}

/// 窗口尺寸由玩家选择的缩放比例决定，关闭请求交给游戏生命周期处理。
pub fn install(app: &mut App, scale_factor: f32) -> Result {
    let window = prepare_native_window(Window {
        title: title_bar::TITLE.into(),
        resolution: resolution(scale_factor),
        position: WindowPosition::Centered(MonitorSelection::Primary),
        resizable: false,
        enabled_buttons: EnabledButtons {
            maximize: false,
            ..default()
        },
        ..default()
    });
    app.add_plugins(
        DefaultPlugins
            .set(mota_window::renderer()?)
            .set(WindowPlugin {
                primary_window: Some(window),
                close_when_requested: false,
                exit_condition: ExitCondition::DontExit,
                ..default()
            }),
    )
    .add_plugins(WidgetryWindowPlugin)
    .add_systems(PreStartup, open)
    .add_systems(
        Startup,
        title_bar::load_images.after(mota_image::LoadImages),
    )
    .add_systems(
        PostUpdate,
        resize
            .run_if(resource_changed::<PlayerConfig>)
            .before(bevy::camera::CameraUpdateSystems)
            .before(bevy::ui::UiSystems::Prepare),
    );
    Ok(())
}

fn open(world: &mut World) -> Result {
    let root = mota_window::open(
        world,
        WidgetryWindowControlsConfig {
            maximize_visible: false,
            resizable: false,
            double_click_maximize: false,
            ..default()
        },
        title_bar::content(),
    )?;
    let window = world
        .query_filtered::<&Window, With<PrimaryWindow>>()
        .single(world)?;
    let (size, map_viewport) = canvas_layout(window.scale_factor());
    let mut target = Image::new_target_texture(size.x, size.y, TextureFormat::Bgra8UnormSrgb, None);
    target.data = None;
    target.copy_on_resize = false;
    let image = world.resource_mut::<Assets<Image>>().add(target);
    world.entity_mut(root).insert((
        Name::new("GameCanvas"),
        ImageNode::new(image.clone()),
        Pickable::IGNORE,
    ));
    world.insert_resource(GameCanvas {
        root,
        image,
        map_viewport,
    });
    Ok(())
}

fn resize(
    config: Res<PlayerConfig>,
    mut window: Single<&mut Window, With<PrimaryWindow>>,
    mut canvas: ResMut<GameCanvas>,
    mut images: ResMut<Assets<Image>>,
    mut cameras: Query<&mut Camera, With<MapViewport>>,
) -> Result {
    let scale = config.scale_factor;
    if window.scale_factor() == scale {
        return Ok(());
    }
    window.resolution = resolution(scale);
    window.position = WindowPosition::Centered(MonitorSelection::Current);

    // 保留渲染目标句柄，标题背景和地图相机继续绘制到同一张画布。
    let (size, viewport) = canvas_layout(scale);
    images
        .get_mut(&canvas.image)
        .ok_or("找不到游戏画布的渲染目标")?
        .resize(Extent3d {
            width: size.x,
            height: size.y,
            depth_or_array_layers: 1,
        });
    for mut camera in &mut cameras {
        camera.viewport = Some(viewport.clone());
    }
    canvas.map_viewport = viewport;
    Ok(())
}
