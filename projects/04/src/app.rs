//! The research desk shares a window with a separate rehearsal save slot.
use crate::{lab::Lab, model::Page, player::Player, project::Book};
use bevy::prelude::*;
use mota::{
    canvas::{self, Desktop},
    paint::Art,
};
use std::{path::Path, sync::Arc};

#[derive(Resource)]
pub(crate) struct Host {
    pub game: Player,
    pub lab: Option<Lab>,
    pub desk: bool,
}
impl Host {
    pub fn send(&mut self, cmd: &str, fast: bool) -> Result<(), String> {
        if self.desk {
            let lab = self.lab.as_mut().unwrap();
            lab.input(cmd);
            if let Some(pair) = lab.duet.take() {
                self.game.watch(pair.scene, pair.tape, Some(pair.stops));
                self.desk = false;
            } else if let Some(path) = lab.replay.take() {
                if let Err(e) = self.game.import(&path) {
                    lab.view.notice = e.clone();
                    return Err(e);
                }
                self.desk = false;
            }
        } else {
            self.game.send(cmd, fast)?;
            self.desk = self.lab.is_some() && self.game.page == Page::Title;
        }
        Ok(())
    }
    fn current(&self) -> Option<&Lab> {
        self.lab.as_ref().filter(|_| self.desk)
    }
}
impl Desktop for Host {
    fn input(&mut self, cmd: &str) {
        if let Err(e) = self.send(cmd, false)
            && !self.desk
        {
            self.game.warn(e)
        }
    }
    fn draw(&self, a: &mut Art, tick: usize) {
        if let Some(lab) = self.current() {
            lab.draw(a, tick)
        } else {
            self.game.draw(a, tick)
        }
    }
    fn music(&self) -> &str {
        self.current().map_or_else(|| self.game.music(), Lab::music)
    }
    fn quitting(&self) -> bool {
        self.current()
            .map_or_else(|| self.game.quitting(), Lab::quitting)
    }
    fn cue(&mut self) -> String {
        if self.desk {
            self.lab.as_mut().unwrap().cue()
        } else {
            self.game.cue()
        }
    }
    fn update(&mut self, dt: f32) {
        if let Some(lab) = &mut self.lab {
            lab.update(dt)
        }
        if !self.desk {
            self.game.update(dt)
        }
    }
    fn dropped(&mut self, path: &Path) {
        if let Err(e) = self.game.import(path) {
            if self.desk {
                self.lab.as_mut().unwrap().view.notice = e
            } else {
                self.game.warn(e)
            }
        } else {
            self.desk = false
        }
    }
    fn scrub(&mut self, point: (i32, i32)) -> bool {
        !self.desk && self.game.scrub(point)
    }
}
pub fn launch(research: bool) -> Result<(), String> {
    let args: Vec<_> = std::env::args_os()
        .skip(1)
        .map(|x| x.to_string_lossy().into_owned())
        .collect();
    let flag = |name: &str| args.iter().any(|x| x == name);
    let debug = flag("--debug-brp");
    let remote = debug || flag("--lumi");
    let headless = flag("--headless");
    let hidden = flag("--hidden");
    if !remote && (headless || hidden) {
        return Err("后台运行需要显式启用本地 BRP".into());
    }
    let book = Arc::new(Book::load()?);
    let root = book.home.join("assets");
    let title = if research {
        format!("{} · 路线研究室", book.title)
    } else {
        book.title.clone()
    };
    let slot = match (debug, remote, research) {
        (true, _, true) => "lab-debug",
        (_, true, true) => "lab-lumi",
        (true, ..) => "debug",
        (_, true, _) => "lumi",
        (_, _, true) => "lab",
        _ => "player",
    };
    let mut host = Host {
        game: Player::new(book.clone(), slot),
        lab: research.then(|| Lab::new(book)),
        desk: research,
    };
    if let Some(file) = args
        .iter()
        .find(|x| x.to_ascii_lowercase().ends_with(".mtr"))
    {
        host.dropped(Path::new(file.strip_prefix("--replay=").unwrap_or(file)))
    }
    let mut app = App::new();
    if !headless || debug {
        app.insert_resource(Art::load(&root)?);
    }
    canvas::install::<Host>(&mut app, title, &root, hidden, flag("--silent"), headless);
    app.insert_resource(host);
    if remote {
        let port = args
            .iter()
            .find_map(|x| x.strip_prefix("--port="))
            .unwrap_or("15841")
            .parse::<u16>()
            .map_err(|_| "端口无效")?;
        crate::bridge::install(&mut app, port, debug);
    }
    app.run();
    Ok(())
}
pub fn log_error(msg: &str) {
    eprintln!("{msg}");
    if let Ok(exe) = std::env::current_exe()
        && let Some(dir) = exe.parent()
    {
        let _ = std::fs::write(dir.join("night-error.log"), msg);
    }
}
