//! 道具素材。

use crate::ImageInfo;

/// 黄钥匙图片。
pub const YELLOW_KEY: ImageInfo = ImageInfo {
    name: "黄钥匙",
    image: crate::embed_image!("items/yellow_key.png"),
};

/// 红药水图片。
pub const RED_POTION: ImageInfo = ImageInfo {
    name: "红药水",
    image: crate::embed_image!("items/red_potion.png"),
};

/// 蓝宝石图片。
pub const BLUE_GEM: ImageInfo = ImageInfo {
    name: "蓝宝石",
    image: crate::embed_image!("items/blue_gem.png"),
};

/// 楼层传送器的地图和菜单图标。
pub const TELEPORTER: ImageInfo = ImageInfo {
    name: "楼层传送器",
    image: crate::embed_image!("items/teleporter.png"),
};

/// 探知器。
pub const DETECTOR: ImageInfo = ImageInfo {
    name: "探知器",
    image: crate::embed_image!("items/detector.png"),
};

/// 圣十字架。
pub const HOLY_CROSS: ImageInfo = ImageInfo {
    name: "圣十字架",
    image: crate::embed_image!("items/holy_cross.png"),
};
