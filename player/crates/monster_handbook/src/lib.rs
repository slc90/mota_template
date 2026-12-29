//! 从本层的怪物实体生成手册，在游戏内菜单浏览战斗预估和怪物说明。

mod handbook;
mod view;

pub use handbook::Handbook;
pub use view::{HandbookPanel, show};

mod input;
pub use input::install_input;
