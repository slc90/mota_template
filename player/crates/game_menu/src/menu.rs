use bevy::prelude::*;
use player_keyboard::MenuAction;
use player_lifecycle::{GameMenuChoice, Screen};

// 同一份有序定义供导航和绘制使用，提示文字不占菜单项。
pub(super) struct Item {
    pub choice: GameMenuChoice,
    pub label: &'static str,
    confirm: fn(&mut Commands),
}

pub(super) const ITEMS: &[Item] = &[];

/// 每次打开菜单都从第一项开始。
pub fn open() -> Screen {
    Screen::GameMenu(ITEMS.first().map(|item| item.choice))
}

/// 处理菜单中的一次按键。空菜单只响应返回操作。
pub fn navigate(
    selected: Option<GameMenuChoice>,
    action: MenuAction,
    commands: &mut Commands,
) -> Screen {
    let current = ITEMS.iter().position(|item| Some(item.choice) == selected);
    let next = match (action, current) {
        (MenuAction::ToggleMenu, _) => return Screen::Playing,
        (_, None) => return open(),
        (MenuAction::Previous, Some(i)) => ITEMS[..i].last().or_else(|| ITEMS.last()),
        (MenuAction::Next, Some(i)) => ITEMS.get(i + 1).or_else(|| ITEMS.first()),
        (MenuAction::Confirm, Some(i)) => {
            (ITEMS[i].confirm)(commands);
            return Screen::GameMenu(selected);
        }
    };
    Screen::GameMenu(next.map(|item| item.choice))
}
