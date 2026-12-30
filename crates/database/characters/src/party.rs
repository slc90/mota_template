use bevy::prelude::*;

/// 已加入、可被玩家选中的勇士。开局时可随地图放置，也可以由剧情授予。
#[derive(Component, Default, Clone, Copy, Reflect, serde::Serialize, serde::Deserialize)]
#[reflect(Component)]
pub struct Joined;
impl mota_object::PlacementMarker for Joined {}

/// 本塔所有可操作角色共用的行动方式。
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PartyMode {
    /// 全员使用当前操控角色的位置。
    Together,
    /// 每人分别保留楼层和坐标。
    Independent {
        /// 其他勇士是否阻挡行走。
        blocking: bool,
    },
}

/// 本塔的角色行动规则。
pub const PARTY_MODE: PartyMode = PartyMode::Independent { blocking: true };

impl PartyMode {
    /// 同层未操控角色在地图和存档预览中的不透明度。
    pub fn companion_alpha(self, joined: bool) -> f32 {
        match self {
            Self::Independent { .. } if joined => 0.6,
            _ => 0.,
        }
    }
}
