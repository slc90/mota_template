//! 游戏设置的键盘操作和设置项显示。

mod input;
mod view;

pub use input::install_input;
pub use view::{SettingsStyle, draw};
