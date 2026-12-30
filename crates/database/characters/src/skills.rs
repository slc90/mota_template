//! 勇士的技能与能量设定。

use bevy::prelude::Reflect;
use mota_image::{ImageInfo, skills};
use serde::{Deserialize, Serialize};

/// 开战时消耗能量的主动技能。
#[derive(Clone, Copy, PartialEq, Eq, Reflect, Serialize, Deserialize)]
pub enum ActiveSkill {
    /// 本场攻击翻倍。
    DoubleSlash,
    /// 本场增加护盾。
    Barrier,
}

impl ActiveSkill {
    /// 单场消耗。
    pub const fn cost(self) -> u32 {
        match self {
            Self::DoubleSlash => 3,
            Self::Barrier => 2,
        }
    }

    /// 技能名称与图标。
    pub const fn icon(self) -> ImageInfo {
        match self {
            Self::DoubleSlash => skills::DOUBLE_SLASH,
            Self::Barrier => skills::BARRIER,
        }
    }
}

/// 掌握后永久生效的技能。
#[derive(Clone, Copy, PartialEq, Eq, Reflect, Serialize, Deserialize)]
pub enum PassiveSkill {
    /// 每场战斗增加护盾。
    Ward,
}

impl PassiveSkill {
    /// 技能名称与图标。
    pub const fn icon(self) -> ImageInfo {
        match self {
            Self::Ward => skills::WARD,
        }
    }
}

/// 开局掌握的技能及共用能量规则。
#[derive(Clone, Copy)]
pub struct SkillSet {
    /// 主动技能，按快捷键顺序排列。
    pub active: &'static [ActiveSkill],
    /// 被动技能，按展示顺序排列。
    pub passive: &'static [PassiveSkill],
    /// 初始能量。
    pub initial: u32,
    /// 能量上限。
    pub capacity: u32,
    /// 每场胜利恢复的能量。
    pub recovery: u32,
}
