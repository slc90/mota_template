//! 游戏启动页面，包括独立绘制的背景和标题菜单。

mod background;
mod menu;
mod plugin;

pub use menu::{OpenReplay, navigate};
pub use plugin::TitleScreenPlugin;

mod input;
pub use input::install_input;
