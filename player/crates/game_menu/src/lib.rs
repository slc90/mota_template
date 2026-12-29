//! 游戏内菜单的键盘导航与左右分栏画面。

mod items;
mod menu;
mod view;

pub use menu::{browse_items, navigate, open};
pub use view::GameMenuPlugin;
