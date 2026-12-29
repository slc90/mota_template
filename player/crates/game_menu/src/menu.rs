use mota_project::game::Inventory;
use player_keyboard::MenuAction;
use player_lifecycle::{GameMenuChoice, Screen};
use player_monster_handbook::Handbook;

// 同一份有序定义供导航和绘制使用，提示文字不占菜单项。
pub(super) struct Item {
    pub choice: GameMenuChoice,
    pub label: &'static str,
}

pub(super) const ITEMS: &[Item] = &[
    Item {
        choice: GameMenuChoice::MonsterHandbook,
        label: "怪物手册",
    },
    Item {
        choice: GameMenuChoice::Items,
        label: "物品",
    },
];

/// 每次打开菜单都从第一项开始。
pub fn open() -> Screen {
    Screen::GameMenu(ITEMS.first().map(|item| item.choice))
}

/// 处理菜单中的一次按键。空菜单只响应返回操作。
pub fn navigate(
    selected: Option<GameMenuChoice>,
    action: MenuAction,
    handbook: &Handbook,
    inventory: &Inventory,
) -> Screen {
    let current = ITEMS.iter().position(|item| Some(item.choice) == selected);
    let next = match (action, current) {
        (MenuAction::ToggleMenu, _) => return Screen::Playing,
        (_, None) => return open(),
        (MenuAction::Previous, Some(i)) => ITEMS[..i].last().or_else(|| ITEMS.last()),
        (MenuAction::Next, Some(i)) => ITEMS.get(i + 1).or_else(|| ITEMS.first()),
        (MenuAction::Confirm, Some(i)) => {
            return match ITEMS[i].choice {
                GameMenuChoice::MonsterHandbook => handbook.open(),
                GameMenuChoice::Items if inventory.items().next().is_some() => Screen::Items(0),
                GameMenuChoice::Items => Screen::GameMenu(selected),
            };
        }
    };
    Screen::GameMenu(next.map(|item| item.choice))
}

/// 浏览物品，返回时保留左栏选择。
pub fn browse_items(index: usize, action: MenuAction, inventory: &Inventory) -> Screen {
    let count = inventory.items().count();
    if count == 0 || matches!(action, MenuAction::ToggleMenu) {
        return Screen::GameMenu(Some(GameMenuChoice::Items));
    }
    Screen::Items(match action {
        MenuAction::Previous => (index + count - 1) % count,
        MenuAction::Next => (index + 1) % count,
        _ => index,
    })
}
