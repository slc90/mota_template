use crate::{MapActivity, Screen, TitleChoice};
use bevy::{prelude::*, window::WindowCloseRequested};

/// 管理初始画面、地图活动的暂停与恢复及退出请求。
pub struct LifecyclePlugin;

impl Plugin for LifecyclePlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(Screen::Title(TitleChoice::Start))
            .configure_sets(Update, MapActivity.run_if(resource_equals(Screen::Playing)))
            .configure_sets(
                mota_event::GameTick,
                MapActivity.run_if(resource_equals(Screen::Playing)),
            )
            .configure_sets(
                mota_event::GameTick,
                mota_event::AdvanceEvents.in_set(MapActivity),
            )
            .add_systems(Last, exit);
    }
}

fn exit(
    mut close: MessageReader<WindowCloseRequested>,
    screen: Res<Screen>,
    mut exits: MessageWriter<AppExit>,
) {
    if *screen == Screen::Exiting || close.read().next().is_some() {
        tracing::info!("退出游戏");
        exits.write(AppExit::Success);
    }
}
