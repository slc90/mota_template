//! 魔塔工程查看器的启动入口，负责加载配置和装配插件。

mod workspace;

use bevy::{log::LogPlugin, prelude::*};
use bevy_brp_runtime::BrpRuntimePlugin;
use bevy_widgetry::app_logging::{AppLogging, log_plugin, safe_diagnostic};
use bevy_widgetry::ui_scale::{WidgetryUiScale, WidgetryUiScalePlugin};
// 保留对公共动态库的链接，即使入口没有直接调用它的接口。
use mota_runtime as _;
use std::process::ExitCode;
use viewer_config::ViewerConfig;

fn main() -> ExitCode {
    if std::env::args_os()
        .nth(1)
        .is_some_and(|arg| arg == "--check-assets")
    {
        return if mota_asset_catalog::check().is_some() {
            ExitCode::SUCCESS
        } else {
            ExitCode::FAILURE
        };
    }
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
    let exe = std::env::current_exe()?;
    let config = ViewerConfig::load_for_executable(&exe)?;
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
                .set(viewer_window::renderer()?)
                .set(mota_image::asset_plugin()?)
                .set(viewer_window::primary()),
        );
    mota_map_render::prepare_sprite_shader(app.world())?;
    if config.brp_enabled {
        app.add_plugins(BrpRuntimePlugin::with_ports(
            config.brp_port,
            config.brp_render_port,
        ));
    }
    tracing::debug!(
        scale_factor = scale.get(),
        brp_enabled = config.brp_enabled,
        brp_port = config.brp_port,
        brp_render_port = config.brp_render_port,
        "已加载 Viewer 配置"
    );
    app.insert_resource(mota_image::pictures())
        .add_plugins((
            bevy_widgetry::window::WidgetryWindowPlugin,
            mota_atlas::ProjectAtlasPlugin,
            viewer_map_view::MapViewPlugin,
            viewer_event_view::EventViewPlugin,
            viewer_asset_view::AssetViewPlugin,
            viewer_database_view::DatabaseViewPlugin,
        ))
        .add_plugins(workspace::install)
        .add_systems(PostStartup, open_viewer);
    let exit = app.run();
    // 等待后台日志写入完成，让写入失败也能反映到进程退出状态。
    guard.finish()?;
    Ok(exit)
}

fn open_viewer(world: &mut World) -> Result {
    let maps = mota_maps::maps();
    let index = mota_map_index::MapIndex::build(world, &maps)?;
    let flows = mota_game_flows::events()?.inspect(world)?;
    let catalog = viewer_event_catalog::EventCatalog::new(flows, &index)?;
    world.insert_resource(maps);
    world.insert_resource(index);
    world.insert_resource(catalog);
    let content = viewer_window::open(world)?;
    workspace::mount(world, content)
}
