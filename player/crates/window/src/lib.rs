//! Player 固定尺寸窗口与游戏画布。

mod prompt;
mod window;

pub use prompt::{PromptButtons, show_prompt};

pub use window::{GameCanvas, MAP_SIDE, SIDEBAR_WIDTH, install};
