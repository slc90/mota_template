use crate::{data::Tower, game::Game, lumi, save};
use bevy::{app::ScheduleRunnerPlugin, prelude::*};
use std::time::Duration;

pub fn start(viewer:bool) -> Result<(), String> {
    save::find_root()?;
    let flag = |s: &str| std::env::args().any(|v| v == s);
    let debug = flag("--debug-brp");
    let remote = debug || flag("--lumi") || flag("--headless");
    if flag("--hidden") && !remote {
        return Err("隐藏窗口需要 --lumi 或 --debug-brp 来操作".into());
    }
    let port = std::env::args()
        .find_map(|arg| arg.strip_prefix("--port=")?.parse::<u16>().ok())
        .unwrap_or(15841);
    let mut app = App::new();
    let campaign = std::env::args()
        .find_map(|v| v.strip_prefix("--tower=").map(str::to_string))
        .unwrap_or_else(|| "tower".into());
    let mut g = Game::new(Tower::load(&campaign)?, remote, debug || !remote);
    if debug {
        g.saves.0.push("debug");
    }
    if (viewer || flag("--viewer")) && g.author {
        g.open(crate::game::Page::View);
    }
    let hidden = flag("--hidden");
    let headless = flag("--headless");
    let silent = hidden || headless || flag("--silent");
    g.audio_enabled = !silent;
    g.muted = silent;
    app.insert_resource(g);
    if !headless || debug {
        app.insert_resource(crate::art::Art::load()?);
    }
    if headless {
        app.add_plugins(
            MinimalPlugins.set(ScheduleRunnerPlugin::run_loop(Duration::from_millis(20))),
        );
    } else {
        crate::desktop::install(&mut app, hidden, silent);
    }
    if remote {
        lumi::install(&mut app, port, debug);
    }
    app.add_systems(Update, |g: Res<Game>, mut exit: MessageWriter<AppExit>| {
        if g.quit {
            exit.write(AppExit::Success);
        }
    });
    app.run();
    Ok(())
}
