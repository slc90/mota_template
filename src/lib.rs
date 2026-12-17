mod art;
mod board;
mod boot;
pub mod combat;
pub mod core;
pub mod data;
mod desktop;
mod draft;
mod effects;
pub mod events;
pub mod game;
mod hud;
mod lumi;
mod menu;
mod panels;
mod picker;
pub mod project;
pub mod rules;
pub mod run;
mod save;
mod screens;
mod sound;
mod viewer;

pub fn run(viewer: bool) {
    if let Err(e) = boot::start(viewer) {
        eprintln!("{e}");
        let _ = std::fs::write("duskbell.log", e);
        std::process::exit(1);
    }
}

mod history;
mod playback_ui;
mod timeline;
mod workspace;
