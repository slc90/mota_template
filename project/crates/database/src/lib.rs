//! 这座塔中可在不同地图上复用的对象。

pub mod animations;
pub mod atlases;
mod catalog;
pub mod characters;
pub mod items;
pub mod monsters;
pub mod terrains;

pub use catalog::database;
