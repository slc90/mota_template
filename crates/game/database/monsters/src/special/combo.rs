use super::{Combat, Opponent, SpecialAttribute};
use crate::MonsterInfo;

/// 连击。
pub struct Combo(
    /// 每回合连续攻击的次数。
    pub u32,
);

impl SpecialAttribute for Combo {
    fn name(&self) -> &'static str {
        "连击"
    }

    fn effect(&self, _info: &MonsterInfo) -> String {
        format!("每回合连续攻击 {} 次。", self.0)
    }

    fn combat(&self, _hero: &Opponent, combat: &mut Combat) {
        combat.hits = Some(self.0);
    }
}
