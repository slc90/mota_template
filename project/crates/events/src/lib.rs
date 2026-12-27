//! 本塔的常规交互、机关和剧情。查看器只读取 events()。

mod actions;
mod catalog;
mod checks;
mod messages;
mod state;

pub use actions::SetMenuAccess;
pub use catalog::{events, install_events};
pub use messages::*;
pub use state::{Adventure, HeroControl, MenuAccess};
