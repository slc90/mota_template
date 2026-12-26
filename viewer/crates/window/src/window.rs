use bevy::prelude::*;
use bevy::window::{MonitorSelection, WindowPosition, WindowResolution};
use bevy::{render::RenderPlugin, tasks::block_on};
use bevy_widgetry::window::{WindowFailure, prepare_native_window, transparent_render_creation};

/// 在原生窗口创建前配置 Widgetry 所需的透明呈现方式。
pub fn renderer() -> Result<RenderPlugin> {
    Ok(RenderPlugin {
        render_creation: block_on(transparent_render_creation())
            .map_err(WindowFailure::into_bevy_error)?,
        ..default()
    })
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
