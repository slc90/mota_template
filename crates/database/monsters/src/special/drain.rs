use super::{Hits, SpecialAttribute};
use crate::MonsterInfo;

/// 吸血。
pub struct Drain(
    /// 每次攻击按生命损失回复的百分比。
    pub u32,
);

impl SpecialAttribute for Drain {
    fn name(&self) -> &'static str {
        "吸血"
    }

    fn effect(&self, _info: &MonsterInfo) -> String {
        format!("每次攻击回复勇士实际损失生命的 {}%。", self.0)
    }

    fn recovery(&self, hits: &Hits) -> u128 {
        // 护盾最多部分抵扣一击，每次攻击单独取整。
        let heal = |loss: u128| (loss * hits.scale / 100) * u128::from(self.0) / 100;
        hits.exposed / hits.strike * heal(hits.strike) + heal(hits.exposed % hits.strike)
    }
}
