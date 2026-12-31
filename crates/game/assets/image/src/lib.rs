//! 图片目录、按需加载和 BSN 外观。

mod catalog;
mod loader;
mod scene;

pub use catalog::*;
pub use loader::asset_plugin;

pub mod characters;
pub mod effects;
pub mod items;
pub mod monsters;
mod plugin;
pub mod skills;
pub mod terrains;
pub use plugin::{pictures, preload_icons};
