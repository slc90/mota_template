//! 怪物素材。

use crate::embed_image;
use mota_image::ImageInfo;

/// 绿头怪原图。
pub const GREEN_SLIME: ImageInfo = ImageInfo {
    name: "绿头怪",
    image: embed_image!("monsters/green_slime.png"),
};

/// 小蝙蝠原图。
pub const BAT: ImageInfo = ImageInfo {
    name: "小蝙蝠",
    image: embed_image!("monsters/bat.png"),
};

/// 红龙原图。
pub const DRAGON: ImageInfo = ImageInfo {
    name: "红龙",
    image: embed_image!("monsters/dragon.png"),
};
