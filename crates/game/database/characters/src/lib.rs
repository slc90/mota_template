//! 角色对象。

/// 本塔的说话人、立绘与分支选项。
pub mod dialogue;

mod skills;
pub use skills::*;

mod definition;
pub use definition::*;

mod roster;
pub use roster::*;

mod party;
pub use party::*;

mod npc;
pub use npc::*;
