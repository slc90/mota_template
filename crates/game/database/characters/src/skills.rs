//! 勇士的技能与能量设定。

use bevy::prelude::Reflect;
use mota_image::{ImageInfo, skills};
use serde::{Deserialize, Serialize};

/// 本塔已有的单场效果。倍率相乘，护盾相加。
#[derive(Clone, Copy)]
pub enum SkillEffect {
    /// 攻击倍率。
    AttackMultiplier(u32),
    /// 附加护盾。
    Shield(u32),
}

/// 被动技能的图标和战斗效果。
#[derive(Clone, Copy)]
pub struct PassiveInfo {
    /// 图标及名称。
    pub icon: ImageInfo,
    /// 战斗预估和实际结算共用的加成。
    pub effect: SkillEffect,
}

/// 主动技能的消耗与收益。
pub struct ActiveInfo {
    /// 开战时扣除的能量。
    pub cost: u32,
    /// 图标及名称。
    pub icon: ImageInfo,
    /// 本场生效的技能加成。
    pub effect: SkillEffect,
}

/// 开战时消耗能量的主动技能。
#[derive(Clone, Copy, PartialEq, Eq, Reflect, Serialize, Deserialize)]
pub enum ActiveSkill {
    /// 本场攻击翻倍。
    DoubleSlash,
    /// 本场增加护盾。
    Barrier,
}

impl ActiveSkill {
    /// 在此调整主动技能图标、消耗和效果。
    pub const fn info(self) -> ActiveInfo {
        match self {
            Self::DoubleSlash => ActiveInfo {
                cost: 3,
                icon: skills::DOUBLE_SLASH,
                effect: SkillEffect::AttackMultiplier(2),
            },
            Self::Barrier => ActiveInfo {
                cost: 2,
                icon: skills::BARRIER,
                effect: SkillEffect::Shield(10),
            },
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
    /// 在此调整被动技能图标和效果。
    pub const fn info(self) -> PassiveInfo {
        match self {
            Self::Ward => PassiveInfo {
                icon: skills::WARD,
                effect: SkillEffect::Shield(5),
            },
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
