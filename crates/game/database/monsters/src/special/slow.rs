use super::{SpecialAttribute, Victory};
use crate::MonsterInfo;
use mota_attributes::ailments::SLOW_ROUNDS;

const STACKS: u32 = 2;

/// 迟缓。
pub struct Slow;

impl SpecialAttribute for Slow {
    fn name(&self) -> &'static str {
        "迟缓"
    }

    fn effect(&self, _info: &MonsterInfo) -> String {
        format!("战后迟缓增加 {STACKS} 层，每层使怪物多攻击 {SLOW_ROUNDS} 回合。")
    }

    fn victory(&self, changes: &mut Victory) {
        changes.slow += STACKS;
    }
}
