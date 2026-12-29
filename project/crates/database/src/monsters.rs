//! 怪物对象。

use crate::attributes::{Attack, Defense, Health};
use crate::{animations::SLIME_IDLE, atlases::*};
use bevy::prelude::*;
use mota_animation::Animation;
use mota_animation::Source;
use mota_atlas::AtlasFrame;
use mota_database::{DatabaseObject, ObjectDefinition};
use mota_details::ViewerDetails;
use mota_map::{GridPosition, GridSize, InteractiveLayer};
use mota_map_render::RenderOrder;
use mota_map_render::{Appearance, IdleAnimation};

/// 参与怪物规则的地图对象。
#[derive(Component, Default, Clone, Copy, Reflect)]
#[reflect(Component)]
#[require(crate::Passage = crate::Passage::OnBump)]
pub struct Monster {
    /// 唯一可触发战斗的方格相对于怪物左下角的偏移。
    pub battle_cell: UVec2,
}

impl Monster {
    /// 仅在目标格与指定格重合时发起战斗。
    pub fn triggers_at(&self, origin: &GridPosition, target: &GridPosition) -> bool {
        origin.x.checked_add(self.battle_cell.x) == Some(target.x)
            && origin.y.checked_add(self.battle_cell.y) == Some(target.y)
    }
}

struct Footprint {
    size: GridSize,
    monster: Monster,
}

impl Footprint {
    const SINGLE: Self = Self::new(1, 1, UVec2::ZERO);

    const fn new(width: u32, height: u32, battle_cell: UVec2) -> Self {
        assert!(
            battle_cell.x < width && battle_cell.y < height,
            "战斗触发格超出怪物范围"
        );
        Self {
            size: GridSize { width, height },
            monster: Monster { battle_cell },
        }
    }
}

/// 制作者为怪物编写的说明，供数据库和手册共同展示。
#[derive(Component, Clone, Copy, PartialEq, Eq, Hash)]
pub struct MonsterInfo {
    /// 怪物描述。
    pub description: Option<&'static str>,
    /// 特殊属性及其效果说明。
    pub specials: &'static [SpecialAttribute],
}

/// 特殊属性的展示文案，游戏规则仍由对象的能力组件决定。
#[derive(PartialEq, Eq, Hash)]
pub struct SpecialAttribute {
    /// 属性名称。
    pub name: &'static str,
    /// 对玩家的影响。
    pub effect: &'static str,
}

/// 击败怪物所得的奖励。
#[derive(Component, Default, Clone, PartialEq, Eq, Hash, FromTemplate, ViewerDetails)]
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
    pub(crate) info: Option<MonsterInfo>,
    pub(crate) health: Health,
    pub(crate) attack: Attack,
    pub(crate) defense: Defense,
    pub(crate) reward: Reward,
    pub(crate) idle: Option<Animation>,
    pub(crate) appearance: AtlasFrame,
    footprint: Footprint,
}

impl ObjectDefinition for MonsterDefinition {
    fn scene(self) -> impl Scene {
        let Self {
            name,
            info,
            health,
            attack,
            defense,
            reward,
            appearance,
            idle,
            footprint: Footprint { size, monster },
        } = self;
        let info = info.map(|value| bsn! { template(move |_| Ok(value)) });
        let animation = idle.map(|clip| {
            bsn! {
                template(move |_| Ok(IdleAnimation(clip)))
            }
        });
        bsn! {
            Name(name) InteractiveLayer RenderOrder::Normal(20)
            template(move |_| Ok(monster))
            template(move |_| Ok(health))
            template(move |_| Ok(attack))
            template(move |_| Ok(defense))
            template(move |_| Ok(reward.clone()))
            template(move |_| Ok(size))
            template(move |_| Ok(Appearance(Source::Atlas(appearance))))
            @{info}
            @{animation}
        }
    }
}

const fn slime(name: &'static str, health: u32) -> MonsterDefinition {
    MonsterDefinition {
        name,
        info: None,
        idle: Some(SLIME_IDLE),
        appearance: GREEN_SLIME_ATLAS.frame(0),
        health: Health(health),
        attack: Attack(20),
        defense: Defense(5),
        reward: Reward {
            gold: 1,
            experience: 1,
        },
        footprint: Footprint::SINGLE,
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
        info: None,
        idle: None,
        appearance: BAT_ATLAS.frame(0),
        health: Health(80),
        attack: Attack(32),
        defense: Defense(8),
        reward: Reward {
            gold: 3,
            experience: 2,
        },
        footprint: Footprint::SINGLE,
    };
}

/// 红龙，占据九格。
#[derive(Component, Default, Clone, Copy)]
pub struct Dragon;

impl DatabaseObject for Dragon {
    type Definition = MonsterDefinition;
    const DEFINITION: MonsterDefinition = MonsterDefinition {
        name: DRAGON_ATLAS.image.name,
        info: Some(MonsterInfo {
            description: Some("红龙的身躯占据九格。"),
            specials: &[SpecialAttribute {
                name: "多格阻挡",
                effect: "只有触碰指定方格才会触发战斗，其余方格只阻挡通行。",
            }],
        }),
        idle: None,
        appearance: DRAGON_ATLAS.frame(0),
        health: Health(1200),
        attack: Attack(150),
        defense: Defense(80),
        reward: Reward {
            gold: 100,
            experience: 80,
        },
        footprint: Footprint::new(3, 3, UVec2::new(1, 0)),
    };
}
