mod art;
mod board;
mod boot;
mod data;
mod desktop;
mod draft;
mod effects;
mod events;
mod game;
mod hud;
mod lumi;
mod menu;
mod panels;
mod rules;
mod run;
mod save;
mod screens;
mod sound;
mod viewer;

pub fn run(viewer:bool) {
    if let Err(e) = boot::start(viewer) {
        eprintln!("{e}");
        let _ = std::fs::write("duskbell.log", e);
        std::process::exit(1);
    }
}
