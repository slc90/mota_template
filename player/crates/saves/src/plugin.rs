use crate::{input, view};
use bevy::prelude::*;
use player_keyboard::{AfterInput, HandleInput, KeyChange};
use player_lifecycle::{Headless, Screen};
use std::path::Path;

/// 在两种运行模式中安装相同的档位导航和存读档操作。
pub fn install(app: &mut App, exe: &Path) {
    app.insert_resource(mota_game_world::SaveDirectory::for_executable(exe))
        .init_resource::<input::Selection>()
        .add_systems(
            HandleInput,
            crate::undo::handle.run_if(crate::undo::requested),
        )
        .add_systems(
            HandleInput,
            input::handle.run_if(|key: Res<KeyChange>| {
                key.pressed && matches!(key.screen, Screen::Records(_))
            }),
        )
        .add_systems(AfterInput, input::select.run_if(resource_changed::<Screen>));
    if !app.world().contains_resource::<Headless>() {
        app.add_systems(
            AfterInput,
            crate::preview::sync
                .after(input::select)
                .run_if(resource_changed::<Screen>),
        )
        .add_systems(
            PostUpdate,
            view::show
                .run_if(resource_changed::<Screen>)
                .before(bevy::ui::UiSystems::Prepare),
        );
    }
}
