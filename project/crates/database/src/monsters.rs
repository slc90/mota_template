//! 怪物对象。

use crate::atlases::*;
use bevy::prelude::*;
use mota_details::ViewerDetails;
use mota_map::{GridSize, InteractiveLayer};
use mota_map_render::RenderOrder;

/// 怪物的基础战斗属性。
#[derive(Component, Default, Clone, FromTemplate, ViewerDetails)]
pub struct MonsterStats {
    /// 初始生命值。
    #[viewer("生命")]
    pub health: u32,
    /// 攻击力。
    #[viewer("攻击")]
    pub attack: u32,
    /// 防御力。
    #[viewer("防御")]
    pub defense: u32,
}

/// 击败怪物所得的奖励。
#[derive(Component, Default, Clone, FromTemplate, ViewerDetails)]
pub struct Reward {
    /// 金币数量。
    #[viewer("金币")]
    pub gold: u32,
    /// 经验值。
    #[viewer("经验")]
    pub experience: u32,
}

/// 绿头怪。
pub fn green_slime() -> impl Scene {
    bsn! {
        Name({GREEN_SLIME_ATLAS.image.name}) InteractiveLayer RenderOrder::Normal(20)
        MonsterStats {health: 50, attack: 20, defense: 5}
        Reward {gold: 1, experience: 1}
        @{GREEN_SLIME_ATLAS.frame(0)}
    }
}

/// 小蝙蝠。
pub fn bat() -> impl Scene {
    bsn! {
        Name({BAT_ATLAS.image.name}) InteractiveLayer RenderOrder::Normal(20)
        MonsterStats {health: 80, attack: 32, defense: 8}
        Reward {gold: 3, experience: 2}
        @{BAT_ATLAS.frame(0)}
    }
}

/// 红龙，占据 3 × 3 格。
pub fn dragon() -> impl Scene {
    bsn! {
        Name({DRAGON_ATLAS.image.name}) InteractiveLayer RenderOrder::Normal(20)
        MonsterStats {health: 1200, attack: 150, defense: 80}
        Reward {gold: 100, experience: 80}
        GridSize { width: 3, height: 3 }
        @{DRAGON_ATLAS.frame(0)}
    }
}
