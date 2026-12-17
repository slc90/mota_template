use crate::{data::Tower, game::Game, lumi, save};
use bevy::{app::ScheduleRunnerPlugin, prelude::*};
use std::time::Duration;

pub fn start() -> Result<(), String> {
    save::find_root()?;
    let flag = |s: &str| std::env::args().any(|v| v == s);
    let debug = flag("--debug-brp");
    let remote = debug || flag("--lumi") || flag("--headless");
    let port = std::env::args()
        .find_map(|arg| arg.strip_prefix("--port=")?.parse::<u16>().ok())
        .unwrap_or(15841);
    let mut app = App::new();
    let mut g = Game::new(Tower::load()?, remote, debug || !remote);
    if flag("--viewer") && g.author {
        g.open(crate::game::Page::View);
    }
    app.insert_resource(g);
    app.add_plugins(MinimalPlugins.set(ScheduleRunnerPlugin::run_loop(Duration::from_millis(20))));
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
