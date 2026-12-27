//! 类型驱动的游戏消息、条件、行为与 Bevy 调度。

mod condition;
mod model;

pub use condition::*;
#[doc(hidden)]
pub use inventory;
pub use model::*;
pub use mota_event_derive::{Action, Condition, EventTarget, GameEvent};
