//! 这座塔的原始图片。

pub mod characters;
pub mod effects;
mod embed;
pub mod items;
pub mod monsters;
mod plugin;
pub mod terrains;

pub(crate) use embed::embed_image;
pub use plugin::ProjectImagePlugin;
