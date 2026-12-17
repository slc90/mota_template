mod links;
mod story;
use bevy::prelude::App;
use mota::rules::{self, Rules};
use story::Local;
fn compose(app: &mut App) {
    app.add_plugins((
        rules::core::<Local>,
        rules::combat::<Local>,
        rules::inventory::<Local>,
        mota::mechanisms::<Local>,
    ));
    let mut rules = app.world_mut().resource_mut::<Rules<Local>>();
    story::install(&mut rules);
    links::install(&mut rules);
}
pub fn boot(studio: bool) {
    mota::launch::<Local>(studio, compose, env!("CARGO_MANIFEST_DIR"))
}
