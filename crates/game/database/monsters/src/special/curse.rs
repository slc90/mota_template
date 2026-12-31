use super::{SpecialAttribute, Victory};
use crate::MonsterInfo;

/// 诅咒。
pub struct Curse;

impl SpecialAttribute for Curse {
    fn name(&self) -> &'static str {
        "诅咒"
    }

    fn effect(&self, _info: &MonsterInfo) -> String {
        "战后受到诅咒，之后的战斗没有金币和经验。".into()
    }

    fn victory(&self, changes: &mut Victory) {
        changes.curse = true;
    }
}
