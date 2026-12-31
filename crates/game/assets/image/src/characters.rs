//! 角色素材。

use crate::ImageInfo;

/// 勇士图片。
pub const HERO: ImageInfo = ImageInfo {
    name: "勇士",
    path: "characters/hero.png",
};

/// 勇士四向行走图。
pub const HERO_WALK: ImageInfo = ImageInfo {
    name: "勇士行走",
    path: "characters/011-Braver01.png",
};

/// 神像和人物图集原图。
pub const STATUES: ImageInfo = ImageInfo {
    name: "神像与人物",
    path: "characters/002-npc02.png",
};

/// 女子正面图。
pub const MAIDEN: ImageInfo = ImageInfo {
    name: "女子",
    path: "characters/102.png",
};

/// 女子四向行走图。
pub const MAIDEN_WALK: ImageInfo = ImageInfo {
    name: "女子行走",
    path: "characters/016-Braver06.png",
};

/// 红衣商人所在的人物图集。
pub const MERCHANTS: ImageInfo = ImageInfo {
    name: "商人与人物",
    path: "characters/001-npc01.png",
};

/// 守卫的对话立绘。
pub const GUARD_PORTRAIT: ImageInfo = ImageInfo {
    name: "守卫立绘",
    path: "portraits/guard.png",
};

/// 勇士的对话立绘。
pub const HERO_PORTRAIT: ImageInfo = ImageInfo {
    name: "勇士立绘",
    path: "portraits/hero.png",
};
