use bevy::{
    camera::{RenderTarget, ScalingMode, Viewport},
    prelude::*,
    render::render_resource::TextureFormat,
    window::{
        EnabledButtons, ExitCondition, MonitorSelection, PrimaryWindow, WindowPosition,
        WindowResolution,
    },
};
use bevy_widgetry::window::{
    WidgetryWindowControlsConfig, WidgetryWindowPlugin, prepare_native_window,
};

/// 游玩画面和菜单共用的左栏宽度（逻辑像素）。
pub const SIDEBAR_WIDTH: f32 = 320.;
/// 右栏为正方形，边长与游戏画布高度相等（逻辑像素）。
pub const MAP_SIDE: f32 = 960.;
const WIDTH: f32 = SIDEBAR_WIDTH + MAP_SIDE;
// Widgetry 的标题栏和单侧边框占用的逻辑像素。
const TITLE_BAR: f32 = 36.;
const BORDER: f32 = 1.;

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

    /// 地图只绘制在右栏，视野边长以世界单位指定。
    pub fn map_camera(&self, extent: f32, color: Color) -> impl Bundle + use<> {
        self.camera(Vec2::splat(extent), Some(self.map_viewport.clone()), color)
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

/// 安装固定尺寸的游戏窗口，关闭请求交给游戏生命周期处理。
pub fn install(app: &mut App, scale_factor: f32) -> Result {
    let mut resolution = WindowResolution::default().with_scale_factor_override(scale_factor);
    resolution.set(WIDTH + 2. * BORDER, MAP_SIDE + TITLE_BAR + 2. * BORDER);
    let window = prepare_native_window(Window {
        title: "魔塔".into(),
        resolution,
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
    .add_systems(PreStartup, open);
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
    )?;
    let window = world
        .query_filtered::<&Window, With<PrimaryWindow>>()
        .single(world)?;
    let scale = window.scale_factor();
    let size = (Vec2::new(WIDTH, MAP_SIDE) * scale).round().as_uvec2();
    let left = (SIDEBAR_WIDTH * scale).round() as u32;
    let map_viewport = Viewport {
        physical_position: UVec2::new(left, 0),
        physical_size: UVec2::new(size.x - left, size.y),
        ..default()
    };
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
