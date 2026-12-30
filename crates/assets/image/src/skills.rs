//! 战斗技能图标。

use crate::ImageInfo;

/// 二倍斩。
pub const DOUBLE_SLASH: ImageInfo = ImageInfo {
    name: "二倍斩",
    image: crate::embed_image!("skills/slash.png"),
};

/// 屏障。
pub const BARRIER: ImageInfo = ImageInfo {
    name: "屏障",
    image: crate::embed_image!("skills/barrier.png"),
};

/// 护体。
pub const WARD: ImageInfo = ImageInfo {
    name: "护体",
    image: crate::embed_image!("skills/ward.png"),
};
