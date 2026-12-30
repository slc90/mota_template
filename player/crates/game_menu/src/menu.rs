use mota_inventory::Inventory;
use player_keyboard::MenuAction;
use player_lifecycle::{GameMenuChoice, RecordMode, Records, Screen, Setting};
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
    Item {
        choice: GameMenuChoice::Save,
        label: "存档",
    },
    Item {
        choice: GameMenuChoice::Load,
        label: "读档",
    },
    Item {
        choice: GameMenuChoice::Settings,
        label: "游戏设置",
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
                GameMenuChoice::Save => Records::open(RecordMode::Save),
                GameMenuChoice::Load => Records::open(RecordMode::Load),
                GameMenuChoice::Settings => Screen::GameSettings(Setting::Music),
                GameMenuChoice::MonsterHandbook => handbook.open(),
                GameMenuChoice::Items if inventory.items().next().is_some() => Screen::Items {
                    category: 0,
                    index: 0,
                },
                GameMenuChoice::Items => Screen::GameMenu(selected),
            };
        }
    };
    Screen::GameMenu(next.map(|item| item.choice))
}
