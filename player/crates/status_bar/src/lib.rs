//! 状态栏。

mod characters;
mod input;
pub use input::install_input;
mod plugin;
mod status;
pub use plugin::StatusBarPlugin;
pub use status::PreviewStatus;
