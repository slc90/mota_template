#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]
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

fn main() {
    if let Err(e) = boot::start() {
        eprintln!("{e}");
        let _ = std::fs::write("duskbell.log", e);
        std::process::exit(1);
    }
}
