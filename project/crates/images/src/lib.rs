//! 这座塔的图片和图集。

pub mod characters;
mod embed;
pub mod items;
pub mod monsters;
mod plugin;
pub mod terrains;

pub(crate) use embed::embed_image;
pub use plugin::ProjectImagePlugin;
