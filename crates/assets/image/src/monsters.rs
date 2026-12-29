//! 怪物素材。

use crate::ImageInfo;

/// 绿头怪原图。
pub const GREEN_SLIME: ImageInfo = ImageInfo {
    name: "绿头怪",
    image: crate::embed_image!("monsters/green_slime.png"),
};

/// 小蝙蝠原图。
pub const BAT: ImageInfo = ImageInfo {
    name: "小蝙蝠",
    image: crate::embed_image!("monsters/bat.png"),
};

/// 红龙原图。
pub const DRAGON: ImageInfo = ImageInfo {
    name: "红龙",
    image: crate::embed_image!("monsters/dragon.png"),
};
