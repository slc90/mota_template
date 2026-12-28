//! 角色素材。

use crate::embed_image;
use mota_image::ImageInfo;

/// 勇士图片。
pub const HERO: ImageInfo = ImageInfo {
    name: "勇士",
    image: embed_image!("characters/hero.png"),
};

/// 勇士四向行走图。
pub const HERO_WALK: ImageInfo = ImageInfo {
    name: "勇士行走",
    image: embed_image!("characters/011-Braver01.png"),
};
