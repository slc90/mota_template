//! 地形素材。

use crate::ImageInfo;

/// 石板地面图片。
pub const FLOOR: ImageInfo = ImageInfo {
    name: "石板地面",
    image: crate::embed_image!("terrains/floor.png"),
};

/// 石墙图片。
pub const WALL: ImageInfo = ImageInfo {
    name: "石墙",
    image: crate::embed_image!("terrains/wall.png"),
};

/// 上楼梯图片。
pub const STAIRS: ImageInfo = ImageInfo {
    name: "上楼梯",
    image: crate::embed_image!("terrains/stairs.png"),
};

/// 黄门图片。
pub const YELLOW_DOOR: ImageInfo = ImageInfo {
    name: "黄门",
    image: crate::embed_image!("terrains/yellow_door.png"),
};

/// 魔塔场景图块原图。
pub const TILESET: ImageInfo = ImageInfo {
    name: "魔塔图块",
    image: crate::embed_image!("tilesets/magictower.png"),
};
