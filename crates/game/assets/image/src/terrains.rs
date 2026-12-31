//! 地形素材。

use crate::ImageInfo;

/// 石板地面图片。
pub const FLOOR: ImageInfo = ImageInfo {
    name: "石板地面",
    path: "terrains/floor.png",
};

/// 石墙图片。
pub const WALL: ImageInfo = ImageInfo {
    name: "石墙",
    path: "terrains/wall.png",
};

/// 上楼梯图片。
pub const STAIRS: ImageInfo = ImageInfo {
    name: "上楼梯",
    path: "terrains/stairs.png",
};

/// 黄门图片。
pub const YELLOW_DOOR: ImageInfo = ImageInfo {
    name: "黄门",
    path: "terrains/yellow_door.png",
};

/// 魔塔场景图块原图。
pub const TILESET: ImageInfo = ImageInfo {
    name: "魔塔图块",
    path: "tilesets/magictower.png",
};

/// 暗墙。
pub const DARK_WALL: ImageInfo = ImageInfo {
    name: "暗墙",
    path: "terrains/dark_wall.png",
};

/// 冰墙。
pub const ICE_WALL: ImageInfo = ImageInfo {
    name: "冰墙",
    path: "terrains/ice_wall.png",
};

/// 暗冰。
pub const DARK_ICE: ImageInfo = ImageInfo {
    name: "暗冰",
    path: "terrains/dark_ice.png",
};

/// 熔岩。
pub const LAVA: ImageInfo = ImageInfo {
    name: "熔岩",
    path: "terrains/lava.png",
};

/// 暗熔。
pub const DARK_LAVA: ImageInfo = ImageInfo {
    name: "暗熔",
    path: "terrains/dark_lava.png",
};

/// 随意门专用墙。
pub const PORTAL_WALL: ImageInfo = ImageInfo {
    name: "随意门专用墙",
    path: "terrains/portal_wall.png",
};

/// 网。
pub const NET: ImageInfo = ImageInfo {
    name: "网",
    path: "terrains/net.png",
};

/// 蓝门。
pub const BLUE_DOOR: ImageInfo = ImageInfo {
    name: "蓝门",
    path: "terrains/blue_door.png",
};

/// 红门。
pub const RED_DOOR: ImageInfo = ImageInfo {
    name: "红门",
    path: "terrains/red_door.png",
};

/// 绿门。
pub const GREEN_DOOR: ImageInfo = ImageInfo {
    name: "绿门",
    path: "terrains/green_door.png",
};

/// 铁门。
pub const IRON_DOOR: ImageInfo = ImageInfo {
    name: "铁门",
    path: "terrains/iron_door.png",
};

/// 踏板。
pub const PLATE_UP: ImageInfo = ImageInfo {
    name: "踏板",
    path: "terrains/plate_up.png",
};

/// 按下的踏板。
pub const PLATE_DOWN: ImageInfo = ImageInfo {
    name: "按下的踏板",
    path: "terrains/plate_down.png",
};

/// 关闭的开关。
pub const SWITCH_OFF: ImageInfo = ImageInfo {
    name: "关闭的开关",
    path: "terrains/switch_off.png",
};

/// 打开的开关。
pub const SWITCH_ON: ImageInfo = ImageInfo {
    name: "打开的开关",
    path: "terrains/switch_on.png",
};

/// 升起的闸门。
pub const GATE_OPEN: ImageInfo = ImageInfo {
    name: "升起的闸门",
    path: "terrains/gate_open.png",
};

/// 地刺。
pub const SPIKES_UP: ImageInfo = ImageInfo {
    name: "地刺",
    path: "terrains/spikes_up.png",
};

/// 收起的地刺。
pub const SPIKES_DOWN: ImageInfo = ImageInfo {
    name: "收起的地刺",
    path: "terrains/spikes_down.png",
};
