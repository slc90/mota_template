mod boot;
mod data;
mod events;
mod game;
mod lumi;
mod menu;
mod rules;
mod run;
mod save;

fn main() {
    if let Err(e) = boot::start() {
        eprintln!("{e}");
        let _ = std::fs::write("duskbell.log", e);
        std::process::exit(1);
    }
}
