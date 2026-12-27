use crate::{background, menu};
use bevy::prelude::*;
use player_keyboard::HandleInput;
use player_lifecycle::Screen;

/// 装配启动页面，进入游戏后移除页面的全部内容。
pub struct TitleScreenPlugin;

#[derive(Component)]
pub(super) struct TitleRoot;

impl Plugin for TitleScreenPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, (background::spawn, menu::spawn))
            .add_systems(HandleInput, menu::navigate)
            .add_systems(
                PostUpdate,
                (menu::highlight, remove)
                    .run_if(resource_changed::<Screen>)
                    .before(bevy::ui::UiSystems::Prepare)
                    .before(bevy::camera::CameraUpdateSystems),
            );
    }
}

fn remove(screen: Res<Screen>, roots: Query<Entity, With<TitleRoot>>, mut commands: Commands) {
    if !matches!(*screen, Screen::Title(_)) {
        for root in &roots {
            commands.entity(root).despawn();
        }
    }
}
