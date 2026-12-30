//! 编译期嵌入的图片与 BSN 外观。
//!
//! 在 Bevy 的 DefaultPlugins 之后添加 `mota_image::ImagePlugin`。魔塔工程的插件用
//! `app.insert_resource(root)` 注册 [`ImageGroup`] 根分组。若在 Startup
//! 创建场景，请用 `.after(LoadImages)` 将创建系统排在图片加载之后。
//!
//! 用 `bsn! { @{YELLOW_KEY} }` 将整张图片作为场景组合到对象上。

mod catalog;
mod loader;
mod scene;

pub use catalog::*;
pub use loader::{ImagePlugin, LoadImages, LoadedImages};

pub mod characters;
pub mod effects;
pub mod items;
pub mod monsters;
mod plugin;
pub mod skills;
pub mod terrains;
pub use plugin::ProjectImagePlugin;
