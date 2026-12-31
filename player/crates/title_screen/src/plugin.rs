use crate::{background, menu};
use bevy::prelude::*;
use player_lifecycle::Screen;

/// 装配启动页面，进入游戏后移除页面的全部内容。
pub struct TitleScreenPlugin;

#[derive(Component)]
pub(super) struct TitleRoot;

impl Plugin for TitleScreenPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, (background::spawn, menu::spawn))
            .add_systems(
                PostUpdate,
                (menu::highlight, menu::show_panel, sync)
                    .run_if(resource_changed::<Screen>)
                    .before(bevy::ui::UiSystems::Prepare)
                    .before(bevy::camera::CameraUpdateSystems),
            )
            .add_systems(
                PostUpdate,
                menu::draw_settings.before(bevy::ui::UiSystems::Prepare),
            );
    }
}

fn sync(
    screen: Res<Screen>,
    mut roots: Query<(Entity, &mut Visibility, Option<&mut Camera>), With<TitleRoot>>,
    mut commands: Commands,
) {
    for (root, mut visibility, camera) in &mut roots {
        let visible = match *screen {
            Screen::Opening | Screen::Title(_) | Screen::TitleSettings(_) => true,
            Screen::Records(_) | Screen::Replay => false,
            _ => {
                commands.entity(root).despawn();
                continue;
            }
        };
        *visibility = if visible {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        if let Some(mut camera) = camera {
            camera.is_active = visible;
        }
    }
}
