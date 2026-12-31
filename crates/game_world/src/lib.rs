//! 创建和清理一局游戏中的常驻实体与资源。

mod checkpoint;
mod equipment;
mod party;
pub use party::switch_hero;
mod recording;
mod remedy;
mod route;
mod session;
mod snapshot;
mod storage;
mod trade;
mod undo;
pub use trade::{leave_merchant, replay_trade, trade};

pub use equipment::change_gear;
pub use recording::{Recording, RecordingPlugin, Replay, Step};
pub use remedy::use_remedy;
pub use route::Route;
pub use storage::{SaveDirectory, SavedGame};

pub use session::{clear, start};
pub use snapshot::Snapshot;
pub use undo::{AutoUndoDefeat, UndoHistory, UndoPlugin, undo};

mod tool;
pub use mota_pickup::ToolUse;
pub use tool::use_tool;
