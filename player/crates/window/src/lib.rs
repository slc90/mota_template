//! Player 游戏窗口与画布缩放。

mod prompt;
mod title_bar;
mod window;

pub use prompt::show_prompt;

pub use window::{GameCanvas, MAP_SIDE, SIDEBAR_WIDTH, install};
