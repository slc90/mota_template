mod view;

use bevy::prelude::KeyCode;
use mota_inventory::Inventory;
use mota_inventory::Possession;
use player_lifecycle::{GameMenuChoice, Screen};
pub(super) use view::show;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Category {
    All,
    Treasure,
    Keys,
    Story,
    Remedies,
}

impl Category {
    fn title(self) -> &'static str {
        match self {
            Self::All => "全部",
            Self::Treasure => "宝物",
            Self::Keys => "钥匙",
            Self::Story => "剧情物品",
            Self::Remedies => "解药",
        }
    }

    fn includes(self, item: Possession) -> bool {
        self == Self::All
            || self
                == match item {
                    Possession::Detector | Possession::HolyCross | Possession::Teleporter => {
                        Self::Treasure
                    }
                    Possession::YellowKeys(_) => Self::Keys,
                    Possession::Sword => Self::Story,
                    Possession::Remedy(..) => Self::Remedies,
                }
    }
}

// 分类和物品均从当前背包筛选，导航与画面使用相同的顺序。
fn categories(bag: &Inventory) -> impl Iterator<Item = Category> {
    [
        Category::All,
        Category::Treasure,
        Category::Keys,
        Category::Story,
        Category::Remedies,
    ]
    .into_iter()
    .filter(|category| bag.items().any(|item| category.includes(item)))
}

fn entries(bag: &Inventory, category: Category) -> impl Iterator<Item = Possession> {
    bag.items().filter(move |&item| category.includes(item))
}

/// 左右切换分类，上下选择物品，只有选中楼层传送器时才能发起楼传。
pub fn browse_items(
    category: usize,
    index: usize,
    key: KeyCode,
    bag: &Inventory,
    open_teleporter: impl FnOnce() -> Option<Screen>,
) -> Screen {
    let back = Screen::GameMenu(Some(GameMenuChoice::Items));
    let Some(group) = categories(bag).nth(category) else {
        return back;
    };
    let groups = categories(bag).count();
    let count = entries(bag, group).count();
    let (category, index) = match key {
        KeyCode::Escape | KeyCode::KeyX => return back,
        KeyCode::ArrowLeft => ((category + groups - 1) % groups, 0),
        KeyCode::ArrowRight => ((category + 1) % groups, 0),
        KeyCode::ArrowUp => (category, (index + count - 1) % count),
        KeyCode::ArrowDown => (category, (index + 1) % count),
        KeyCode::Enter if entries(bag, group).nth(index) == Some(Possession::Teleporter) => {
            return open_teleporter().unwrap_or(back);
        }
        _ => (category, index),
    };
    Screen::Items { category, index }
}
