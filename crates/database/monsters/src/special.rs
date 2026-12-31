//! 每种属性只声明它对战斗、落脚、战后或显示的影响。玩法层负责结算和写回。

use crate::MonsterInfo;
use bevy::prelude::IVec2;

mod approach;
mod combat;
mod victory;
pub use approach::*;
pub use combat::*;
pub use victory::*;

mod solid;
pub use solid::*;

mod invincible;
pub use invincible::*;

mod demon_dragon;
pub use demon_dragon::*;

mod mimic;
pub use mimic::*;

mod first_strike;
pub use first_strike::*;

mod armor_break;
pub use armor_break::*;

mod purge;
pub use purge::*;

mod magic;
pub use magic::*;

mod combo;
pub use combo::*;

mod counter;
pub use counter::*;

mod explode;
pub use explode::*;

mod hatred;
pub use hatred::*;

mod drain;
pub use drain::*;

mod poison;
pub use poison::*;

mod weakness;
pub use weakness::*;

mod slow;
pub use slow::*;

mod curse;
pub use curse::*;

mod degenerate;
pub use degenerate::*;

mod respawn;
pub use respawn::*;

mod transform;
pub use transform::*;

mod disguise;
pub use disguise::*;

mod hidden;
pub use hidden::*;

mod zone;
pub use zone::*;

mod repulse;
pub use repulse::*;

mod pincer;
pub use pincer::*;

/// 一项可直接用于怪物定义的特殊属性。各阶段默认不改变结果。
pub trait SpecialAttribute: Send + Sync {
    /// 属性名称。
    fn name(&self) -> &'static str;

    /// 供手册和 Viewer 共用的说明，可以引用同一怪物的其他属性。
    fn effect(&self, info: &MonsterInfo) -> String;

    /// 是否需要持有圣十字架才能对付该怪物。
    fn requires_cross(&self) -> bool {
        false
    }

    /// 根据本次交战的勇士属性修正战斗参数。
    fn combat(&self, _hero: &Opponent, _combat: &mut Combat) {}

    /// 每组攻击穿过护盾后，怪物回复的生命。
    fn recovery(&self, _hits: &Hits) -> u128 {
        0
    }

    /// 发放奖励后施加的效果。
    fn victory(&self, _changes: &mut Victory) {}

    /// 怪物被击败后在地图上的变化。
    fn defeated(&self, _change: &mut Defeat) {}

    /// 检查落脚时是否触发，返回待结算的效果。
    fn on_step(&self, _nearby: &Nearby) -> Option<&dyn StepEffect> {
        None
    }

    /// 探知器与同层目标的相对位置，无法探测时为 None。
    fn visible(&self, _detector: Option<IVec2>) -> bool {
        true
    }

    /// 是否用问号隐藏该数值。
    fn masks(&self, _stat: Stat) -> bool {
        false
    }
}

impl MonsterInfo {
    /// 任一特殊属性要求隐藏该数值时生效。
    pub fn masks(&self, stat: Stat) -> bool {
        self.specials.iter().any(|s| s.masks(stat))
    }

    /// 同一怪物的战后地图变化。
    pub fn defeat(&self) -> Defeat {
        let mut change = Defeat::default();
        for special in self.specials {
            special.defeated(&mut change);
        }
        change
    }
}
