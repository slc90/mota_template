use crate::{
    core::*,
    data::Tower,
    game::{Game, Page},
    save,
};
use bevy::{app::ScheduleRunnerPlugin, prelude::*};
use std::{path::PathBuf, time::Duration};

pub fn start(viewer: bool) -> Result<(), String> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let flag = |s: &str| args.iter().any(|v| v == s);
    let option = |prefix: &str| {
        args.iter()
            .find_map(|v| v.strip_prefix(prefix).map(String::from))
    };
    let abs = |v: String| std::path::absolute(v).map_err(|e| e.to_string());
    let project = option("--project=")
        .or_else(|| {
            args.iter()
                .find(|s| !s.starts_with('-') && s.to_lowercase().ends_with(".mota"))
                .cloned()
        })
        .map(abs)
        .transpose()?;
    let movie = option("--replay=").map(abs).transpose()?;
    if let Err(e) = save::find_root()
        && project.is_none()
    {
        return Err(e);
    }
    let path = project.unwrap_or_else(|| PathBuf::from("assets/Duskbell.mota"));
    let debug = flag("--debug-brp");
    let headless = flag("--headless");
    let remote = debug || flag("--lumi") || headless;
    let hidden = flag("--hidden");
    if hidden && !remote {
        return Err("隐藏窗口需要 --lumi 或 --debug-brp 来操作".into());
    }
    let port = option("--port=")
        .and_then(|v| v.parse().ok())
        .unwrap_or(15841);
    let campaign = option("--tower=").unwrap_or_default();
    let mut g = Game::new(Tower::open(path, &campaign)?, remote, debug || !remote);
    if debug {
        g.saves.0.push("debug");
    }
    g.studio = (viewer || flag("--viewer")) && g.author;
    if g.studio {
        g.open(Page::View);
    }
    let silent = hidden
        || headless
        || flag("--silent")
        || !g.tower.project.plugins.iter().any(|s| s == "music");
    g.audio_enabled = !silent;
    g.muted = silent;
    let mut app = App::new();
    app.insert_resource(g);
    if !headless || debug {
        app.add_plugins(MaterialPlugin);
        if let Some(e) = app.world_mut().remove_resource::<LoadError>() {
            return Err(e.0);
        }
    }
    if headless {
        app.add_plugins(
            MinimalPlugins.set(ScheduleRunnerPlugin::run_loop(Duration::from_millis(10))),
        );
    } else {
        app.add_plugins(DesktopPlugin { hidden, silent });
    }
    crate::core::install(&mut app);
    if let Some(path) = movie {
        let mut game = app.world_mut().resource_mut::<Game>();
        if !game.studio {
            game.movie(Some(&path))?;
        }
    }
    if remote {
        app.add_plugins(BridgePlugin { port, debug });
    }
    app.run();
    Ok(())
}
