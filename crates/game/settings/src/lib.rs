//! 本塔的工程身份、游戏标题和撤回规则。

mod identity;
pub use identity::{PROJECT, TITLE};

/// 各类交互能否撤回和撤回步数。
pub mod undo;
