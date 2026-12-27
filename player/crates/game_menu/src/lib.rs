//! 游戏内菜单的键盘导航与左右分栏画面。

mod menu;
mod view;

pub use menu::{navigate, open};
pub use view::GameMenuPlugin;
