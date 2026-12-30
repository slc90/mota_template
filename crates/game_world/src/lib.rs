//! 创建和清理一局游戏中的常驻实体与资源。

mod recording;
mod session;
mod snapshot;
mod storage;
mod undo;

pub use recording::{Recording, RecordingPlugin, Replay, Step};
pub use storage::{SaveDirectory, SavedGame};

pub use session::{clear, start};
pub use snapshot::Snapshot;
pub use undo::{AutoUndoDefeat, UndoHistory, UndoPlugin, undo};
