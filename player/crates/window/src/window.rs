use bevy::{
    camera::{RenderTarget, ScalingMode},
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

const SIDE: f32 = 720.;
// Widgetry 的标题栏和单侧边框占用的逻辑像素。
const TITLE_BAR: f32 = 36.;
const BORDER: f32 = 1.;

/// 将标题画面或当前楼层绘制到标题栏下方，菜单挂在同一内容区。
#[derive(Resource)]
pub struct GameCanvas {
    /// 承载游戏画面及其叠加内容的节点。
    pub root: Entity,
    image: Handle<Image>,
}

impl GameCanvas {
    /// 创建先于窗口 UI 渲染的相机，完整显示指定范围。
    pub fn camera(&self, extent: Vec2, clear_color: ClearColorConfig) -> impl Bundle + use<> {
        (
            Camera2d,
            Camera {
                order: -1,
                clear_color,
                ..default()
            },
            RenderTarget::Image(self.image.clone().into()),
            Projection::Orthographic(OrthographicProjection {
                scaling_mode: ScalingMode::AutoMin {
                    min_width: extent.x,
                    min_height: extent.y,
                },
                ..OrthographicProjection::default_2d()
            }),
        )
    }
}

/// 安装固定尺寸的游戏窗口，关闭请求交给游戏生命周期处理。
pub fn install(app: &mut App, scale_factor: f32) -> Result {
    let mut resolution = WindowResolution::default().with_scale_factor_override(scale_factor);
    resolution.set(SIDE + 2. * BORDER, SIDE + TITLE_BAR + 2. * BORDER);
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
    let size = (SIDE * window.scale_factor()).round() as u32;
    let mut target = Image::new_target_texture(size, size, TextureFormat::Bgra8UnormSrgb, None);
    target.data = None;
    target.copy_on_resize = false;
    let image = world.resource_mut::<Assets<Image>>().add(target);
    world.entity_mut(root).insert((
        Name::new("GameCanvas"),
        ImageNode::new(image.clone()),
        Pickable::IGNORE,
    ));
    world.insert_resource(GameCanvas { root, image });
    Ok(())
}
