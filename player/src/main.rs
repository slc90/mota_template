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
    if headless() {
        eprintln!("{reason}");
        return;
    }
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

    if headless() {
        if !cfg!(all(feature = "dev", debug_assertions)) || !config.brp_enabled {
            return Err("无窗口运行需要启用开发构建的 BRP".into());
        }
        app.insert_resource(player_lifecycle::Headless)
            .add_plugins(
                MinimalPlugins.set(bevy::app::ScheduleRunnerPlugin::run_loop(
                    std::time::Duration::from_millis(16),
                )),
            )
            .add_plugins((
                bevy::log::LogPlugin::default(),
                bevy::input::InputPlugin,
                AssetPlugin::default(),
                bevy::scene::ScenePlugin,
            ))
            // BRP 模拟键盘需要事件队列，无需创建窗口。
            .add_message::<bevy::window::WindowEvent>()
            .add_message::<bevy::window::WindowCloseRequested>();
    } else {
        install_graphics(&mut app, config.scale_factor)?;
    }
    app.add_plugins((
        player_keyboard::KeyboardPlugin,
        player_lifecycle::LifecyclePlugin,
        player_movement::MovementPlugin,
        mota_game_world::UndoPlugin,
        player_title_screen::install_input,
        player_settings::install_input,
        player_game_menu::install_input,
        player_status_bar::install_input,
        player_floor_travel::install_input,
        player_monster_handbook::install_input,
        player_shop::install_input,
        player_dialogue::install_input,
        player_game_over::install_input,
    ));
    app.add_systems(Last, mota_game_world::clear.run_if(on_message::<AppExit>));
    player_cutscene::install(&mut app, Some(&mota_game_flows::OPENING));
    player_saves::install(&mut app, &std::env::current_exe()?);
    mota_game_flows::install_events(&mut app)?;
    app.add_systems(
        Update,
        (|world: &mut World| world.run_schedule(mota_event::GameTick))
            .run_if(not(resource_equals(Screen::Replay)))
            .after(player_keyboard::ReadKeyboard)
            .before(player_lifecycle::MapActivity),
    );
    app.add_systems(
        mota_event::GameTick,
        finish_game
            .run_if(resource_equals(Screen::Playing))
            .in_set(player_lifecycle::MapActivity)
            .after(player_movement::FinishMovement),
    );
    app.add_systems(
        mota_event::GameTick,
        mota_travel::travel
            .in_set(player_lifecycle::MapActivity)
            .after(mota_event::AdvanceEvents)
            .before(player_movement::FinishMovement)
            .run_if(mota_travel::travel_pending),
    );
    app.add_systems(StartGame, mota_game_world::start.pipe(finish_start));
    #[cfg(all(feature = "dev", debug_assertions))]
    if config.brp_enabled {
        use bevy::ecs::reflect::ReflectMessage;
        use mota_ailments::Poison;
        use mota_ailments::Weakness;
        use mota_attributes::*;
        use mota_battle::MonsterDefeated;
        use mota_control::HeroControl;
        use mota_control::MenuAccess;
        use mota_dialogue::DialogueQueue;
        use mota_interaction::Interact;
        use mota_inventory::Inventory;
        use mota_shop_rules::ShopPurchases;
        use mota_travel::PendingTravel;

        // 开发时通过 BRP 观察本局状态，并按实例句柄发起地图交互。
        app.register_type::<player_config::PlayerConfig>()
            .register_type::<mota_game_audio::BackgroundMusic>()
            .register_type::<mota_characters::Facing>()
            .register_type::<mota_object::Passage>()
            .register_type::<mota_characters::StepDuration>()
            .register_type::<mota_movement::DirectionKeys>()
            .register_type::<mota_interaction::StepInteractions>()
            .register_type::<mota_movement::WalkStep>()
            .register_type::<mota_map_render::SpriteOffset>()
            .register_type::<mota_characters::Hero>()
            .register_type::<mota_characters::Joined>()
            .register_type::<mota_characters::Warrior>()
            .register_type::<mota_characters::Maiden>()
            .register_type::<mota_monsters::Monster>()
            .register_type::<mota_shops::GoldShop>()
            .register_type::<ShopPurchases>()
            .register_type::<mota_shop_rules::ShopVisit>()
            .register_type::<mota_shop_rules::TradeVisit>()
            .register_type::<Level>()
            .register_type::<Health>()
            .register_type::<Attack>()
            .register_type::<Defense>()
            .register_type::<Shield>()
            .register_type::<Experience>()
            .register_type::<Gold>()
            .register_type::<Poison>()
            .register_type::<Weakness>()
            .register_type::<mota_ailments::Slowness>()
            .register_type::<mota_ailments::Curse>()
            .register_type::<mota_battle::Hatred>()
            .register_type::<mota_battle::BattleSkills>()
            .register_type::<mota_battle::MonsterProgress>()
            .register_type::<Inventory>()
            .register_type::<mota_inventory::Equipped>()
            .register_type::<mota_maps::Destination>()
            .register_type::<mota_travel::Visited>()
            .register_type::<HeroControl>()
            .register_type::<MenuAccess>()
            .register_type::<DialogueQueue>()
            .register_type::<mota_dialogue::Journal>()
            .register_type::<PendingTravel>()
            .register_type::<MonsterDefeated>()
            .register_type_data::<MonsterDefeated, ReflectMessage>()
            .register_type::<Interact>()
            .register_type_data::<Interact, ReflectMessage>();
        app.add_plugins(mota_game_world::RecordingPlugin);
        app.add_plugins(player_brp::PlayerBrpPlugin {
            port: config.brp_port,
            render_port: config.brp_render_port,
        });
    }
    app.insert_resource(config);
    Ok(app.run())
}

fn finish_game(
    book: Res<mota_dialogue::Journal>,
    hero: Single<
        (
            &mota_control::HeroControl,
            Has<mota_game_world::AutoUndoDefeat>,
        ),
        With<mota_characters::Hero>,
    >,
    mut screen: ResMut<Screen>,
    mut commands: Commands,
) {
    let (control, auto_undo) = *hero;
    if auto_undo {
        commands.queue(player_saves::undo);
    } else if *control == mota_control::HeroControl::Defeated || book.ending.is_some() {
        *screen = Screen::GameOver;
    }
}

fn finish_start(In(result): In<Result>, world: &mut World) {
    world.insert_resource(Screen::Title(player_lifecycle::TitleChoice::Start));
    match result {
        Ok(()) => {
            if !world.contains_resource::<player_lifecycle::Headless>() {
                let root = world.resource::<mota_map_index::CurrentMap>().0;
                if let Err(err) = mota_map_render::show_map(world, root) {
                    mota_game_world::clear(world);
                    show_failure(&format!("无法显示起始地图：{err}"));
                    return;
                }
            }
            world.insert_resource(Screen::Playing);
        }
        Err(error) => show_failure(&format!("无法开始游戏：{error}")),
    }
}

fn headless() -> bool {
    std::env::args_os().any(|arg| arg == "--headless")
}
fn install_graphics(app: &mut App, scale: f32) -> Result {
    player_window::install(app, scale)?;
    const ICON: &[u8] = include_bytes!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/",
        env!("PLAYER_ICON")
    ));
    app.add_plugins(
        bevy_widgetry_window::native_icon_plugin(ICON, env!("PLAYER_ICON"))
            .map_err(bevy_widgetry_window::WindowFailure::into_bevy_error)?,
    );
    mota_map_render::prepare_sprite_shader(app.world())?;
    app.add_plugins((
        player_audio::PlaybackPlugin,
        mota_image::ImagePlugin,
        mota_image::ProjectImagePlugin,
        mota_atlas::ProjectAtlasPlugin,
        mota_map_render::MapRenderPlugin,
        player_title_screen::TitleScreenPlugin,
        player_replay::ReplayPlugin,
        player_game_menu::GameMenuPlugin,
        player_floor_travel::FloorTravelPlugin,
        player_map_scene::MapScenePlugin,
        player_map_overlay::MapOverlayPlugin,
        player_shop::ShopPlugin,
        player_dialogue::DialoguePlugin,
        player_game_over::GameOverPlugin,
        player_status_bar::StatusBarPlugin,
    ));
    app.add_plugins(player_cutscene::CutscenePlugin);
    app.configure_sets(
        Update,
        mota_map_render::AnimateMap.in_set(player_lifecycle::MapActivity),
    );
    Ok(())
}
