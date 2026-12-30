//! 怪物对象。

use crate::special::SpecialAttribute;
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

#[derive(Clone, Copy)]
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
#[derive(Component, Clone, Copy, Default)]
pub struct MonsterInfo {
    /// 怪物描述。
    pub description: Option<&'static str>,
    /// 特殊属性及其效果说明。
    pub specials: &'static [&'static dyn SpecialAttribute],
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
    /// 普通怪物的战斗属性或多阶段怪物的第一阶段。
    pub first: MonsterPhase,
    /// 按挑战顺序排列的后续阶段。
    pub following: &'static [MonsterPhase],
    /// 击败整只怪物的奖励。
    pub reward: Reward,
    pub(crate) footprint: Footprint,
}

/// 同一只怪物在一个阶段使用的属性与外观。
#[derive(Clone, Copy)]
pub struct MonsterPhase {
    /// 说明与特殊属性。
    pub info: Option<MonsterInfo>,
    /// 初始生命。
    pub health: Health,
    /// 初始攻击。
    pub attack: Attack,
    /// 初始防御。
    pub defense: Defense,
    /// 待机动画。
    pub idle: Option<Animation>,
    /// 默认外观。
    pub appearance: AtlasFrame,
}

impl MonsterPhase {
    /// 切换当前阶段，保留地图身份、占地、触发格和奖励。
    pub fn apply(self, entity: &mut EntityWorldMut) {
        entity.remove::<(IdleAnimation, MonsterInfo)>().insert((
            self.health,
            self.attack,
            self.defense,
            Appearance(Source::Atlas(self.appearance)),
        ));
        if let Some(info) = self.info {
            entity.insert(info);
        }
        if let Some(clip) = self.idle {
            entity.insert(IdleAnimation(clip));
        }
    }
}

/// 按通过的阶段数索引下一阶段，仅多阶段怪物持有。
#[derive(Component, Clone, Copy)]
pub struct FollowingPhases(pub &'static [MonsterPhase]);

/// 分段血条中心所在的地图格坐标。
#[derive(Component, Clone, Copy, Default)]
pub struct PhaseBar(pub u32, pub u32);
impl mota_object::PlacementMarker for PhaseBar {}

impl ObjectDefinition for MonsterDefinition {
    fn scene(self) -> impl Scene {
        let Self {
            name,
            first:
                MonsterPhase {
                    info,
                    health,
                    attack,
                    defense,
                    appearance,
                    idle,
                },
            following,
            reward,
            footprint: Footprint { size, monster },
        } = self;
        let phases = (!following.is_empty()).then_some({
            bsn! {
                template(move |_| Ok(FollowingPhases(following)))
            }
        });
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
            @{phases}
            @{info}
            @{animation}
        }
    }
}

/// 变身直接引用目标怪物类型，保留原对象的位置和地图事件标记。
pub trait MonsterForm: Sync + Send {
    /// 目标怪物名称。
    fn name(&self) -> &'static str;
    /// 将目标定义应用到当前位置。
    fn apply(&self, entity: &mut EntityWorldMut);
}

impl<T: mota_object::DatabaseObject<Definition = MonsterDefinition> + Default> MonsterForm for T {
    fn name(&self) -> &'static str {
        T::DEFINITION.name
    }

    fn apply(&self, entity: &mut EntityWorldMut) {
        mota_object::DatabaseType::replace::<T>(entity);
        let d = T::DEFINITION;
        entity.remove::<FollowingPhases>().insert((
            Name::new(d.name),
            d.reward,
            d.footprint.size,
            d.footprint.monster,
        ));
        if !d.following.is_empty() {
            entity.insert(FollowingPhases(d.following));
        }
        d.first.apply(entity);
    }
}
