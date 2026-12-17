//! The manifest selects native Bevy plugins; projects never load executable code.
use crate::{
    combat::{self, Report},
    data::{Item, Offer, Tower},
    game::Game,
    run::Run,
};
use bevy::prelude::*;

pub type Resolve = fn(&Tower, &mut Run, usize) -> Result<&'static str, String>;
pub type Trigger = fn(&Tower, &mut Run, &str, &str);
pub type Answer = fn(&mut Run, &Tower, usize, usize) -> Result<(), String>;
#[derive(Clone, Copy, Default)]
pub struct Hooks {
    pub analyze: Option<fn(&Tower, &Run, usize) -> Report>,
    pub resolve: Option<Resolve>,
    pub hazard: Option<fn(&Tower, &Run, usize) -> i32>,
    pub trigger: Option<Trigger>,
    pub answer: Option<Answer>,
    pub pickup: Option<fn(&mut Run, &Item)>,
    pub buy: Option<fn(&mut Run, &Offer) -> Result<(), String>>,
    pub history: bool,
}
impl Tower {
    pub fn fight(&self, run: &Run, at: usize) -> Report {
        self.hooks
            .analyze
            .map(|f| f(self, run, at))
            .unwrap_or_default()
    }
    pub fn harm(&self, run: &Run, at: usize) -> i32 {
        self.hooks.hazard.map_or(0, |f| f(self, run, at))
    }
    pub fn trigger(&self, run: &mut Run, at: &str, when: &str) {
        if let Some(f) = self.hooks.trigger {
            f(self, run, at, when)
        }
    }
    pub fn grant(&self, run: &mut Run, item: &Item) -> Result<(), String> {
        self.hooks.pickup.ok_or("道具插件未启用")?(run, item);
        Ok(())
    }
}

/// Install after inserting Game. The project selects the compiled rule plugins.
pub struct CorePlugin;
impl Plugin for CorePlugin {
    fn build(&self, app: &mut App) {
        install_rules(app);
        app.add_systems(
            Last,
            |mut g: ResMut<Game>, mut exit: MessageWriter<AppExit>| {
                if g.dirty && !g.batch {
                    g.flush();
                }
                if g.quit {
                    exit.write(AppExit::Success);
                }
            },
        );
    }
}
pub struct CombatPlugin;
impl Plugin for CombatPlugin {
    fn build(&self, app: &mut App) {
        let h = &mut app.world_mut().resource_mut::<Game>().tower.hooks;
        h.analyze = Some(combat::analyze);
        h.resolve = Some(combat::resolve);
        h.hazard = Some(combat::hazard);
    }
}
pub struct StoryPlugin;
impl Plugin for StoryPlugin {
    fn build(&self, app: &mut App) {
        let h = &mut app.world_mut().resource_mut::<Game>().tower.hooks;
        h.trigger = Some(crate::events::common);
        h.answer = Some(Run::answer);
    }
}
pub struct InventoryPlugin;
impl Plugin for InventoryPlugin {
    fn build(&self, app: &mut App) {
        let h = &mut app.world_mut().resource_mut::<Game>().tower.hooks;
        h.pickup = Some(Run::pickup);
        h.buy = Some(Run::buy);
    }
}
pub struct MusicPlugin;
impl Plugin for MusicPlugin {
    fn build(&self, app: &mut App) {
        if app.world().resource::<Game>().audio_enabled {
            app.add_systems(PostUpdate, crate::sound::play);
        }
    }
}
pub struct MaterialPlugin;
impl Plugin for MaterialPlugin {
    fn build(&self, app: &mut App) {
        let root = app.world().resource::<Game>().asset_root();
        match crate::art::Art::load(&root) {
            Ok(art) => {
                app.insert_resource(art);
            }
            Err(e) => {
                app.insert_resource(LoadError(e));
            }
        }
    }
}
#[derive(Resource)]
pub(crate) struct LoadError(pub String);
pub struct DesktopPlugin {
    pub hidden: bool,
    pub silent: bool,
}
impl Plugin for DesktopPlugin {
    fn build(&self, app: &mut App) {
        crate::desktop::install(app, self.hidden, self.silent);
    }
}
pub struct BridgePlugin {
    pub port: u16,
    pub debug: bool,
}
impl Plugin for BridgePlugin {
    fn build(&self, app: &mut App) {
        crate::lumi::install(app, self.port, self.debug);
    }
}
fn install_rules(app: &mut App) {
    let plugins = app.world().resource::<Game>().tower.project.plugins.clone();
    for p in plugins {
        match p.as_str() {
            "combat" => {
                app.add_plugins(CombatPlugin);
            }
            "story" => {
                app.add_plugins(StoryPlugin);
            }
            "inventory" => {
                app.add_plugins(InventoryPlugin);
            }
            "music" => {
                app.add_plugins(MusicPlugin);
            }
            "history" => {
                app.add_plugins(crate::history::TimelinePlugin);
            }
            _ => unreachable!("project validation rejects unknown plugins"),
        }
    }
}
