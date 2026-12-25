//! 魔塔工程查看器的启动入口，负责加载配置和装配插件。

mod config;
mod window;

use bevy::{log::LogPlugin, prelude::*};
use bevy_brp_runtime::BrpRuntimePlugin;
use bevy_widgetry::app_logging::{AppLogging, log_plugin, safe_diagnostic};
use bevy_widgetry::ui_scale::{WidgetryUiScale, WidgetryUiScalePlugin};
// 保留对公共动态库的链接，即使入口没有直接调用它的接口。
use mota_runtime as _;
use std::process::ExitCode;

fn main() -> ExitCode {
    match run() {
        Ok(AppExit::Success) => ExitCode::SUCCESS,
        Ok(AppExit::Error(code)) => ExitCode::from(code.get()),
        Err(error) => {
            // 配置或日志初始化失败时，主窗口和日志系统可能都还不可用。
            let message = safe_diagnostic(format_args!("{error:?}")).to_string();
            eprintln!("{message}");
            rfd::MessageDialog::new()
                .set_level(rfd::MessageLevel::Error)
                .set_title("Viewer 运行失败")
                .set_description(message)
                .show();
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<AppExit> {
    // 路径以 Viewer.exe 为基准，保证从不同工作目录启动时读取同一份配置。
    let exe = std::env::current_exe()?;
    let path = exe.with_file_name("viewer_config").join("config.ron");
    let config = config::ViewerConfig::load(&path).map_err(|error| {
        std::io::Error::new(
            error.kind(),
            format!("无法加载 {}：{error}", path.display()),
        )
    })?;
    let scale =
        WidgetryUiScale::new(config.scale_factor).map_err(|failure| failure.into_bevy_error())?;
    let logs = exe.with_file_name("logs");
    let logging = AppLogging::new(logs).map_err(|failure| failure.into_bevy_error())?;
    let mut app = App::new();
    let guard = logging.install(&mut app);
    // 在主窗口创建前注册缩放逻辑，并由 Widgetry 统一接管日志。
    app.add_plugins(log_plugin())
        .insert_resource(scale)
        .add_plugins(WidgetryUiScalePlugin)
        .add_plugins(
            DefaultPlugins
                .build()
                .disable::<LogPlugin>()
                .set(window::primary()),
        );
    if config.brp_enabled {
        app.add_plugins(BrpRuntimePlugin::with_port(config.brp_port));
    }
    tracing::debug!(
        scale_factor = scale.get(),
        brp_enabled = config.brp_enabled,
        brp_port = config.brp_port,
        "已加载 Viewer 配置"
    );
    app.add_plugins((
        bevy_widgetry::window::WidgetryWindowPlugin,
        mota_image::ImagePlugin,
        mota_project::ProjectImagePlugin,
        viewer_map_view::MapViewPlugin,
    ));
    let exit = app.run();
    // 等待后台日志写入完成，让写入失败也能反映到进程退出状态。
    guard.finish()?;
    Ok(exit)
}
