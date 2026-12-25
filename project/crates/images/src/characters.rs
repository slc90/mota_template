//! 角色素材。

use crate::embed_image;
use mota_image::ImageInfo;

/// 勇士图片。
pub const HERO: ImageInfo = ImageInfo {
    name: "勇士",
    image: embed_image!("characters/hero.png"),
};
