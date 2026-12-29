//! 怪物对象。

use bevy::prelude::*;
use mota_animation::Animation;
use mota_animation::Source;
use mota_appearance::RenderOrder;
use mota_appearance::{Appearance, IdleAnimation};
use mota_atlas::AtlasFrame;
use mota_attributes::{Attack, Defense, Health};
use mota_details::ViewerDetails;
use mota_grid::GridPosition;
use mota_grid::GridSize;
use mota_object::InteractiveLayer;
use mota_object::ObjectDefinition;

/// 参与怪物规则的地图对象。
#[derive(Component, Default, Clone, Copy, Reflect)]
#[reflect(Component)]
#[require(mota_object::Passage = mota_object::Passage::OnBump)]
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

pub(crate) struct Footprint {
    size: GridSize,
    monster: Monster,
}

impl Footprint {
    pub(crate) const SINGLE: Self = Self::new(1, 1, UVec2::ZERO);

    pub(crate) const fn new(width: u32, height: u32, battle_cell: UVec2) -> Self {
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
    /// 名称。
    pub name: &'static str,
    /// 说明与特殊属性。
    pub info: Option<MonsterInfo>,
    /// 初始生命。
    pub health: Health,
    /// 初始攻击。
    pub attack: Attack,
    /// 初始防御。
    pub defense: Defense,
    /// 击败奖励。
    pub reward: Reward,
    /// 待机动画。
    pub idle: Option<Animation>,
    /// 默认外观。
    pub appearance: AtlasFrame,
    pub(crate) footprint: Footprint,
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
