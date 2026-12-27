//! Player 的界面切换与退出。

mod plugin;
mod screen;

pub use plugin::LifecyclePlugin;
pub use screen::{GameMenuChoice, MapActivity, Screen, StartGame, TitleChoice};
