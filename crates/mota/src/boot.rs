use crate::{
    bridge,
    controls::{Files, View},
    desktop,
    paint::Art,
    rules::{Rules, State},
    shell,
    studio::Studio,
    tape::Tape,
    world::Project,
};
use bevy::{app::ScheduleRunnerPlugin, prelude::*};
use std::{path::PathBuf, time::Duration};
pub fn launch<S: State>(studio: bool, configure: fn(&mut App), source: &str) {
    if let Err(e) = start::<S>(studio, configure, source) {
        eprintln!("{e}");
        let _ = std::fs::write("startup.log", e);
        std::process::exit(1)
    }
}
fn start<S: State>(studio: bool, configure: fn(&mut App), source: &str) -> Result<(), String> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let flag = |s: &str| args.iter().any(|a| a == s);
    let option = |s: &str| args.iter().find_map(|a| a.strip_prefix(s));
    let home = std::env::current_exe()
        .ok()
        .and_then(|f| f.parent().map(|d| d.to_owned()))
        .filter(|d| d.join("assets/project.mota").exists())
        .unwrap_or_else(|| PathBuf::from(source));
    let asset = option("--project=")
        .or_else(|| {
            args.iter()
                .find(|s| s.ends_with(".mota") && !s.starts_with('-'))
                .map(String::as_str)
        })
        .map_or_else(|| home.join("assets/project.mota"), PathBuf::from);
    let p = Project::open(&asset)?;
    let debug = flag("--debug-brp");
    let headless = flag("--headless");
    let remote = headless || debug || flag("--lumi");
    let hidden = flag("--hidden");
    if hidden && !remote {
        return Err("隐藏窗口需要本地玩家桥".into());
    }
    let port = option("--port=")
        .unwrap_or("15841")
        .parse()
        .map_err(|_| "端口号无效")?;
    let imported = option("--replay=")
        .or_else(|| {
            args.iter()
                .find(|s| s.ends_with(".mtr") && !s.starts_with('-'))
                .map(String::as_str)
        })
        .map(PathBuf::from);
    let dir = home.join("saves").join(&p.id).join(if debug {
        "debug"
    } else if remote {
        "lumi"
    } else {
        "player"
    });
    let files = Files {
        auto: dir.join("auto.mtr"),
        manual: dir.join("manual.mtr"),
        export: dir.join("last.mtr"),
        imported,
    };
    let silent = hidden || flag("--silent") || headless;
    let mut app = App::new();
    if !headless || debug {
        app.insert_resource(Art::load(&p.root)?);
    }
    if headless {
        app.add_plugins(
            MinimalPlugins.set(ScheduleRunnerPlugin::run_loop(Duration::from_millis(8))),
        );
    } else {
        desktop::install::<S>(&mut app, &p, studio, hidden, silent);
    }
    app.insert_resource(p);
    configure(&mut app);
    app.add_plugins(shell::timeline::<S>);
    let p = app.world().resource::<Project>();
    let rules = app
        .world()
        .get_resource::<Rules<S>>()
        .ok_or("项目未安装规则核心")?;
    let mut view = View::default();
    view.loss = true;
    view.critical = true;
    view.muted = silent;
    let mut u = Studio::default();
    let tape = if let Some(movie) = files.imported.as_ref() {
        let t = Tape::load(movie, p, rules)?;
        if !studio {
            view.external = true;
            view.rewind(&t, true);
        }
        t
    } else if studio && files.auto.exists() {
        Tape::load(&files.auto, p, rules).or_else(|e| {
            view.notice = e;
            Tape::new(p, rules)
        })?
    } else {
        Tape::new(p, rules)?
    };
    if studio {
        u.act("rescan", p, &tape.now().run, &rules.info, &tape.trace())?;
    }
    view.sync(p, &tape);
    app.insert_resource(files);
    let mut player = app.world_mut().spawn((
        view,
        tape,
        shell::Input::default(),
        crate::feedback::Feedback::default(),
    ));
    if studio {
        player.insert(u);
    }
    if remote {
        bridge::install::<S>(&mut app, port, debug)
    }
    app.run();
    Ok(())
}
