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

/// 一次按下或松开，交给当前界面解释。
#[derive(Message, Clone, Copy)]
pub struct KeyChange {
    /// 键盘物理按键。
    pub key: KeyCode,
    /// 按下为真，松开为假。
    pub pressed: bool,
}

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
        app.add_message::<KeyChange>()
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
        if event.repeat {
            continue;
        }
        let key = event.key_code;
        let pressed = event.state.is_pressed();
        if pressed && key == KeyCode::F4 && keys.any_pressed([KeyCode::AltLeft, KeyCode::AltRight])
        {
            close.write(WindowCloseRequested {
                window: event.window,
            });
        } else {
            commands.queue(move |world: &mut World| change_key(world, key, pressed));
        }
    }
}

/// 实体键盘和 BRP 逐键分派，先完成本次操作再接收下一次。
pub fn change_key(world: &mut World, key: KeyCode, pressed: bool) {
    world.write_message(KeyChange { key, pressed });
    world.run_schedule(HandleInput);
}
