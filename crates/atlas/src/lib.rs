//! 可复用的图集切分与取帧能力，由数据库提供切分定义。

mod atlas;
mod loader;

pub use atlas::{AtlasInfo, AtlasLayout};
pub use loader::{AtlasPlugin, LoadAtlases};
