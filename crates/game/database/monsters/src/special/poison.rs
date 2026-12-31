use super::{SpecialAttribute, Victory};
use crate::MonsterInfo;
use mota_attributes::ailments::POISON_PERCENT;

const STACKS: u32 = 2;

/// 中毒。
pub struct Poison;

impl SpecialAttribute for Poison {
    fn name(&self) -> &'static str {
        "中毒"
    }

    fn effect(&self, _info: &MonsterInfo) -> String {
        format!("战后中毒增加 {STACKS} 层，每层使战斗伤害增加 {POISON_PERCENT}%。")
    }

    fn victory(&self, changes: &mut Victory) {
        changes.poison += STACKS;
    }
}
