//! 这座塔中可在不同地图上复用的对象。

pub mod animations;
pub mod atlases;
pub mod attributes;
mod catalog;
pub mod characters;
pub mod items;
pub mod monsters;
pub mod shops;
pub mod terrains;

pub use catalog::database;
mod passage;
pub use passage::Passage;
