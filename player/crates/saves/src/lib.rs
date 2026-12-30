//! 存档位选择、存读档与撤回操作。

mod input;
mod plugin;
mod preview;
mod undo;
mod view;

pub use plugin::install;
pub use undo::undo;
