use crate::{playback::Playback, view};
use bevy::prelude::*;
use mota_game_world::{Replay, Route};
use mota_map_index::CurrentMap;
use player_lifecycle::{MapActivity, Screen, TitleChoice};
use player_title_screen::OpenReplay;
use std::path::Path;

/// 标题入口和鼠标回放界面，只在有窗口的 Player 中装配。
pub struct ReplayPlugin;

impl Plugin for ReplayPlugin {
    fn build(&self, app: &mut App) {
        app.add_observer(choose)
            .add_systems(
                Update,
                (view::input, play)
                    .chain()
                    .run_if(resource_exists::<Playback>)
                    .after(player_keyboard::ReadKeyboard)
                    .before(MapActivity),
            )
            .add_systems(
                PostUpdate,
                view::sync
                    .run_if(resource_exists::<Playback>)
                    .before(bevy::ui::UiSystems::Prepare),
            );
    }
}

fn choose(_: On<OpenReplay>, mut commands: Commands) {
    commands.queue(|world: &mut World| {
        let mut picker = rfd::FileDialog::new()
            .set_title("播放录像")
            .add_filter("魔塔录像", &["mrep"]);
        if let Ok(exe) = std::env::current_exe() {
            picker = picker.set_directory(exe.with_file_name("replays"));
        }
        if let Some(path) = picker.pick_file()
            && let Err(error) = open(world, &path)
        {
            tracing::error!(path = %path.display(), %error, "无法打开录像");
            fail(world, &error.to_string());
        }
    });
}

fn open(world: &mut World, path: &Path) -> Result {
    let replay = Replay::read(path)?;
    Route::open(world, replay)?;
    mota_map_render::show_map(world, world.resource::<CurrentMap>().0)?;
    world.insert_resource(Playback::new());
    world.insert_resource(Screen::Replay);
    view::spawn(world);
    tracing::info!(path = %path.display(), steps = world.resource::<Route>().total(), "开始播放录像");
    Ok(())
}

fn play(world: &mut World) {
    if !world.contains_resource::<Playback>() {
        return;
    }
    let frame = *world.resource::<Time>();
    let result = world.resource_scope(|world, mut playback: Mut<Playback>| playback.update(world));
    // 每个 GameTick 只看到本次推进的时间。还原整帧时间供地图动画使用。
    world.insert_resource(frame);
    if let Err(error) = result {
        tracing::error!(step = world.resource::<Route>().completed(), %error, "回放失败");
        fail(world, &error.to_string());
        return;
    }
    let playback = world.resource::<Playback>();
    let speed = if playback.paused || playback.dragging {
        0.
    } else {
        playback.speed()
    };
    world
        .resource_mut::<Time<Virtual>>()
        .set_relative_speed(speed);
}

fn fail(world: &mut World, reason: &str) {
    close(world);
    rfd::MessageDialog::new()
        .set_level(rfd::MessageLevel::Error)
        .set_title("无法播放录像")
        .set_description(reason)
        .show();
}

pub(super) fn close(world: &mut World) {
    world.resource_mut::<Time<Virtual>>().set_relative_speed(1.);
    world.remove_resource::<Playback>();
    if let Ok(panel) = world
        .query_filtered::<Entity, With<view::Panel>>()
        .single(world)
    {
        world.despawn(panel);
    }
    world.insert_resource(mota_cutscene::Stage::default());
    mota_game_world::clear(world);
    world.insert_resource(Screen::Title(TitleChoice::Replay));
}
