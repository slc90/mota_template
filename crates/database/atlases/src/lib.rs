//! 可复用的图集切分与取帧能力，由数据库提供切分定义。

mod atlas;
mod loader;
mod scene;

pub use atlas::{AtlasFrame, AtlasInfo, AtlasLayout};
pub use loader::{AtlasPlugin, LoadAtlases};

mod definitions;
pub use definitions::*;
