//! 游戏内菜单的键盘导航与左右分栏画面。

mod items;
mod menu;
mod settings;
mod view;

pub use items::browse_items;
pub use menu::{navigate, open};
pub use view::GameMenuPlugin;

mod input;
pub use input::install_input;
