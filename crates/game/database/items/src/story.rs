use bevy::prelude::Reflect;
use mota_image::ImageInfo;

/// 由剧情授予和收回的唯一物品，按声明顺序展示。
#[derive(
    Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Reflect, serde::Serialize, serde::Deserialize,
)]
pub enum StoryItem {
    /// 守卫寻找的宝剑。
    Sword,
}

/// 背包展示与事件描述共用的剧情物品资料。
pub struct StoryInfo {
    /// 物品名称。
    pub name: &'static str,
    /// 可选图标。
    pub image: Option<ImageInfo>,
    /// 物品用途。
    pub description: &'static str,
}

impl StoryItem {
    /// 这件物品在本塔的用途。
    pub const fn info(self) -> StoryInfo {
        match self {
            Self::Sword => StoryInfo {
                name: "宝剑",
                image: None,
                description: "带着宝剑击败红龙，可以解除封印。",
            },
        }
    }
}

impl std::fmt::Display for StoryItem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.info().name)
    }
}
