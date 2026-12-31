//! 地图接触、交互目标和步骤的完成状态。

mod message;
pub use message::*;

mod state;
pub use state::*;

mod mechanism;
pub use mechanism::*;

mod actions;
pub use actions::*;

mod conditions;
pub use conditions::*;

#[doc(hidden)]
pub use mota_map_index::InstanceHandle;
