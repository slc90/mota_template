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

/// 神像和人物图集原图。
pub const STATUES: ImageInfo = ImageInfo {
    name: "神像与人物",
    image: embed_image!("characters/002-npc02.png"),
};
