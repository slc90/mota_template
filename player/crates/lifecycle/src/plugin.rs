use crate::{Screen, TitleChoice};
use bevy::{prelude::*, window::WindowCloseRequested};

/// 安装标题初始状态和统一退出处理。
pub struct LifecyclePlugin;

impl Plugin for LifecyclePlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(Screen::Title(TitleChoice::Start))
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
