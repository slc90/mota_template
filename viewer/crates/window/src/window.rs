use bevy::prelude::*;
use bevy::window::{MonitorSelection, WindowPosition, WindowResolution};
use bevy_widgetry::{
    text::WidgetryText,
    window::{WidgetryWindowTitle, prepare_native_window},
};

/// 打开带完整窗口控件的 Viewer，返回工作区容器。
pub fn open(world: &mut World) -> Result<Entity> {
    let title = bsn_list! {
        WidgetryWindowTitle WidgetryText Pickable::IGNORE
        Node { margin: UiRect::left(px(16)) }
    };
    let content = mota_window::open(world, default(), title)?;
    world.entity_mut(content).insert(Name::new("ViewerContent"));
    Ok(content)
}

/// 每次启动都在主显示器居中创建窗口，不恢复上次的大小和位置。
pub fn primary() -> WindowPlugin {
    WindowPlugin {
        primary_window: Some(prepare_native_window(Window {
            title: "Viewer".into(),
            resolution: WindowResolution::new(1920, 1080),
            position: WindowPosition::Centered(MonitorSelection::Primary),
            ..default()
        })),
        ..default()
    }
}
