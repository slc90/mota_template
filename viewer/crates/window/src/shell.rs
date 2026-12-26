use bevy::{
    camera::visibility::RenderLayers, prelude::*, ui::IsDefaultUiCamera, window::PrimaryWindow,
};
use bevy_widgetry::{
    text::WidgetryText,
    window::{WidgetryWindowBackground, WidgetryWindowTitle, widgetry_window},
};

#[derive(Component)]
struct Content;

/// 将 Widgetry 外框绑定到主窗口，返回标题栏下方的内容容器。
pub fn open(world: &mut World) -> Result<Entity> {
    let native = world
        .query_filtered::<Entity, With<PrimaryWindow>>()
        .single(world)?;
    let camera = world
        .spawn((
            Name::new("Viewer UI"),
            Camera2d,
            IsDefaultUiCamera,
            RenderLayers::none(),
        ))
        .id();
    let title = bsn_list! {
        WidgetryWindowTitle WidgetryText Pickable::IGNORE
        Node { margin: UiRect::left(px(16)) }
    };
    let content = bsn_list! {
        template(|_| Ok(Content))
        Name("ViewerContent")
        Node { flex_grow: 1.0, min_height: px(0), min_width: px(0), overflow: Overflow::clip(),
            border_radius: BorderRadius::bottom(px(8)) }
    };
    world.spawn_scene(widgetry_window(
        native,
        camera,
        default(),
        WidgetryWindowBackground::Theme,
        default(),
        title,
        content,
    ))?;
    Ok(world
        .query_filtered::<Entity, With<Content>>()
        .single(world)?)
}
