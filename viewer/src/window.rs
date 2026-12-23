use bevy::prelude::*;
use bevy::window::{MonitorSelection, WindowPosition, WindowResolution};

/// 每次启动都在主显示器居中创建窗口，不恢复上次的大小和位置。
pub(super) fn primary() -> WindowPlugin {
    WindowPlugin {
        primary_window: Some(Window {
            title: "Viewer".into(),
            resolution: WindowResolution::new(1920, 1080),
            position: WindowPosition::Centered(MonitorSelection::Primary),
            ..default()
        }),
        ..default()
    }
}
