//! 特效原图。

use crate::embed_image;
use mota_image::ImageInfo;

/// 攻击特效一。
pub const ATTACK_1: ImageInfo = ImageInfo {
    name: "攻击一",
    image: embed_image!("effects/003-Attack01.png"),
};

/// 攻击特效二。
pub const ATTACK_2: ImageInfo = ImageInfo {
    name: "攻击二",
    image: embed_image!("effects/004-Attack02.png"),
};

/// 辅助特效。
pub const SUPPORT: ImageInfo = ImageInfo {
    name: "辅助",
    image: embed_image!("effects/024-Support01.png"),
};
