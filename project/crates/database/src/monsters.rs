//! 怪物对象。

use crate::{animations::SLIME_IDLE, atlases::*};
use bevy::prelude::*;
use mota_animation::Animation;
use mota_atlas::AtlasFrame;
use mota_database::{DatabaseObject, ObjectDefinition};
use mota_details::ViewerDetails;
use mota_map::{GridSize, InteractiveLayer};
use mota_map_render::MapAnimation;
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

/// 战斗结算、地图外观和数据库条目共用的怪物定义。
pub struct MonsterDefinition {
    pub(crate) name: &'static str,
    pub(crate) stats: MonsterStats,
    pub(crate) reward: Reward,
    pub(crate) idle: Option<Animation>,
    pub(crate) appearance: AtlasFrame,
    pub(crate) size: GridSize,
}

impl ObjectDefinition for MonsterDefinition {
    fn scene(self) -> impl Scene {
        let Self {
            name,
            stats,
            reward,
            appearance,
            idle,
            size,
        } = self;
        let animation = idle.map(|clip| {
            bsn! {
                template(move |ctx| MapAnimation::new(clip,ctx.entity.world()))
            }
        });
        bsn! {
            Name(name) InteractiveLayer RenderOrder::Normal(20)
            template(move |_| Ok(stats.clone()))
            template(move |_| Ok(reward.clone()))
            template(move |_| Ok(size))
            @{appearance}
            @{animation}
        }
    }
}

const fn slime(name: &'static str, health: u32) -> MonsterDefinition {
    MonsterDefinition {
        name,
        idle: Some(SLIME_IDLE),
        appearance: GREEN_SLIME_ATLAS.frame(0),
        stats: MonsterStats {
            health,
            attack: 20,
            defense: 5,
        },
        reward: Reward {
            gold: 1,
            experience: 1,
        },
        size: GridSize {
            width: 1,
            height: 1,
        },
    }
}

/// 普通绿头怪。
#[derive(Component, Default, Clone, Copy)]
pub struct GreenSlime;

impl DatabaseObject for GreenSlime {
    type Definition = MonsterDefinition;
    const DEFINITION: MonsterDefinition = slime("普通绿头怪", 50);
}

/// 强壮绿头怪。
#[derive(Component, Default, Clone, Copy)]
pub struct SturdyGreenSlime;

impl DatabaseObject for SturdyGreenSlime {
    type Definition = MonsterDefinition;
    const DEFINITION: MonsterDefinition = slime("强壮绿头怪", 100);
}

/// 小蝙蝠。
#[derive(Component, Default, Clone, Copy)]
pub struct Bat;

impl DatabaseObject for Bat {
    type Definition = MonsterDefinition;
    const DEFINITION: MonsterDefinition = MonsterDefinition {
        name: BAT_ATLAS.image.name,
        idle: None,
        appearance: BAT_ATLAS.frame(0),
        stats: MonsterStats {
            health: 80,
            attack: 32,
            defense: 8,
        },
        reward: Reward {
            gold: 3,
            experience: 2,
        },
        size: GridSize {
            width: 1,
            height: 1,
        },
    };
}

/// 红龙，占据九格。
#[derive(Component, Default, Clone, Copy)]
pub struct Dragon;

impl DatabaseObject for Dragon {
    type Definition = MonsterDefinition;
    const DEFINITION: MonsterDefinition = MonsterDefinition {
        name: DRAGON_ATLAS.image.name,
        idle: None,
        appearance: DRAGON_ATLAS.frame(0),
        stats: MonsterStats {
            health: 1200,
            attack: 150,
            defense: 80,
        },
        reward: Reward {
            gold: 100,
            experience: 80,
        },
        size: GridSize {
            width: 3,
            height: 3,
        },
    };
}
