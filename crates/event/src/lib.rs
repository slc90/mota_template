//! 类型驱动的游戏消息、条件、行为与 Bevy 调度。

mod book;
mod condition;
mod flow;
mod model;
mod runtime;

pub use book::EventBook;
pub use condition::*;
pub use flow::{Flow, FlowInfo, Operation, Step};
#[doc(hidden)]
pub use inventory;
pub use model::*;
pub use mota_event_derive::{Action, Condition, EventTarget, GameEvent};
pub use runtime::EventSchedule;
