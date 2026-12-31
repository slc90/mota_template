use bevy::{
    camera::visibility::RenderLayers, prelude::*, ui::IsDefaultUiCamera, window::PrimaryWindow,
};
use bevy::{render::RenderPlugin, tasks::block_on};
use bevy_widgetry::window::{
    WidgetryWindowBackground, WidgetryWindowControlsConfig, WindowFailure,
    transparent_render_creation, widgetry_window,
};

/// 在原生窗口创建前配置 Widgetry 所需的透明呈现方式。
pub fn renderer() -> Result<RenderPlugin> {
    Ok(RenderPlugin {
        render_creation: block_on(transparent_render_creation())
            .map_err(WindowFailure::into_bevy_error)?,
        ..default()
    })
}

#[derive(Component)]
struct Content;

/// 将应用提供的标题栏内容放在窗口控制按钮左侧，返回标题栏下方的内容容器。
pub fn open(
    world: &mut World,
    controls: WidgetryWindowControlsConfig,
    title_bar: impl SceneList,
) -> Result<Entity> {
    let native = world
        .query_filtered::<Entity, With<PrimaryWindow>>()
        .single(world)?;
    let camera = world
        .spawn((
            Name::new("Window UI"),
            Camera2d,
            IsDefaultUiCamera,
            RenderLayers::none(),
        ))
        .id();
    let content = bsn_list! {
        template(|_| Ok(Content))
        Node { flex_grow: 1.0, min_height: px(0), min_width: px(0), overflow: Overflow::clip(),
            border_radius: BorderRadius::bottom(px(8)) }
    };
    world.spawn_scene(widgetry_window(
        native,
        camera,
        controls,
        WidgetryWindowBackground::Theme,
        default(),
        title_bar,
        content,
    ))?;
    Ok(world
        .query_filtered::<Entity, With<Content>>()
        .single(world)?)
}
