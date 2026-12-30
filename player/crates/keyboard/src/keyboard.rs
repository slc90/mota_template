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

/// 完成本次操作后同步预览等派生状态。
#[derive(ScheduleLabel, Clone, Debug, Hash, PartialEq, Eq)]
pub struct AfterInput;
/// 一次按下或松开，交给当前界面解释。
#[derive(Resource, Clone, Copy)]
pub struct KeyChange {
    /// 本次操作开始前的界面和选中项。
    pub screen: player_lifecycle::Screen,
    /// 按键开始时勇士的操作状态，开局前为空。
    pub control: Option<mota_control::HeroControl>,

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
        app.configure_sets(Update, player_lifecycle::MapActivity.after(ReadKeyboard))
            .init_schedule(HandleInput)
            .init_schedule(AfterInput)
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
    // 每次按键只取一次状态。界面切换只影响下一次输入。
    let screen = *world.resource::<player_lifecycle::Screen>();
    if screen == player_lifecycle::Screen::Replay {
        return;
    }
    let control = world
        .query_filtered::<&mota_control::HeroControl, With<mota_characters::Hero>>()
        .single(world)
        .ok()
        .copied();
    world.insert_resource(KeyChange {
        key,
        pressed,
        screen,
        control,
    });
    world.run_schedule(HandleInput);
    world.remove_resource::<KeyChange>();
    world.run_schedule(AfterInput);
}

impl KeyChange {
    /// 只有按下时才产生菜单操作。
    pub fn menu(&self) -> Option<MenuAction> {
        if !self.pressed {
            return None;
        }
        match self.key {
            KeyCode::ArrowUp => Some(MenuAction::Previous),
            KeyCode::ArrowDown => Some(MenuAction::Next),
            KeyCode::Enter => Some(MenuAction::Confirm),
            KeyCode::Escape | KeyCode::KeyX => Some(MenuAction::ToggleMenu),
            _ => None,
        }
    }
}
