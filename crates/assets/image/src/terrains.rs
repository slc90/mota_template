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

/// 暗墙。
pub const DARK_WALL: ImageInfo = ImageInfo {
    name: "暗墙",
    image: crate::embed_image!("terrains/dark_wall.png"),
};

/// 冰墙。
pub const ICE_WALL: ImageInfo = ImageInfo {
    name: "冰墙",
    image: crate::embed_image!("terrains/ice_wall.png"),
};

/// 暗冰。
pub const DARK_ICE: ImageInfo = ImageInfo {
    name: "暗冰",
    image: crate::embed_image!("terrains/dark_ice.png"),
};

/// 熔岩。
pub const LAVA: ImageInfo = ImageInfo {
    name: "熔岩",
    image: crate::embed_image!("terrains/lava.png"),
};

/// 暗熔。
pub const DARK_LAVA: ImageInfo = ImageInfo {
    name: "暗熔",
    image: crate::embed_image!("terrains/dark_lava.png"),
};

/// 随意门专用墙。
pub const PORTAL_WALL: ImageInfo = ImageInfo {
    name: "随意门专用墙",
    image: crate::embed_image!("terrains/portal_wall.png"),
};

/// 网。
pub const NET: ImageInfo = ImageInfo {
    name: "网",
    image: crate::embed_image!("terrains/net.png"),
};

/// 蓝门。
pub const BLUE_DOOR: ImageInfo = ImageInfo {
    name: "蓝门",
    image: crate::embed_image!("terrains/blue_door.png"),
};

/// 红门。
pub const RED_DOOR: ImageInfo = ImageInfo {
    name: "红门",
    image: crate::embed_image!("terrains/red_door.png"),
};

/// 绿门。
pub const GREEN_DOOR: ImageInfo = ImageInfo {
    name: "绿门",
    image: crate::embed_image!("terrains/green_door.png"),
};

/// 铁门。
pub const IRON_DOOR: ImageInfo = ImageInfo {
    name: "铁门",
    image: crate::embed_image!("terrains/iron_door.png"),
};

/// 踏板。
pub const PLATE_UP: ImageInfo = ImageInfo {
    name: "踏板",
    image: crate::embed_image!("terrains/plate_up.png"),
};

/// 按下的踏板。
pub const PLATE_DOWN: ImageInfo = ImageInfo {
    name: "按下的踏板",
    image: crate::embed_image!("terrains/plate_down.png"),
};

/// 关闭的开关。
pub const SWITCH_OFF: ImageInfo = ImageInfo {
    name: "关闭的开关",
    image: crate::embed_image!("terrains/switch_off.png"),
};

/// 打开的开关。
pub const SWITCH_ON: ImageInfo = ImageInfo {
    name: "打开的开关",
    image: crate::embed_image!("terrains/switch_on.png"),
};

/// 升起的闸门。
pub const GATE_OPEN: ImageInfo = ImageInfo {
    name: "升起的闸门",
    image: crate::embed_image!("terrains/gate_open.png"),
};

/// 地刺。
pub const SPIKES_UP: ImageInfo = ImageInfo {
    name: "地刺",
    image: crate::embed_image!("terrains/spikes_up.png"),
};

/// 收起的地刺。
pub const SPIKES_DOWN: ImageInfo = ImageInfo {
    name: "收起的地刺",
    image: crate::embed_image!("terrains/spikes_down.png"),
};
