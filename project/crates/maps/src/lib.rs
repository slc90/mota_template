//! 每个区域对应一个目录，每张地图对应一个文件。

mod annex;
mod catalog;
mod main_tower;
pub mod roles;
mod underground;

pub use catalog::{START_MAP, maps};
