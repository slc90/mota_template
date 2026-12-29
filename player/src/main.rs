//! 魔塔游戏入口。
#![windows_subsystem = "windows"]

use bevy::prelude::*;
use player_lifecycle::{Screen, StartGame};
use std::{panic, process::ExitCode};

fn main() -> ExitCode {
    // 窗口或图形设备初始化可能在 Bevy 启动系统运行前就失败。
    match panic::catch_unwind(run) {
        Ok(Ok(AppExit::Success)) => return ExitCode::SUCCESS,
        Ok(Ok(AppExit::Error(code))) => return ExitCode::from(code.get()),
        Ok(Err(error)) => show_failure(&error.to_string()),
        Err(payload) => {
            let reason = payload
                .downcast_ref::<String>()
                .map(String::as_str)
                .or_else(|| payload.downcast_ref::<&str>().copied())
                .unwrap_or("游戏引擎发生未知错误");
            show_failure(reason);
        }
    }
    ExitCode::FAILURE
}

fn show_failure(reason: &str) {
    tracing::error!(error = reason, "Player 运行失败");
    // Bevy 错误的第一行是原因，后续诊断信息留在日志中。
    let message = match reason.lines().find(|line| !line.trim().is_empty()) {
        Some(line) if line.starts_with("Unable to find a GPU") => {
            "找不到可用的图形设备，请检查显卡驱动。"
        }
        Some(line) => line,
        None => "游戏引擎发生未知错误",
    };
    rfd::MessageDialog::new()
        .set_level(rfd::MessageLevel::Error)
        .set_title("Player 运行失败")
        .set_description(message)
        .show();
}

fn run() -> Result<AppExit> {
    let config = player_config::PlayerConfig::load_for_executable(&std::env::current_exe()?)?;
    let mut app = App::new();
    player_window::install(&mut app, config.scale_factor)?;
    mota_map_render::prepare_sprite_shader(app.world())?;
    app.add_plugins((
        mota_image::ImagePlugin,
        mota_project::ProjectImagePlugin,
        mota_project::ProjectAtlasPlugin,
        mota_map_render::MapRenderPlugin,
        player_keyboard::KeyboardPlugin,
        player_lifecycle::LifecyclePlugin,
        player_action_router::ActionRouterPlugin,
        player_movement::MovementPlugin,
        player_title_screen::TitleScreenPlugin,
        player_game_menu::GameMenuPlugin,
        player_floor_travel::FloorTravelPlugin,
        player_play_view::PlayViewPlugin,
        player_map_damage::MapDamagePlugin,
    ));
    app.configure_sets(
        Update,
        mota_map_render::AnimateMap.in_set(player_lifecycle::MapActivity),
    );
    mota_project::install_events(&mut app)?;
    app.add_systems(
        Update,
        finish_game
            .in_set(player_lifecycle::MapActivity)
            .after(mota_event::AdvanceEvents),
    );
    app.add_systems(
        Update,
        player_map_scene::travel
            .in_set(player_lifecycle::MapActivity)
            .after(mota_event::AdvanceEvents)
            .before(player_movement::FinishMovement)
            .before(mota_map_render::AnimateMap)
            .run_if(player_map_scene::travel_pending),
    );
    app.add_systems(StartGame, player_new_game::start.pipe(finish_start));
    #[cfg(all(feature = "dev", debug_assertions))]
    if config.brp_enabled {
        use bevy::ecs::reflect::ReflectMessage;
        use mota_project::attributes::*;
        use mota_project::game::{
            DialogueQueue, HeroControl, Interact, Inventory, MenuAccess, MonsterDefeated,
            PendingTravel, Poison, ShopPurchases, Weakness,
        };

        // 开发时通过 BRP 观察本局状态，并按实例句柄发起地图交互。
        app.register_type::<mota_project::Facing>()
            .register_type::<mota_project::Passage>()
            .register_type::<mota_project::StepDuration>()
            .register_type::<mota_project::game::DirectionKeys>()
            .register_type::<mota_project::game::StepInteractions>()
            .register_type::<player_movement::WalkStep>()
            .register_type::<mota_map_render::SpriteOffset>()
            .register_type::<mota_project::Hero>()
            .register_type::<mota_project::Monster>()
            .register_type::<mota_project::GoldShop>()
            .register_type::<ShopPurchases>()
            .register_type::<Level>()
            .register_type::<Health>()
            .register_type::<Attack>()
            .register_type::<Defense>()
            .register_type::<Shield>()
            .register_type::<Experience>()
            .register_type::<Gold>()
            .register_type::<Poison>()
            .register_type::<Weakness>()
            .register_type::<Inventory>()
            .register_type::<mota_project::Destination>()
            .register_type::<mota_project::game::Visited>()
            .register_type::<HeroControl>()
            .register_type::<MenuAccess>()
            .register_type::<DialogueQueue>()
            .register_type::<PendingTravel>()
            .register_type::<MonsterDefeated>()
            .register_type_data::<MonsterDefeated, ReflectMessage>()
            .register_type::<Interact>()
            .register_type_data::<Interact, ReflectMessage>();
        app.add_plugins(player_brp::PlayerBrpPlugin {
            port: config.brp_port,
            render_port: config.brp_render_port,
        });
    }
    Ok(app.run())
}

fn finish_game(
    hero: Single<&mota_project::game::HeroControl, With<mota_project::Hero>>,
    mut screen: ResMut<Screen>,
) {
    if **hero == mota_project::game::HeroControl::Defeated {
        *screen = Screen::GameOver;
    }
}

fn finish_start(In(result): In<Result>, world: &mut World) {
    match result {
        Ok(()) => world.insert_resource(Screen::Playing),
        Err(error) => show_failure(&format!("无法开始游戏：{error}")),
    }
}
