use bevy::{
    ecs::schedule::ScheduleLabel, input::keyboard::KeyboardInput, prelude::*,
    window::WindowCloseRequested,
};

/// 接收实体键盘输入，向各界面发送操作消息。
pub struct KeyboardPlugin;

/// 在地图推进前完成本帧的实体键盘输入。
#[derive(SystemSet, Clone, Debug, Hash, PartialEq, Eq)]
pub struct ReadKeyboard;

/// 每次按键产生操作后运行，让接收方在下一个按键到来前完成状态切换。
#[derive(ScheduleLabel, Clone, Debug, Hash, PartialEq, Eq)]
pub struct HandleInput;

/// 菜单操作。由当前界面决定选中项和确认后的行为。
#[derive(Message, Clone, Copy, Debug)]
pub enum MenuAction {
    /// 选择上一项。
    Previous,
    /// 选择下一项。
    Next,
    /// 执行所选操作。
    Confirm,
    /// 在地图和游戏内菜单之间切换。
    ToggleMenu,
}

impl Plugin for KeyboardPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<MenuAction>()
            .init_schedule(HandleInput)
            .add_systems(Update, keyboard.in_set(ReadKeyboard));
    }
}

fn keyboard(
    mut events: MessageReader<KeyboardInput>,
    keys: Res<ButtonInput<KeyCode>>,
    mut close: MessageWriter<WindowCloseRequested>,
    mut commands: Commands,
) {
    for event in events.read() {
        if !event.state.is_pressed() || event.repeat {
            continue;
        }
        let key = event.key_code;
        if key == KeyCode::F4 && keys.any_pressed([KeyCode::AltLeft, KeyCode::AltRight]) {
            close.write(WindowCloseRequested {
                window: event.window,
            });
        } else {
            commands.queue(move |world: &mut World| press_key(world, key));
        }
    }
}

/// 实体键盘和 BRP 共用的单键入口。返回时，操作消息及其引发的开局流程已处理完毕。
pub fn press_key(world: &mut World, key: KeyCode) {
    let action = match key {
        KeyCode::ArrowUp => MenuAction::Previous,
        KeyCode::ArrowDown => MenuAction::Next,
        KeyCode::Enter => MenuAction::Confirm,
        KeyCode::Escape | KeyCode::KeyX => MenuAction::ToggleMenu,
        _ => return,
    };
    world.write_message(action);
    world.run_schedule(HandleInput);
}
