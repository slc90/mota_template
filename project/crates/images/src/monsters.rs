//! 怪物素材。

use crate::embed_image;
use mota_image::{AtlasInfo, AtlasLayout};

/// 绿头怪图集。
pub const GREEN_SLIME: AtlasInfo = AtlasInfo {
    name: "绿头怪",
    image: embed_image!("monsters/green_slime.png"),
    layout: AtlasLayout {
        frame_width: 64,
        frame_height: 64,
        columns: 4,
        rows: 1,
    },
};

/// 小蝙蝠图集。
pub const BAT: AtlasInfo = AtlasInfo {
    name: "小蝙蝠",
    image: embed_image!("monsters/bat.png"),
    layout: AtlasLayout {
        frame_width: 64,
        frame_height: 64,
        columns: 4,
        rows: 1,
    },
};

/// 红龙图集。
pub const DRAGON: AtlasInfo = AtlasInfo {
    name: "红龙",
    image: embed_image!("monsters/dragon.png"),
    layout: AtlasLayout {
        frame_width: 192,
        frame_height: 192,
        columns: 4,
        rows: 1,
    },
};
