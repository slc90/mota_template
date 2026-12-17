mod links;
mod story;
use bevy::prelude::App;
use mota::rules::{self, Rules};
use story::Local;
fn compose(app: &mut App) -> Result<(), String> {
    let p = app.world().resource::<mota::world::Project>();
    if p.maps.len() != 8
        || (1..=8).any(|i| {
            !p.scenes.contains_key(&format!("in{i}")) || !p.scenes.contains_key(&format!("npc{i}"))
        })
        || (1..=3).any(|i| !p.scenes.contains_key(&format!("end{i}")))
    {
        return Err("工程数据与本项目模块不匹配".into());
    }
    app.add_plugins((
        rules::core::<Local>,
        rules::combat::<Local>,
        rules::inventory::<Local>,
        mota::mechanisms::<Local>,
    ));
    let mut rules = app.world_mut().resource_mut::<Rules<Local>>();
    story::install(&mut rules);
    links::install(&mut rules);
    Ok(())
}
pub fn boot(studio: bool) {
    mota::launch::<Local>(
        studio,
        compose,
        env!("CARGO_MANIFEST_DIR"),
        env!("CARGO_PKG_NAME"),
    )
}
