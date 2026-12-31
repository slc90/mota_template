use super::{SpecialAttribute, Victory};
use crate::MonsterInfo;
use mota_attributes::ailments::WEAKNESS_PERCENT;

const STACKS: u32 = 2;

/// 衰弱。
pub struct Weakness;

impl SpecialAttribute for Weakness {
    fn name(&self) -> &'static str {
        "衰弱"
    }

    fn effect(&self, _info: &MonsterInfo) -> String {
        format!("战后衰弱增加 {STACKS} 层，每层使攻防降至原来的 {WEAKNESS_PERCENT}%。")
    }

    fn victory(&self, changes: &mut Victory) {
        changes.weakness += STACKS;
    }
}
