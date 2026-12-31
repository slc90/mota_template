//! 勇士的随身物品、持有条件、装备和解药使用规则。

mod equipment;
mod goods;
mod inventory;
mod remedy;
pub use equipment::*;
pub use inventory::*;
pub use mota_items::{Gear, Slot, StoryItem, Treasure};
pub use remedy::Treatment;
