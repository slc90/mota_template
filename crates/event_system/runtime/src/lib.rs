//! 类型驱动的游戏消息、条件、行为与 Bevy 调度。

mod condition;
mod flow;
mod model;
mod registry;
mod runtime;
mod snapshot;

pub use snapshot::{EventSnapshot, SaveEvent, clear_events};

pub use condition::*;
pub use flow::{Flow, FlowInfo, Operation, Step};
#[doc(hidden)]
pub use inventory;
pub use model::*;
pub use mota_event_derive::{Action, Condition, EventTarget, GameEvent};
pub use registry::EventRegistry;
pub use runtime::{
    AdvanceEvents, EventSchedule, FlowId, GameTick, ReceiveEvents, Settled, settled,
};
