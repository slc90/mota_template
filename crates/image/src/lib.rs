//! 编译期嵌入的图片、规则图集与 BSN 外观。
//!
//! 在 Bevy 的 DefaultPlugins 之后添加 `mota_image::ImagePlugin`。魔塔工程的插件用
//! `app.insert_resource(root)` 注册 [`ImageGroup`] 根分组。若在 Startup
//! 创建场景，请用 `.after(LoadImages)` 将创建系统排在图片加载之后。
//!
//! 静态图片和图集都能作为场景组合，例如 `bsn! { @{YELLOW_KEY} }` 和
//! `bsn! { @{GREEN_SLIME.frame(2)} }`。实例化时在当前实体上生成 Sprite。

mod catalog;
mod loader;
mod scene;

pub use catalog::*;
pub use loader::{ImagePlugin, LoadImages, LoadedImages};
