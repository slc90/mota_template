//! 按工程的地图顺序和对象放置顺序定位同一份工程中的实例。

mod index;
mod instance;

pub use index::{MapIndex, ObjectInfo};
pub use instance::{CurrentMap, InstanceHandle, MapId, spawn_map};
