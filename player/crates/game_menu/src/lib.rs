//! 游戏内菜单的键盘导航与左右分栏画面。

mod book;
mod equipment;
mod items;
mod list;
mod menu;
mod settings;
mod view;

pub use menu::{navigate, open};
pub use view::GameMenuPlugin;

mod input;
pub use input::install_input;
